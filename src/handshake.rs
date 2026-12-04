//! Authenticated key agreement transcripts (protocol version 2).
//!
//! The sender signs a hello that names the intended recipient, so a hello
//! cannot be replayed to a different receiver. The receiver signs an ack that
//! binds the hello digest, its own ephemeral X25519 key and the ML-KEM
//! ciphertext. Both signatures are hybrid (Ed25519 and ML-DSA-65). Session keys
//! are derived from both key-agreement secrets and the hash of both signed inputs.

use crate::crypto::sha256;
use crate::extensions::Extensions;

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
    /// Sender ephemeral ML-KEM-768 encapsulation key.
    pub kem_ek: &'a [u8],
    /// Sender public keys (Ed25519, then ML-DSA-65).
    pub sender_pk: &'a [u8],
    /// Intended receiver's identity id.
    pub recipient: &'a [u8; 32],
    /// Extension block.
    pub extensions: &'a Extensions,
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
    v.extend_from_slice(f.kem_ek);
    v.extend_from_slice(f.sender_pk);
    v.extend_from_slice(f.recipient);
    v.extend_from_slice(&f.extensions.to_bytes());
    v
}

/// Bytes signed by the receiver in the hello acknowledgement.
pub fn ack_input(
    version: u8,
    hello_digest: &[u8; 32],
    session_id: &[u8; 16],
    recv_eph: &[u8; 32],
    kem_ct: &[u8],
    recv_pk: &[u8],
    extensions: &Extensions,
) -> Vec<u8> {
    let mut v = b"pathguard/v1/ack".to_vec();
    v.push(version);
    v.extend_from_slice(hello_digest);
    v.extend_from_slice(session_id);
    v.extend_from_slice(recv_eph);
    v.extend_from_slice(kem_ct);
    v.extend_from_slice(recv_pk);
    v.extend_from_slice(&extensions.to_bytes());
    v
}

/// Transcript hash used as the HKDF salt.
pub fn transcript(hello_in: &[u8], ack_in: &[u8]) -> [u8; 32] {
    sha256(&[hello_in, ack_in])
}
