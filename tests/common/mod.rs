//! Shared helpers for integration tests: a hand-rolled sender handshake, so tests
//! can drive a `Receiver` directly with exact bytes.
#![allow(dead_code)]

use pathguard::clock::ManualClock;
use pathguard::crypto::{self, Ephemeral, Identity, KemEphemeral, PublicIdentity, PublicKeys, SessionKeys};
use pathguard::handshake::{ack_input, hello_input, transcript, HelloFields};
use pathguard::message::{Message, RejectCode, SessionId};
use pathguard::{util, version, Receiver};
use std::sync::Arc;

pub fn reject(bytes: &[u8]) -> Option<RejectCode> {
    match Message::decode(bytes) {
        Ok(Message::Reject { code }) => Some(code),
        _ => None,
    }
}

/// A fully built Hello and the secrets needed to finish the handshake.
pub struct PendingHello {
    pub bytes: Vec<u8>,
    pub session_id: SessionId,
    version: u8,
    eph: Ephemeral,
    kem: KemEphemeral,
    hello_in: Vec<u8>,
    recipient: PublicIdentity,
}

pub fn make_hello(sender: &Identity, recipient: &PublicIdentity) -> PendingHello {
    make_hello_at(sender, recipient, NOW)
}

/// Fixed test time, matching `receiver_at`.
pub const NOW: u64 = 1_700_000_000;

pub fn make_hello_at(sender: &Identity, recipient: &PublicIdentity, timestamp: u64) -> PendingHello {
    make_hello_versioned(sender, recipient, timestamp, version::LATEST, version::LATEST)
}

/// A hello with the given version bytes (layout of version 2) from a sender whose highest version is `max_version`.
pub fn make_hello_versioned(
    sender: &Identity,
    recipient: &PublicIdentity,
    timestamp: u64,
    ver: u8,
    max_version: u8,
) -> PendingHello {
    make_hello_full(sender, recipient, timestamp, ver, max_version, pathguard::extensions::Extensions::none())
}

/// A hello with the given version bytes and extension block.
#[allow(dead_code)]
pub fn make_hello_full(
    sender: &Identity,
    recipient: &PublicIdentity,
    timestamp: u64,
    ver: u8,
    max_version: u8,
    extensions: pathguard::extensions::Extensions,
) -> PendingHello {
    let session_id = util::random::<16>();
    let eph = Ephemeral::generate();
    let kem = KemEphemeral::generate();
    let kem_ek = Box::new(kem.public());
    let sender_pk = sender.public_keys().to_bytes();
    let hello_in = hello_input(&HelloFields {
        version: ver,
        max_version,
        session_id: &session_id,
        timestamp,
        sender_eph: &eph.public,
        kem_ek: &kem_ek[..],
        sender_pk: &sender_pk[..],
        recipient: &recipient.0,
        extensions: &extensions,
    });
    let bytes = Message::Hello {
        version: ver,
        max_version,
        session_id,
        timestamp,
        sender_eph: eph.public,
        kem_ek,
        sender_pk,
        recipient: recipient.0,
        extensions,
        sig: sender.sign(&hello_in),
    }
    .encode();
    PendingHello { bytes, session_id, version: ver, eph, kem, hello_in, recipient: *recipient }
}

impl PendingHello {
    /// Verify the receiver's ack and derive the session keys.
    pub fn finish(self, ack: &[u8]) -> Option<SessionKeys> {
        match Message::decode(ack).ok()? {
            Message::HelloAck { version, session_id, recv_eph, kem_ct, recv_pk, extensions, sig } => {
                let keys = PublicKeys::from_bytes(&recv_pk);
                if session_id != self.session_id || keys.id() != self.recipient || version != self.version {
                    return None;
                }
                let ai = ack_input(
                    version,
                    &crypto::sha256(&[&self.hello_in]),
                    &session_id,
                    &recv_eph,
                    &kem_ct[..],
                    &recv_pk[..],
                    &extensions,
                );
                if !keys.verify(&ai, &sig) {
                    return None;
                }
                let mut shared = self.eph.agree(&recv_eph).ok()?.to_vec();
                shared.extend_from_slice(&self.kem.decapsulate(&kem_ct));
                Some(crypto::derive_session_keys(&shared, &transcript(&self.hello_in, &ai)))
            }
            _ => None,
        }
    }
}

/// Run a complete handshake against a receiver.
pub fn handshake(recv: &mut Receiver, sender: &Identity) -> Option<(SessionId, SessionKeys)> {
    let h = make_hello(sender, &recv.public());
    let sid = h.session_id;
    let ack = recv.handle(&h.bytes);
    h.finish(&ack).map(|k| (sid, k))
}

/// A receiver on a manual clock that starts at [`NOW`].
pub fn new_receiver() -> (Receiver, ManualClock) {
    let clock = ManualClock::new(NOW);
    let recv = Receiver::new(Identity::generate()).with_clock(Arc::new(clock.clone()));
    (recv, clock)
}
