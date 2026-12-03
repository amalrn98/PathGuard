//! Test relay: a deliberately hostile (or transparent) on-path node.
//!
//! **This is a test tool.** It plays the attacker or a faulty network element between a
//! sender and a receiver so the protocol can be exercised on real sockets. Do not run
//! it in production.
//!
//! The relay forwards length-prefixed frames to an upstream receiver and can alter
//! them according to a [`RelayMode`]. It never sees plaintext payloads: it only holds
//! the bytes the network would carry.

use crate::message::Message;
use crate::transport::{read_frame, write_frame};
use crate::util;
use std::io;
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

/// What the relay does to traffic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelayMode {
    /// Forward everything unchanged.
    Transparent,
    /// Flip one bit of every payload ciphertext.
    TamperPayload,
    /// Flip one bit of every probe (body, or MAC if the body is empty).
    TamperProbe,
    /// Flip one bit of the MAC of every probe reply.
    ForgeReply,
    /// Answer every probe after the first with the first captured probe reply.
    ReplayProbeReply,
    /// Drop this percentage of probes (the connection is closed without an answer).
    DropProbes(u8),
    /// Send every probe reply twice.
    DuplicateReply,
    /// Delay every forwarded request by this many milliseconds.
    Delay(u64),
}

impl RelayMode {
    /// Parse a mode name: `transparent`, `tamper-payload`, `tamper-probe`, `forge-reply`,
    /// `replay-probe-reply`, `drop-probes:PERCENT`, `duplicate-reply`, `delay:MS`.
    pub fn parse(s: &str) -> Option<Self> {
        let (name, arg) = match s.split_once(':') {
            Some((n, a)) => (n, Some(a)),
            None => (s, None),
        };
        match (name, arg) {
            ("transparent", None) => Some(Self::Transparent),
            ("tamper-payload", None) => Some(Self::TamperPayload),
            ("tamper-probe", None) => Some(Self::TamperProbe),
            ("forge-reply", None) => Some(Self::ForgeReply),
            ("replay-probe-reply", None) => Some(Self::ReplayProbeReply),
            ("duplicate-reply", None) => Some(Self::DuplicateReply),
            ("drop-probes", Some(a)) => a.parse::<u8>().ok().filter(|p| *p <= 100).map(Self::DropProbes),
            ("delay", Some(a)) => a.parse::<u64>().ok().map(Self::Delay),
            _ => None,
        }
    }
}

/// Counters, readable while the relay runs.
#[derive(Debug, Default)]
pub struct RelayStats {
    /// Frames received from clients.
    pub requests: AtomicU64,
    /// Frames altered, replaced, duplicated or dropped.
    pub altered: AtomicU64,
    /// Requests forwarded upstream.
    pub forwarded: AtomicU64,
}

fn flip_bit(b: &mut [u8]) {
    if let Some(first) = b.first_mut() {
        *first ^= 0x01;
    }
}

/// Run the relay until `stop` is set. `log` receives one line per event.
pub fn run(
    listener: TcpListener,
    upstream: String,
    mode: RelayMode,
    stop: Arc<AtomicBool>,
    stats: Arc<RelayStats>,
    log: Arc<dyn Fn(String) + Send + Sync>,
) -> io::Result<()> {
    listener.set_nonblocking(true)?;
    let captured: Arc<Mutex<Option<Vec<u8>>>> = Arc::new(Mutex::new(None));
    while !stop.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((client, _)) => {
                let (upstream, captured, stats, log) = (upstream.clone(), captured.clone(), stats.clone(), log.clone());
                thread::spawn(move || {
                    let _ = relay_connection(client, &upstream, mode, &captured, &stats, &*log);
                });
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => thread::sleep(Duration::from_millis(2)),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

fn relay_connection(
    mut client: TcpStream,
    upstream_addr: &str,
    mode: RelayMode,
    captured: &Mutex<Option<Vec<u8>>>,
    stats: &RelayStats,
    log: &(dyn Fn(String) + Send + Sync),
) -> io::Result<()> {
    let _ = client.set_nonblocking(false);
    let _ = client.set_nodelay(true);
    client.set_read_timeout(Some(Duration::from_secs(8)))?;
    let mut upstream: Option<TcpStream> = None;
    loop {
        let mut request = read_frame(&mut client)?;
        stats.requests.fetch_add(1, Ordering::Relaxed);
        let decoded = Message::decode(&request).ok();
        let is_probe = matches!(decoded, Some(Message::Probe { .. }));

        if let RelayMode::DropProbes(pct) = mode {
            let roll = u16::from_be_bytes(util::random::<2>()) % 100;
            if is_probe && roll < u16::from(pct) {
                stats.altered.fetch_add(1, Ordering::Relaxed);
                log("action=drop kind=Probe".into());
                return Ok(());
            }
        }
        if let RelayMode::Delay(ms) = mode {
            thread::sleep(Duration::from_millis(ms));
        }
        match (&mode, decoded) {
            (RelayMode::TamperPayload, Some(Message::Payload { session_id, seq, mut ciphertext })) => {
                flip_bit(&mut ciphertext);
                request = Message::Payload { session_id, seq, ciphertext }.encode();
                stats.altered.fetch_add(1, Ordering::Relaxed);
                log("action=tamper kind=Payload".into());
            }
            (RelayMode::TamperProbe, Some(Message::Probe { session_id, probe_id, kind, seq, mut body, mut mac })) => {
                if body.is_empty() {
                    flip_bit(&mut mac);
                } else {
                    flip_bit(&mut body);
                }
                request = Message::Probe { session_id, probe_id, kind, seq, body, mac }.encode();
                stats.altered.fetch_add(1, Ordering::Relaxed);
                log("action=tamper kind=Probe".into());
            }
            _ => {}
        }

        if upstream.is_none() {
            let s = TcpStream::connect_timeout(
                &std::net::ToSocketAddrs::to_socket_addrs(upstream_addr)?
                    .next()
                    .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "upstream address"))?,
                Duration::from_secs(5),
            )?;
            let _ = s.set_nodelay(true);
            s.set_read_timeout(Some(Duration::from_secs(8)))?;
            upstream = Some(s);
        }
        let up = upstream.as_mut().expect("upstream connected");
        write_frame(up, &request)?;
        stats.forwarded.fetch_add(1, Ordering::Relaxed);
        let mut response = read_frame(up)?;

        let mut send_twice = false;
        match (&mode, Message::decode(&response).ok()) {
            (RelayMode::ForgeReply, Some(Message::ProbeReply { session_id, probe_id, seq, mut mac })) => {
                flip_bit(&mut mac);
                response = Message::ProbeReply { session_id, probe_id, seq, mac }.encode();
                stats.altered.fetch_add(1, Ordering::Relaxed);
                log("action=forge kind=ProbeReply".into());
            }
            (RelayMode::ReplayProbeReply, Some(Message::ProbeReply { .. })) => {
                let mut slot = captured.lock().unwrap_or_else(|e| e.into_inner());
                match slot.as_ref() {
                    Some(old) => {
                        response = old.clone();
                        stats.altered.fetch_add(1, Ordering::Relaxed);
                        log("action=replay kind=ProbeReply".into());
                    }
                    None => *slot = Some(response.clone()),
                }
            }
            (RelayMode::DuplicateReply, Some(Message::ProbeReply { .. })) => {
                send_twice = true;
                stats.altered.fetch_add(1, Ordering::Relaxed);
                log("action=duplicate kind=ProbeReply".into());
            }
            _ => {}
        }
        write_frame(&mut client, &response)?;
        if send_twice {
            write_frame(&mut client, &response)?;
        }
    }
}
