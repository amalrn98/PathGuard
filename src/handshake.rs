//! Authenticated key agreement transcripts.
//!
//! The sender signs a hello that names the intended recipient, so a hello
//! cannot be replayed to a different receiver. The receiver signs an ack that
//! binds the hello digest and its own ephemeral key (and, in version 2, the
//! ML-KEM ciphertext). Session keys are derived from the key-agreement secret
//! and the hash of both signed inputs.

use crate::crypto::sha256;

/// The signed fields of a hello.
pub struct HelloFields<'a> {
    /// Version the hello is written in.
    pub version: u8,
    /// Highest version the sender implements.
    pub max_version: u8,
    /// Session id.
    pub session_id: &'a [u8; 16],
    /// Sender clock, Unix seconds.
    pub timestamp: u64,
    /// Sender ephemeral X25519 key.
    pub sender_eph: &'a [u8; 32],
    /// Sender ephemeral ML-KEM encapsulation key (version 2).
    pub kem_ek: Option<&'a [u8]>,
    /// Sender identity.
    pub sender_id: &'a [u8; 32],
    /// Intended receiver identity.
    pub recipient: &'a [u8; 32],
}

/// Bytes signed by the sender in the hello message. The labels are fixed domain-separation
/// strings; the protocol version is carried by the signed `version` and `max_version` bytes.
pub fn hello_input(f: &HelloFields<'_>) -> Vec<u8> {
    let mut v = b"pathguard/v1/hello".to_vec();
    v.push(f.version);
    v.push(f.max_version);
    v.extend_from_slice(f.session_id);
    v.extend_from_slice(&f.timestamp.to_be_bytes());
    v.extend_from_slice(f.sender_eph);
    if let Some(ek) = f.kem_ek {
        v.extend_from_slice(ek);
    }
    v.extend_from_slice(f.sender_id);
    v.extend_from_slice(f.recipient);
    v
}

/// Bytes signed by the receiver in the hello acknowledgement.
pub fn ack_input(
    version: u8,
    hello_digest: &[u8; 32],
    session_id: &[u8; 16],
    recv_eph: &[u8; 32],
    kem_ct: Option<&[u8]>,
    recv_id: &[u8; 32],
) -> Vec<u8> {
    let mut v = b"pathguard/v1/ack".to_vec();
    v.push(version);
    v.extend_from_slice(hello_digest);
    v.extend_from_slice(session_id);
    v.extend_from_slice(recv_eph);
    if let Some(ct) = kem_ct {
        v.extend_from_slice(ct);
    }
    v.extend_from_slice(recv_id);
    v
}

/// Transcript hash used as the HKDF salt.
pub fn transcript(hello_in: &[u8], ack_in: &[u8]) -> [u8; 32] {
    sha256(&[hello_in, ack_in])
}
