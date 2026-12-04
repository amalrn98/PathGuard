//! Restart recovery for the canary service (issue #25): an append-only journal of registrations and events.
//!
//! One line per record, each ending in a checksum:
//!
//! ```text
//! R <token> <expires_unix> <sum>
//! E <token> <observed_unix> <source> <sum>
//! ```
//!
//! `<sum>` is the first 8 bytes of SHA-256 over the line before it, in hex. It detects torn writes and disk
//! corruption; it is not a MAC (someone who can write the state directory can also read the reporting key). On start
//! the journal is replayed: records with a bad checksum, an unknown kind or a missing newline (a write cut short by a
//! crash) are skipped and counted, expired records are dropped, and the same bounds as at run time are applied.
//!
//! The journal is rewritten (compacted) from the live state when it holds more than twice as many records as the live
//! state plus 1,024, so its size stays proportional to the bounded live state. The rewrite goes to a temporary file
//! that is synced and then renamed over the journal, so a crash leaves either the old or the new journal.
//!
//! A lock file stops a second process from using the same directory: one writer per journal.

use crate::crypto::sha256;
use crate::util;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};

const JOURNAL: &str = "canary.journal";
const JOURNAL_TMP: &str = "canary.journal.tmp";
const LOCK: &str = "canary.lock";
/// Longest record line accepted on replay (token 34, source 64, numbers, checksum).
const MAX_LINE: usize = 256;
/// Compaction slack: the journal may hold this many records beyond twice the live state.
const COMPACT_SLACK: u64 = 1024;

/// One record read back from the journal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Record {
    /// A registered token and when it expires.
    Register { token: String, expires: u64 },
    /// A recorded hit.
    Event { token: String, observed_at: u64, source: String },
}

impl Record {
    fn body(&self) -> String {
        match self {
            Record::Register { token, expires } => format!("R {token} {expires}"),
            Record::Event { token, observed_at, source } => format!("E {token} {observed_at} {source}"),
        }
    }

    /// The record as one journal line, with checksum and newline.
    pub fn line(&self) -> String {
        let body = self.body();
        format!("{body} {}\n", checksum(&body))
    }

    /// Parse one line (without its newline). `None` for anything malformed or with a bad checksum.
    pub fn parse(line: &str) -> Option<Record> {
        let (body, sum) = line.rsplit_once(' ')?;
        if sum.len() != 16 || !util::ct_eq(sum.as_bytes(), checksum(body).as_bytes()) {
            return None;
        }
        let parts: Vec<&str> = body.split(' ').collect();
        match parts.as_slice() {
            ["R", token, expires] if crate::canary::is_valid_token(token) => {
                Some(Record::Register { token: token.to_string(), expires: expires.parse().ok()? })
            }
            ["E", token, at, source]
                if crate::canary::is_valid_token(token)
                    && !source.is_empty()
                    && source.len() <= 64
                    && source.chars().all(|c| c.is_ascii_graphic()) =>
            {
                Some(Record::Event {
                    token: token.to_string(),
                    observed_at: at.parse().ok()?,
                    source: source.to_string(),
                })
            }
            _ => None,
        }
    }
}

fn checksum(body: &str) -> String {
    util::hex(&sha256(&[body.as_bytes()])[..8])
}

/// What replaying the journal found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Replay {
    /// Records in file order, valid ones only.
    pub records: Vec<Record>,
    /// Lines skipped: bad checksum, malformed, too long, or cut short.
    pub bad_records: u64,
}

/// The open journal of one state directory. Holding it holds the directory lock.
pub struct Journal {
    dir: PathBuf,
    file: File,
    _lock: File,
    records: u64,
}

