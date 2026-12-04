//! # PathGuard
//!
//! An experimental, decoy-assisted, authenticated data transmission protocol.
//! The sender verifies the communication environment before it releases the
//! encrypted payload.
//!
//! Cryptographic endpoint authentication and authenticated encryption provide
//! the security guarantees. Decoys, canaries and multi-path checks add
//! detection signals on top of them. They are not a substitute.
//!
//! **Status: alpha. Not audited. Do not use to protect real secrets.**
//! See "Status and maturity" in the README for what that means and what would change it.
//!
//! ```
//! use pathguard::sim::{self, World};
//! use pathguard::Policy;
//!
//! let world = World::new();
//! let sender = world.sender(Policy::balanced());
//! let mut paths = vec![world.honest_path("p1", &["isp-a", "ix-1"], 1)];
//! let report = sender.send(b"hello", &mut paths).unwrap();
//! assert!(report.delivered);
//! assert_eq!(world.take_delivered(), vec![b"hello".to_vec()]);
//! # let _ = sim::PAYLOAD;
//! ```

#![deny(unsafe_code)]

pub mod allowlist;
pub mod canary;
pub mod canary_journal;
pub mod canary_service;
pub mod clock;
pub mod codec;
pub mod crypto;
pub mod detect;
pub mod error;
pub mod extensions;
pub mod handshake;
pub mod identity_file;
pub mod limits;
pub mod message;
pub mod multipath;
pub mod padding;
pub mod path;
pub mod pinning;
pub mod policy;
pub mod receiver;
pub mod relay;
pub mod sender;
pub mod service;
pub mod sim;
pub mod source;
pub mod transport;
pub mod util;
pub mod version;

pub use crypto::{Identity, PublicIdentity};
pub use error::{Error, Result};
pub use path::{Path, PathError, PathResponse};
pub use policy::Policy;
pub use receiver::{Receiver, ReceiverConfig, ReceiverStats, SenderPolicy};
pub use sender::{CanaryStatus, LateCanaryEvent, SendError, SendReport, Sender};
pub use transport::TcpPath;
