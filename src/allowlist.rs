//! The receiver's allow-list file (key management).
//!
//! One sender identity (64 hex characters, as printed by `pathguard keygen`) per line. Blank lines and lines
//! starting with `#` are ignored; anything after the key on a line must start with `#` (a comment). The receiver
//! reads it at start and again on SIGHUP. A reload that fails keeps the previous list, so a bad edit never opens or
//! closes the receiver by accident; removed senders lose their live sessions, as with
//! [`crate::Receiver::revoke_sender`].

use crate::crypto::PublicIdentity;
use std::collections::HashSet;

/// Most entries in one allow-list file.
pub const MAX_ENTRIES: usize = 100_000;
/// Largest allow-list file, in bytes.
pub const MAX_FILE_BYTES: usize = 16 * 1024 * 1024;

/// Parse an allow-list file. Errors name the first bad line.
pub fn parse(text: &str) -> Result<HashSet<[u8; 32]>, String> {
    if text.len() > MAX_FILE_BYTES {
        return Err(format!("allow-list file larger than {MAX_FILE_BYTES} bytes"));
    }
    let mut set = HashSet::new();
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        let rest = rest.trim_start();
        if !rest.is_empty() && !rest.starts_with('#') {
            return Err(format!("line {}: one key per line, then optionally a # comment", i + 1));
        }
        let id = PublicIdentity::from_hex(key).ok_or_else(|| format!("line {}: not a 64-character hex key", i + 1))?;
        set.insert(id.0);
        if set.len() > MAX_ENTRIES {
            return Err(format!("more than {MAX_ENTRIES} entries"));
        }
    }
    Ok(set)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_comments_and_refuses_junk() {
        let a = "ab".repeat(32);
        let b = "CD".repeat(32);
        let set = parse(&format!("# senders\n\n{a}\n  {b}  # backup host\n{a}\n")).unwrap();
        assert_eq!(set.len(), 2);
        assert!(parse("").unwrap().is_empty());
        assert!(parse(&format!("{a} extra\n")).unwrap_err().starts_with("line 1"));
        assert!(parse(&format!("{a}\n{}\n", &a[..62])).unwrap_err().starts_with("line 2"));
    }
}
