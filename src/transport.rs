//! Real TCP transport.
//!
//! A [`TcpPath`] is a [`Path`] over TCP. Each exchange opens a connection, sends one
//! length-prefixed frame and reads the reply frame(s). A [`serve`] loop runs a
//! [`Receiver`] behind a `TcpListener`.
//!
//! Framing: a 4-byte big-endian length, then the encoded protocol message. The length
//! is bounded by [`MAX_MESSAGE`] before any memory is allocated for the frame.
//!
//! The transport adds no security of its own. Everything the network can influence is
//! authenticated or bounded by the protocol layer above it.

use crate::limits::MAX_MESSAGE;
use crate::message::{Message, RejectCode, TAG_HELLO};
use crate::path::{Path, PathError, PathResponse};
use crate::receiver::Receiver;
use crate::source::SourceGroup;
use std::collections::HashMap;
use std::io::{self, Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

/// Largest frame accepted or written.
pub const MAX_FRAME: usize = MAX_MESSAGE;

/// Read one frame. Rejects zero-length and oversized frames before allocating.
pub fn read_frame<R: Read>(r: &mut R) -> io::Result<Vec<u8>> {
    let mut len = [0u8; 4];
    r.read_exact(&mut len)?;
    let n = u32::from_be_bytes(len) as usize;
    if n == 0 || n > MAX_FRAME {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid frame length"));
    }
    let mut data = vec![0u8; n];
    r.read_exact(&mut data)?;
    Ok(data)
}

/// Write one frame.
///
/// Length and body go out in one write. With `TCP_NODELAY` two writes became two segments, so every
/// exchange waited for the later of two independently delayed packets in each direction. On a jittered path
/// that biased request/reply time above the single-packet TCP handshake (bench run 47183850741: +3.5 ms
/// median gap on a direct link with no relay), which the TransportSplit diagnostic read as a relay.
pub fn write_frame<W: Write>(w: &mut W, data: &[u8]) -> io::Result<()> {
    if data.is_empty() || data.len() > MAX_FRAME {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid frame length"));
    }
    let mut frame = Vec::with_capacity(4 + data.len());
    frame.extend_from_slice(&(data.len() as u32).to_be_bytes());
    frame.extend_from_slice(data);
    w.write_all(&frame)?;
    w.flush()
}

/// One TCP route to a receiver.
pub struct TcpPath {
    id: String,
    addr: String,
    hops: Vec<String>,
    connect_timeout: Duration,
    io_timeout: Duration,
    extra_reply_window: Option<Duration>,
    bind: Option<IpAddr>,
}

impl TcpPath {
    /// New path. `hops` are infrastructure identifiers (ASNs, router ids) used only
    /// for diversity scoring. Pass an empty list if unknown.
    pub fn new(id: impl Into<String>, addr: impl Into<String>, hops: Vec<String>) -> Self {
        Self {
            id: id.into(),
            addr: addr.into(),
            hops,
            connect_timeout: Duration::from_secs(5),
            io_timeout: Duration::from_secs(8),
            extra_reply_window: None,
            bind: None,
        }
    }

    /// Connect from this local address (it must be configured on the host). Off by default.
    pub fn with_bind(mut self, source: IpAddr) -> Self {
        self.bind = Some(source);
        self
    }

    /// Set the connect and read/write timeouts.
    pub fn with_timeouts(mut self, connect: Duration, io: Duration) -> Self {
        self.connect_timeout = connect;
        self.io_timeout = io;
        self
    }

    /// After the first reply, keep reading for this long and return any further frames
    /// as extra replies. Needed to observe duplicated replies. Off by default.
    pub fn with_extra_reply_window(mut self, window: Duration) -> Self {
        self.extra_reply_window = Some(window);
        self
    }
}

fn classify(e: &io::Error) -> PathError {
    match e.kind() {
        io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock => PathError::Timeout,
        _ => PathError::Closed,
    }
}

impl Path for TcpPath {
    fn id(&self) -> &str {
        &self.id
    }

    fn hops(&self) -> &[String] {
        &self.hops
    }

    fn exchange(&mut self, request: &[u8]) -> Result<PathResponse, PathError> {
        let addr = self.addr.to_socket_addrs().map_err(|_| PathError::Closed)?.next().ok_or(PathError::Closed)?;
        let connect_started = Instant::now();
        let mut stream = connect_from(self.bind, addr, self.connect_timeout).map_err(|e| classify(&e))?;
        let connect = connect_started.elapsed();
        let _ = stream.set_nodelay(true);
        stream.set_read_timeout(Some(self.io_timeout)).map_err(|_| PathError::Closed)?;
        stream.set_write_timeout(Some(self.io_timeout)).map_err(|_| PathError::Closed)?;
        let started = Instant::now();
        write_frame(&mut stream, request).map_err(|e| classify(&e))?;
        let first = read_frame(&mut stream).map_err(|e| classify(&e))?;
        let rtt = started.elapsed();
        let mut replies = vec![first];
        if let Some(window) = self.extra_reply_window {
            let _ = stream.set_read_timeout(Some(window));
            while replies.len() < 8 {
                match read_frame(&mut stream) {
                    Ok(extra) => replies.push(extra),
                    Err(_) => break,
                }
            }
        }
        Ok(PathResponse { replies, rtt, connect: Some(connect) })
    }
}

/// Settings for [`serve`].
#[derive(Debug, Clone)]
pub struct ServeConfig {
    /// A connection that sends nothing for this long is closed.
    pub read_timeout: Duration,
    /// Connections served at once. Further connections are dropped immediately.
    pub max_connections: usize,
    /// Hello messages one source IP may send per window before the transport answers `Busy`
    /// itself, without involving the receiver. Sources are grouped (IPv4 address, IPv6 /56).
    /// `0` disables the limit. Senders behind one shared address (NAT) share this budget.
    pub per_ip_hellos_per_window: u32,
    /// Length of the per-IP window.
    pub per_ip_window: Duration,
}

impl Default for ServeConfig {
    fn default() -> Self {
        Self {
            read_timeout: Duration::from_secs(8),
            max_connections: 256,
            per_ip_hellos_per_window: 64,
            per_ip_window: Duration::from_secs(10),
        }
    }
}

/// Transport-level counters of [`serve_counted`], read by the metrics endpoint (`service`).
#[derive(Debug, Default)]
pub struct ServeCounters {
    /// Connections accepted and handed to a worker.
    pub connections_accepted: AtomicU64,
    /// Connections dropped because `max_connections` were already open.
    pub connections_refused: AtomicU64,
    /// Hellos answered `Busy` by the per-source limit, before the receiver saw them.
    pub hellos_busy_per_source: AtomicU64,
    /// Payloads delivered.
    pub payloads_delivered: AtomicU64,
    /// Plaintext bytes delivered.
    pub payload_bytes_delivered: AtomicU64,
}

/// Most source addresses tracked at once. Beyond this, new addresses are not tracked and only
/// the receiver's global limit applies to them (bounded memory beats a perfect limiter).
const MAX_TRACKED_IPS: usize = 65_536;

struct IpLimiter {
    limit: u32,
    window: Duration,
    seen: Mutex<HashMap<SourceGroup, (Instant, u32)>>,
}

impl IpLimiter {
    fn new(limit: u32, window: Duration) -> Self {
        Self { limit, window, seen: Mutex::new(HashMap::new()) }
    }

    /// Record one hello from `ip`. False if its source group (IPv4 address, IPv6 /56) is over its budget.
    fn allow(&self, ip: IpAddr) -> bool {
        let ip = SourceGroup::of(ip);
        if self.limit == 0 {
            return true;
        }
        let now = Instant::now();
        let mut seen = self.seen.lock().unwrap_or_else(|e| e.into_inner());
        if seen.len() >= MAX_TRACKED_IPS && !seen.contains_key(&ip) {
            seen.retain(|_, (start, _)| now.duration_since(*start) < self.window);
            if seen.len() >= MAX_TRACKED_IPS {
                return true;
            }
        }
        let entry = seen.entry(ip).or_insert((now, 0));
        if now.duration_since(entry.0) >= self.window {
            *entry = (now, 0);
        }
        if entry.1 >= self.limit {
            return false;
        }
        entry.1 += 1;
        true
    }
}

/// Open a TCP connection to `target`, from the local address `source` if given (port chosen by the
/// kernel). Test and measurement tool: lets one host act as many sources, for example several
/// 127.0.0.x addresses, or addresses added to a namespace in the bench.
pub fn connect_from(source: Option<IpAddr>, target: SocketAddr, timeout: Duration) -> io::Result<TcpStream> {
    let Some(src) = source else {
        return TcpStream::connect_timeout(&target, timeout);
    };
    let domain = if target.is_ipv4() { socket2::Domain::IPV4 } else { socket2::Domain::IPV6 };
    let sock = socket2::Socket::new(domain, socket2::Type::STREAM, Some(socket2::Protocol::TCP))?;
    sock.bind(&SocketAddr::new(src, 0).into())?;
    sock.connect_timeout(&target.into(), timeout)?;
    Ok(sock.into())
}

/// Accept connections on `listener` and pass each to `on_conn` until `stop` is set.
///
/// The accept blocks, so a connection is handed over as soon as the kernel has it. (A non-blocking accept
/// polled every 2 ms used to delay each connection by up to 2 ms after the TCP handshake had completed, which
/// showed up as a gap between connect time and request/reply time on every direct path.) A watcher thread
/// checks `stop` every 50 ms and then connects to the listener once to wake the blocking accept.
pub fn accept_until<F>(listener: &TcpListener, stop: &Arc<AtomicBool>, mut on_conn: F) -> io::Result<()>
where
    F: FnMut(TcpStream, SocketAddr),
{
    listener.set_nonblocking(false)?;
    let local = listener.local_addr()?;
    let wake = match local.ip() {
        IpAddr::V4(ip) if ip.is_unspecified() => SocketAddr::new(Ipv4Addr::LOCALHOST.into(), local.port()),
        IpAddr::V6(ip) if ip.is_unspecified() => SocketAddr::new(Ipv6Addr::LOCALHOST.into(), local.port()),
        _ => local,
    };
    let done = Arc::new(AtomicBool::new(false));
    let watcher = {
        let (stop, done) = (stop.clone(), done.clone());
        thread::spawn(move || {
            while !stop.load(Ordering::Relaxed) && !done.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_millis(50));
            }
            if !done.load(Ordering::Relaxed) {
                let _ = TcpStream::connect_timeout(&wake, Duration::from_secs(1));
            }
        })
    };
    let result = loop {
        if stop.load(Ordering::Relaxed) {
            break Ok(());
        }
        match listener.accept() {
            Ok((stream, peer)) => {
                if stop.load(Ordering::Relaxed) {
                    break Ok(());
                }
                on_conn(stream, peer);
            }
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::Interrupted | io::ErrorKind::WouldBlock | io::ErrorKind::ConnectionAborted
                ) => {}
            Err(e) => break Err(e),
        }
    };
    done.store(true, Ordering::Relaxed);
    let _ = watcher.join();
    result
}

