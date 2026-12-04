//! Hybrid X25519 + ML-KEM-768 key agreement, protocol version 2 (issue #24, step 2).

use pathguard::crypto::{self, Identity, KemEphemeral, KEM_CT_LEN, KEM_EK_LEN};
use pathguard::message::{Message, RejectCode, TAG_HELLO};
use pathguard::path::{Path, PathError, PathResponse};
use pathguard::{version, Policy, Receiver, ReceiverConfig, Sender};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

mod common;
use common::{handshake, make_hello, make_hello_versioned, new_receiver, reject, NOW};

fn receiver_with_min(min_version: u8) -> Receiver {
    let (recv, _) = new_receiver();
    let cfg = ReceiverConfig { min_version, ..ReceiverConfig::default() };
    let mut recv = recv.with_config(cfg).unwrap();
    recv.allow_any_authenticated_sender();
    recv
}

// ---------------------------------------------------------------- known-answer tests

/// Cases from `tests/vectors/mlkem768_acvp.txt` (NIST ACVP, FIPS 203).
fn acvp_cases() -> Vec<(String, HashMap<String, Vec<u8>>)> {
    let text = include_str!("vectors/mlkem768_acvp.txt");
    let mut out = Vec::new();
    for block in text.split("\n\n") {
        let mut lines = block.lines().filter(|l| !l.starts_with('#') && !l.is_empty());
        let Some(head) = lines.next() else { continue };
        let kind = head.split(' ').next().unwrap().to_string();
        let fields = lines
            .map(|l| {
                let (k, v) = l.split_once(' ').unwrap();
                let bytes = if k == "passed" {
                    v.as_bytes().to_vec()
                } else {
                    (0..v.len()).step_by(2).map(|i| u8::from_str_radix(&v[i..i + 2], 16).unwrap()).collect()
                };
                (k.to_string(), bytes)
            })
            .collect();
        out.push((kind, fields));
    }
    out
}

fn arr<const N: usize>(v: &[u8]) -> [u8; N] {
    v.try_into().expect("vector field length")
}

#[test]
fn acvp_mlkem768_known_answers() {
    let cases = acvp_cases();
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for (kind, f) in &cases {
        match kind.as_str() {
            "keygen" => {
                let mut seed = [0u8; 64];
                seed[..32].copy_from_slice(&f["d"]);
                seed[32..].copy_from_slice(&f["z"]);
                let kp = KemEphemeral::from_seed(seed);
                assert_eq!(kp.public()[..], f["ek"][..], "keygen ek");
                assert_eq!(kp.private_bytes()[..], f["dk"][..], "keygen dk");
            }
            "encaps" => {
                let (c, k) = crypto::kem_encapsulate_with(&arr::<KEM_EK_LEN>(&f["ek"]), arr(&f["m"])).unwrap();
                assert_eq!(c[..], f["c"][..], "encaps c");
                assert_eq!(k[..], f["k"][..], "encaps k");
            }
            "decaps" => {
                // Modified ciphertexts ("passed 0") must give the implicit-rejection secret, not an error.
                let k = crypto::kem_decapsulate_raw(&arr(&f["dk"]), &arr::<KEM_CT_LEN>(&f["c"]));
                assert_eq!(k[..], f["k"][..], "decaps k");
            }
            "ekcheck" => {
                assert_eq!(crypto::kem_validate(&arr(&f["ek"])), f["passed"] == b"1", "encapsulation key check");
            }
            other => panic!("unknown vector kind {other}"),
        }
        *counts
            .entry(match kind.as_str() {
                "keygen" => "keygen",
                "encaps" => "encaps",
                "decaps" => "decaps",
                _ => "ekcheck",
            })
            .or_default() += 1;
    }
    assert_eq!(counts["keygen"], 25);
    assert_eq!(counts["encaps"], 25);
    assert_eq!(counts["decaps"], 10);
    assert_eq!(counts["ekcheck"], 10);
}

// ---------------------------------------------------------------- handshake

#[test]
fn default_handshake_is_hybrid() {
    let (mut recv, _) = new_receiver();
    recv.allow_any_authenticated_sender();
    let h = make_hello(&Identity::generate(), &recv.public());
    assert_eq!(h.bytes[1], version::V2);
    let ack = recv.handle(&h.bytes);
    match Message::decode(&ack).unwrap() {
        Message::HelloAck { version, kem_ct, .. } => {
            assert_eq!(version, version::V2);
            assert!(kem_ct.is_some());
        }
        other => panic!("expected an ack, got {other:?}"),
    }
    assert!(h.finish(&ack).is_some());
}