impl Journal {
    /// Lock `dir` (created if missing), read the journal and open it for appending.
    /// Fails if another process holds the lock.
    pub fn open(dir: &Path) -> std::io::Result<(Journal, Replay)> {
        std::fs::create_dir_all(dir)?;
        let lock = OpenOptions::new().create(true).truncate(false).write(true).open(dir.join(LOCK))?;
        match lock.try_lock() {
            Ok(()) => {}
            Err(std::fs::TryLockError::WouldBlock) => {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::WouldBlock,
                    format!("state directory {} is in use by another canary service", dir.display()),
                ))
            }
            Err(std::fs::TryLockError::Error(e)) => return Err(e),
        }
        let path = dir.join(JOURNAL);
        let replay = if path.exists() { read(&path)? } else { Replay::default() };
        let mut file = OpenOptions::new().create(true).append(true).open(&path)?;
        // A write cut short by a crash leaves a line without its newline; end it, so the next record starts clean.
        if ends_without_newline(&path)? {
            file.write_all(b"\n")?;
            file.sync_data()?;
        }
        let records = replay.records.len() as u64 + replay.bad_records;
        Ok((Journal { dir: dir.to_path_buf(), file, _lock: lock, records }, replay))
    }

    /// Append records and sync them to disk before returning.
    pub fn append(&mut self, recs: &[Record]) -> std::io::Result<()> {
        if recs.is_empty() {
            return Ok(());
        }
        let text: String = recs.iter().map(Record::line).collect();
        self.file.write_all(text.as_bytes())?;
        self.file.sync_data()?;
        self.records += recs.len() as u64;
        Ok(())
    }

    /// Whether the journal has grown past twice `live` records plus the slack.
    pub fn needs_compaction(&self, live: u64) -> bool {
        self.records > live.saturating_mul(2).saturating_add(COMPACT_SLACK)
    }

    /// Replace the journal with exactly `live`: write a temporary file, sync it, rename it over the journal, sync the
    /// directory.
    pub fn compact(&mut self, live: &[Record]) -> std::io::Result<()> {
        let tmp = self.dir.join(JOURNAL_TMP);
        {
            let mut f = File::create(&tmp)?;
            let text: String = live.iter().map(Record::line).collect();
            f.write_all(text.as_bytes())?;
            f.sync_all()?;
        }
        let path = self.dir.join(JOURNAL);
        std::fs::rename(&tmp, &path)?;
        if let Ok(d) = File::open(&self.dir) {
            let _ = d.sync_all();
        }
        self.file = OpenOptions::new().append(true).open(&path)?;
        self.records = live.len() as u64;
        Ok(())
    }

    /// Records in the journal file now (valid and skipped).
    pub fn records(&self) -> u64 {
        self.records
    }
}

fn ends_without_newline(path: &Path) -> std::io::Result<bool> {
    use std::io::{Seek, SeekFrom};
    let mut f = File::open(path)?;
    if f.metadata()?.len() == 0 {
        return Ok(false);
    }
    f.seek(SeekFrom::End(-1))?;
    let mut last = [0u8; 1];
    f.read_exact(&mut last)?;
    Ok(last[0] != b'\n')
}

fn read(path: &Path) -> std::io::Result<Replay> {
    let mut out = Replay::default();
    let mut r = BufReader::new(File::open(path)?);
    let mut buf = Vec::new();
    loop {
        buf.clear();
        let n = r.by_ref().take(MAX_LINE as u64 + 1).read_until(b'\n', &mut buf)?;
        if n == 0 {
            break;
        }
        if buf.last() != Some(&b'\n') {
            out.bad_records += 1;
            if n > MAX_LINE {
                // Overlong line: skip to its end.
                let mut rest = Vec::new();
                r.read_until(b'\n', &mut rest)?;
                continue;
            }
            break; // Cut short at the end of the file.
        }
        let rec = std::str::from_utf8(&buf[..buf.len() - 1]).ok().and_then(Record::parse);
        match rec {
            Some(rec) => out.records.push(rec),
            None => out.bad_records += 1,
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tok(i: u32) -> String {
        format!("pg-canary-{i:024x}")
    }

    #[test]
    fn lines_round_trip_and_checksums_catch_changes() {
        let rs = [
            Record::Register { token: tok(1), expires: 1000 },
            Record::Event { token: tok(1), observed_at: 900, source: "external".into() },
        ];
        for r in &rs {
            let line = r.line();
            assert!(line.ends_with('\n'));
            assert_eq!(Record::parse(line.trim_end_matches('\n')).as_ref(), Some(r));
            let changed = line.replacen('1', "2", 1);
            assert_eq!(Record::parse(changed.trim_end_matches('\n')), None);
        }
        assert_eq!(Record::parse("R not-a-token 5 0000000000000000"), None);
        assert_eq!(Record::parse(""), None);
    }
}