/// Serve a receiver on `listener` until `stop` is set. `on_delivery` is called once per
/// delivered payload, before the acknowledgement is written.
pub fn serve<F>(
    receiver: Arc<Mutex<Receiver>>,
    listener: TcpListener,
    stop: Arc<AtomicBool>,
    cfg: ServeConfig,
    on_delivery: F,
) -> io::Result<()>
where
    F: Fn(Vec<u8>) + Send + Sync + 'static,
{
    serve_counted(receiver, listener, stop, cfg, Arc::new(ServeCounters::default()), on_delivery)
}

/// [`serve`], counting connections, per-source refusals and deliveries in `counters`.
pub fn serve_counted<F>(
    receiver: Arc<Mutex<Receiver>>,
    listener: TcpListener,
    stop: Arc<AtomicBool>,
    cfg: ServeConfig,
    counters: Arc<ServeCounters>,
    on_delivery: F,
) -> io::Result<()>
where
    F: Fn(Vec<u8>) + Send + Sync + 'static,
{
    let on_delivery = Arc::new(on_delivery);
    let active = Arc::new(AtomicUsize::new(0));
    let limiter = Arc::new(IpLimiter::new(cfg.per_ip_hellos_per_window, cfg.per_ip_window));
    accept_until(&listener, &stop, |stream, peer| {
        if active.load(Ordering::Relaxed) >= cfg.max_connections {
            counters.connections_refused.fetch_add(1, Ordering::Relaxed);
            drop(stream);
            return;
        }
        counters.connections_accepted.fetch_add(1, Ordering::Relaxed);
        active.fetch_add(1, Ordering::Relaxed);
        let counters = counters.clone();
        let receiver = receiver.clone();
        let on_delivery = on_delivery.clone();
        let active = active.clone();
        let limiter = limiter.clone();
        let read_timeout = cfg.read_timeout;
        thread::spawn(move || {
            handle_connection(stream, peer.ip(), &receiver, &limiter, &counters, read_timeout, &*on_delivery);
            active.fetch_sub(1, Ordering::Relaxed);
        });
    })
}

