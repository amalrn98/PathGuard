//! Wire-format freeze: compatibility between builds and versions (protocol version 2 frozen).
//!
//! * A hello from a later version, in a layout this build cannot parse, gets `VersionReject` listing what this
//!   build accepts, so a later sender can fall back.
//! * Unknown non-critical extensions are ignored; unknown critical ones refuse the hello.
//! * The extension block is signed: changing it in transit breaks the signature.
//! * A hello ack carrying an unknown critical extension fails the sender's handshake.

mod common;

use common::{make_hello_full, new_receiver, reject, NOW};
use pathguard::crypto::{self, Identity};
use pathguard::extensions::{Extensions, CRITICAL};
use pathguard::handshake::{ack_input, hello_input, HelloFields};
use pathguard::message::{Message, RejectCode};
use pathguard::path::{Path, PathError, PathResponse};
use pathguard::{version, Policy, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

fn is_ack(b: &[u8]) -> bool {
    matches!(Message::decode(b), Ok(Message::HelloAck { .. }))
}

fn receiver_and_sender() -> (Receiver, Identity) {
    let (mut recv, _) = new_receiver();
    let alice = Identity::generate();
    recv.allow_sender(alice.public());
    (recv, alice)
}

#[test]
fn a_later_version_with_an_unknown_layout_gets_the_accepted_list() {
    let (mut recv, _) = receiver_and_sender();
    for later in [3u8, 4, 200, 255] {
        // Tag, version, then bytes this build has no layout for.
        let mut hello = vec![1u8, later, later];
        hello.extend_from_slice(&[0xab; 300]);
        match Message::decode(&recv.handle(&hello)) {
            Ok(Message::VersionReject { versions }) => assert_eq!(versions, vec![version::V2], "version {later}"),
            other => panic!("version {later}: {other:?}"),
        }
    }
}

#[test]
fn a_version_two_hello_from_a_sender_that_also_speaks_version_three_is_accepted() {
    // A later sender that falls back to 2 keeps max_version at its real maximum. This build does not accept 3,
    // so the downgrade check does not fire.
    let (mut recv, alice) = receiver_and_sender();
    let h = make_hello_full(&alice, &recv.public(), NOW, version::V2, 3, Extensions::none());
    let ack = recv.handle(&h.bytes);
    assert!(is_ack(&ack));
    assert!(h.finish(&ack).is_some());
}

#[test]
fn unknown_non_critical_extensions_are_ignored_and_the_session_works() {
    let (mut recv, alice) = receiver_and_sender();
    let ext = Extensions::new(vec![(0x0001, b"future".to_vec()), (0x7fff, vec![0; 1000])]).unwrap();
    let h = make_hello_full(&alice, &recv.public(), NOW, version::V2, version::V2, ext);
    let ack = recv.handle(&h.bytes);
    assert!(is_ack(&ack));
    let keys = h.finish(&ack).expect("both sides derive keys over the same transcript, extensions included");
    let _ = keys.payload;
}

#[test]
fn unknown_critical_extensions_refuse_the_hello() {
    let (mut recv, alice) = receiver_and_sender();
    for t in [CRITICAL, CRITICAL | 1, 0xffff] {
        let ext = Extensions::new(vec![(1, vec![]), (t, vec![1])]).unwrap();
        let h = make_hello_full(&alice, &recv.public(), NOW, version::V2, version::V2, ext);
        assert_eq!(reject(&recv.handle(&h.bytes)), Some(RejectCode::UnsupportedExtension), "{t:#x}");
    }
    assert_eq!(recv.session_count(), 0);
}

#[test]
fn the_extension_block_is_signed() {
    let (mut recv, alice) = receiver_and_sender();
    let ext = Extensions::new(vec![(0x0005, vec![1, 2, 3])]).unwrap();
    let h = make_hello_full(&alice, &recv.public(), NOW, version::V2, version::V2, ext);
    let Ok(Message::Hello {
        version,
        max_version,
        session_id,
        timestamp,
        sender_eph,
        kem_ek,
        sender_pk,
        recipient,
        sig,
        ..
    }) = Message::decode(&h.bytes)
    else {
        panic!()
    };
    for changed in [
        Extensions::none(),
        Extensions::new(vec![(0x0005, vec![1, 2, 4])]).unwrap(),
        Extensions::new(vec![(0x0006, vec![1, 2, 3])]).unwrap(),
    ] {
        let forged = Message::Hello {
            version,
            max_version,
            session_id,
            timestamp,
            sender_eph,
            kem_ek: kem_ek.clone(),
            sender_pk: sender_pk.clone(),
            recipient,
            extensions: changed,
            sig: sig.clone(),
        };
        assert_eq!(reject(&recv.handle(&forged.encode())), Some(RejectCode::AuthFailed));
    }
}

/// Answers with a real receiver, then re-signs its ack with an extra extension (it holds the receiver identity).
struct ExtendingReceiver {
    recv: Arc<Mutex<Receiver>>,
    identity: Identity,
    ext: Extensions,
    hops: Vec<String>,
}

impl Path for ExtendingReceiver {
    fn id(&self) -> &str {
        "extending"
    }
    fn hops(&self) -> &[String] {
        &self.hops
    }
    fn exchange(&mut self, request: &[u8]) -> Result<PathResponse, PathError> {
        let mut reply = self.recv.lock().unwrap().handle(request);
        if let (
            Ok(Message::Hello {
                version,
                max_version,
                session_id,
                timestamp,
                sender_eph,
                kem_ek,
                sender_pk,
                recipient,
                extensions,
                ..
            }),
            Ok(Message::HelloAck { recv_eph, kem_ct, recv_pk, .. }),
        ) = (Message::decode(request), Message::decode(&reply))
        {
            let hi = hello_input(&HelloFields {
                version,
                max_version,
                session_id: &session_id,
                timestamp,
                sender_eph: &sender_eph,
                kem_ek: &kem_ek[..],
                sender_pk: &sender_pk[..],
                recipient: &recipient,
                extensions: &extensions,
            });
            let ai = ack_input(
                version,
                &crypto::sha256(&[&hi]),
                &session_id,
                &recv_eph,
                &kem_ct[..],
                &recv_pk[..],
                &self.ext,
            );
            reply = Message::HelloAck {
                version,
                session_id,
                recv_eph,
                kem_ct,
                recv_pk,
                extensions: self.ext.clone(),
                sig: self.identity.sign(&ai),
            }
            .encode();
        }
        Ok(PathResponse { replies: vec![reply], rtt: Duration::from_millis(1), connect: None })
    }
}

#[test]
fn an_ack_with_an_unknown_critical_extension_fails_the_handshake() {
    let seed = Identity::generate().seed_bytes();
    let mut recv = Receiver::new(Identity::from_seed(seed));
    recv.allow_any_authenticated_sender();
    let public = recv.public();
    let recv = Arc::new(Mutex::new(recv));
    let sender = Sender::new(Identity::generate(), public, Policy::baseline());
    let ext = Extensions::new(vec![(CRITICAL | 7, vec![])]).unwrap();
    let mut paths: Vec<Box<dyn Path>> = vec![Box::new(ExtendingReceiver {
        recv: recv.clone(),
        identity: Identity::from_seed(seed),
        ext,
        hops: vec!["x".into()],
    })];
    let rep = sender.send(b"data", &mut paths);
    let delivered = rep.as_ref().map(|r| r.delivered).unwrap_or(false);
    assert!(!delivered, "{rep:?}");
    assert!(format!("{rep:?}").contains("unknown critical extension"), "{rep:?}");
    assert!(recv.lock().unwrap().take_delivered().is_empty());
}