#[test]
fn classical_only_hello_is_refused_by_default() {
    let (mut recv, _) = new_receiver();
    recv.allow_any_authenticated_sender();
    let h = make_hello_versioned(&Identity::generate(), &recv.public(), NOW, version::V1, version::V1);
    match Message::decode(&recv.handle(&h.bytes)).unwrap() {
        Message::VersionReject { versions } => assert_eq!(versions, vec![version::V2]),
        other => panic!("expected VersionReject, got {other:?}"),
    }
    assert_eq!(recv.session_count(), 0);
    assert_eq!(recv.stats().rejected_version, 1);
}

#[test]
fn classical_hello_works_only_where_an_operator_allows_it() {
    let mut recv = receiver_with_min(version::V1);
    let h = make_hello_versioned(&Identity::generate(), &recv.public(), NOW, version::V1, version::V1);
    let ack = recv.handle(&h.bytes);
    assert!(h.finish(&ack).is_some(), "a v1-only sender still works at a receiver with min_version 1");
}

#[test]
fn downgrade_is_detected_on_the_wire() {
    // Both sides implement version 2; the hello is in version 1 (as after a forged VersionReject).
    let mut recv = receiver_with_min(version::V1);
    let h = make_hello_versioned(&Identity::generate(), &recv.public(), NOW, version::V1, version::V2);
    assert_eq!(reject(&recv.handle(&h.bytes)), Some(RejectCode::Downgrade));
    assert_eq!(recv.stats().rejected_downgrade, 1);
    assert_eq!(recv.session_count(), 0);
}

#[test]
fn hello_signature_covers_the_kem_key() {
    let (mut recv, _) = new_receiver();
    recv.allow_any_authenticated_sender();
    let mut bytes = make_hello(&Identity::generate(), &recv.public()).bytes;
    // The encapsulation key starts after tag, two version bytes, session id, timestamp and X25519 key.
    let ek_start = 1 + 2 + 16 + 8 + 32;
    bytes[ek_start + 100] ^= 1;
    assert_eq!(reject(&recv.handle(&bytes)), Some(RejectCode::AuthFailed));
    assert_eq!(recv.session_count(), 0);
}

#[test]
fn ack_signature_covers_the_kem_ciphertext() {
    let (mut recv, _) = new_receiver();
    recv.allow_any_authenticated_sender();
    let h = make_hello(&Identity::generate(), &recv.public());
    let mut ack = recv.handle(&h.bytes);
    let ct_start = 1 + 1 + 16 + 32;
    ack[ct_start + 10] ^= 1;
    assert!(h.finish(&ack).is_none(), "a modified ciphertext breaks the receiver's signature");
}

#[test]
fn invalid_kem_key_is_refused_without_a_session() {
    // A correctly signed hello whose encapsulation key fails the FIPS 203 modulus check.
    use pathguard::handshake::{hello_input, HelloFields};
    let (mut recv, _) = new_receiver();
    recv.allow_any_authenticated_sender();
    let sender = Identity::generate();
    let ek = [0xFFu8; KEM_EK_LEN];
    let (sid, eph) = ([7u8; 16], crypto::Ephemeral::generate().public);
    let hi = hello_input(&HelloFields {
        version: version::V2,
        max_version: version::V2,
        session_id: &sid,
        timestamp: NOW,
        sender_eph: &eph,
        kem_ek: Some(&ek),
        sender_id: &sender.public().0,
        recipient: &recv.public().0,
    });
    let bytes = Message::Hello {
        version: version::V2,
        max_version: version::V2,
        session_id: sid,
        timestamp: NOW,
        sender_eph: eph,
        kem_ek: Some(Box::new(ek)),
        sender_id: sender.public().0,
        recipient: recv.public().0,
        sig: sender.sign(&hi),
    }
    .encode();
    assert_eq!(reject(&recv.handle(&bytes)), Some(RejectCode::BadRequest));
    assert_eq!(recv.session_count(), 0);
}

#[test]
fn hybrid_sessions_agree_and_differ() {
    let (mut recv, _) = new_receiver();
    recv.allow_any_authenticated_sender();
    let sender = Identity::generate();
    let (_, a) = handshake(&mut recv, &sender).unwrap();
    let (_, b) = handshake(&mut recv, &sender).unwrap();
    assert_ne!(a.payload, b.payload, "fresh ephemeral keys give fresh session keys");
}