fn handle_connection(
    mut stream: TcpStream,
    peer: IpAddr,
    receiver: &Mutex<Receiver>,
    limiter: &IpLimiter,
    counters: &ServeCounters,
    read_timeout: Duration,
    on_delivery: &(dyn Fn(Vec<u8>) + Send + Sync),
) {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_nodelay(true);
    let _ = stream.set_read_timeout(Some(read_timeout));
    let _ = stream.set_write_timeout(Some(read_timeout));
    while let Ok(request) = read_frame(&mut stream) {
        if request.first() == Some(&TAG_HELLO) && !limiter.allow(peer) {
            counters.hellos_busy_per_source.fetch_add(1, Ordering::Relaxed);
            let busy = Message::Reject { code: RejectCode::Busy }.encode();
            if write_frame(&mut stream, &busy).is_err() {
                break;
            }
            continue;
        }
        let (response, delivered) = {
            let mut r = receiver.lock().unwrap_or_else(|e| e.into_inner());
            let response = r.handle_from(&request, Some(peer));
            (response, r.take_delivered())
        };
        for payload in delivered {
            counters.payloads_delivered.fetch_add(1, Ordering::Relaxed);
            counters.payload_bytes_delivered.fetch_add(payload.len() as u64, Ordering::Relaxed);
            on_delivery(payload);
        }
        if write_frame(&mut stream, &response).is_err() {
            break;
        }
    }
}