#[test]
fn handshake_sizes() {
    // Recorded for the DoS budget re-check (#26) and docs/PROTOCOL.md.
    let (mut recv, _) = new_receiver();
    recv.allow_any_authenticated_sender();
    let h = make_hello(&Identity::generate(), &recv.public());
    let ack = recv.handle(&h.bytes);
    assert_eq!(h.bytes.len(), 1 + 2 + 16 + 8 + 32 + KEM_EK_LEN + 32 + 32 + 64);
    assert_eq!(ack.len(), 1 + 1 + 16 + 32 + KEM_CT_LEN + 32 + 64);
    assert_eq!((h.bytes.len(), ack.len()), (1371, 1234));
    let v1 = make_hello_versioned(&Identity::generate(), &recv.public(), NOW, version::V1, version::V1);
    assert_eq!(v1.bytes.len(), 187);
}

// ---------------------------------------------------------------- sender fallback

/// An on-path attacker: answers every version 2 hello with a forged reply and forwards everything
/// else to a real receiver.
struct ForgeV2 {
    forged: Vec<u8>,
    recv: Arc<Mutex<Receiver>>,
    seen: Arc<Mutex<Vec<Vec<u8>>>>,
}

impl Path for ForgeV2 {
    fn id(&self) -> &str {
        "forge-v2"
    }
    fn hops(&self) -> &[String] {
        &[]
    }
    fn exchange(&mut self, request: &[u8]) -> Result<PathResponse, PathError> {
        self.seen.lock().unwrap().push(request.to_vec());
        let reply = if request.len() > 1 && request[0] == TAG_HELLO && request[1] == version::V2 {
            self.forged.clone()
        } else {
            self.recv.lock().unwrap().handle(request)
        };
        Ok(PathResponse { replies: vec![reply], rtt: Duration::from_millis(1), connect: None })
    }
}

#[test]
fn forged_version_reject_cannot_downgrade_two_hybrid_peers() {
    // The sender allows version 1, the receiver accepts 1 and 2, and an attacker answers the first
    // hello with "VersionReject [1]". The sender retries in version 1 with max_version 2, and the
    // receiver's downgrade check refuses it. Nothing is delivered.
    let recv = Arc::new(Mutex::new(receiver_with_min(version::V1)));
    let recipient = recv.lock().unwrap().public();
    let sender = Sender::new(Identity::generate(), recipient, Policy::baseline()).with_min_version(version::V1);
    let seen = Arc::new(Mutex::new(Vec::new()));
    let forged = Message::VersionReject { versions: vec![version::V1] }.encode();
    let mut paths: Vec<Box<dyn Path>> =
        vec![Box::new(ForgeV2 { forged: forged.clone(), recv: recv.clone(), seen: seen.clone() })];
    let r = sender.send(b"secret", &mut paths);
    assert!(r.is_err(), "send must fail");
    let seen = seen.lock().unwrap();
    assert!(seen.len() >= 2);
    assert_eq!((seen[0][0], seen[0][1], seen[0][2]), (TAG_HELLO, version::V2, version::V2));
    assert_eq!((seen[1][0], seen[1][1], seen[1][2]), (TAG_HELLO, version::V1, version::V2), "retry keeps max_version");
    let v1_hellos = seen.iter().filter(|req| req[1] == version::V1).count() as u64;
    let recv = recv.lock().unwrap();
    assert!(v1_hellos >= 1);
    assert_eq!(recv.stats().rejected_downgrade, v1_hellos, "every downgraded hello was refused");
    assert_eq!(recv.session_count(), 0);
}

#[test]
fn sender_with_default_minimum_ignores_a_reject_offering_only_classical() {
    let recv = Arc::new(Mutex::new(receiver_with_min(version::V1)));
    let recipient = recv.lock().unwrap().public();
    let sender = Sender::new(Identity::generate(), recipient, Policy::baseline());
    let seen = Arc::new(Mutex::new(Vec::new()));
    let forged = Message::VersionReject { versions: vec![version::V1] }.encode();
    let mut paths: Vec<Box<dyn Path>> =
        vec![Box::new(ForgeV2 { forged: forged.clone(), recv: recv.clone(), seen: seen.clone() })];
    assert!(sender.send(b"secret", &mut paths).is_err());
    assert!(seen.lock().unwrap().iter().all(|req| req[1] == version::V2), "no classical hello is ever sent");
}
