//! Hybrid identities Ed25519 + ML-DSA-65, protocol version 2 (issue #24, step 3).

use pathguard::crypto::{self, Identity, PublicKeys, ED_SIG_LEN, HYBRID_SIG_LEN, PUBLIC_KEYS_LEN};
use pathguard::handshake::{hello_input, HelloFields};
use pathguard::message::{Message, RejectCode};
use pathguard::{version, PublicIdentity};
use std::collections::HashMap;

mod common;
use common::{make_hello, new_receiver, reject, NOW};

// ---------------------------------------------------------------- known-answer tests

fn hex(v: &str) -> Vec<u8> {
    (0..v.len()).step_by(2).map(|i| u8::from_str_radix(&v[i..i + 2], 16).unwrap()).collect()
}

/// Blocks of `tests/vectors/mldsa65.txt`: (kind, fields).
fn blocks() -> Vec<(String, HashMap<String, String>)> {
    let text = include_str!("vectors/mldsa65.txt");
    text.split("\n\n")
        .filter_map(|b| {
            let mut lines = b.lines().filter(|l| !l.starts_with('#') && !l.is_empty());
            let kind = lines.next()?.split(' ').next()?.to_string();
            let f = lines
                .map(|l| {
                    let (k, v) = l.split_once(' ').unwrap_or((l, ""));
                    (k.to_string(), v.to_string())
                })
                .collect();
            Some((kind, f))
        })
        .collect()
}

#[test]
fn mldsa65_known_answers() {
    let (mut keygen, mut sigver, mut wy, mut wy_valid) = (0, 0, 0, 0);
    let mut group_pk = Vec::new();
    for (kind, f) in blocks() {
        match kind.as_str() {
            "keygen" => {
                let seed: [u8; 32] = hex(&f["seed"]).try_into().unwrap();
                assert_eq!(crypto::dsa_public_from_seed(seed), hex(&f["pk"]), "ACVP keyGen");
                keygen += 1;
            }
            "sigver" => {
                let ok = crypto::dsa_verify(&hex(&f["pk"]), &hex(&f["msg"]), &hex(&f["ctx"]), &hex(&f["sig"]));
                assert_eq!(ok, f["passed"] == "1", "ACVP sigVer");
                sigver += 1;
            }
            "wgroup" => group_pk = hex(&f["pk"]),
            "wtest" => {
                // Wrong key or signature lengths are invalid by construction (dsa_verify rejects them).
                let ok = crypto::dsa_verify(&group_pk, &hex(&f["msg"]), &hex(&f["ctx"]), &hex(&f["sig"]));
                assert_eq!(ok, f["passed"] == "1", "Wycheproof case");
                wy += 1;
                wy_valid += usize::from(ok);
            }
            other => panic!("unknown vector kind {other}"),
        }
    }
    assert_eq!((keygen, sigver, wy), (25, 15, 210));
    assert_eq!(wy_valid, 79);
}

// ---------------------------------------------------------------- handshake

/// A hello whose Ed25519 half is valid and whose ML-DSA half is replaced by `dsa_half`.
fn hello_with_dsa_half(sender: &Identity, recipient: &PublicIdentity, dsa_half: &[u8]) -> Vec<u8> {
    let (sid, eph, kem) = ([9u8; 16], crypto::Ephemeral::generate().public, crypto::KemEphemeral::generate().public());
    let pk = sender.public_keys().to_bytes();
    let hi = hello_input(&HelloFields {
        version: version::V2,
        max_version: version::V2,
        session_id: &sid,
        timestamp: NOW,
        sender_eph: &eph,
        kem_ek: &kem,
        sender_pk: &pk[..],
        recipient: &recipient.0,
        extensions: &pathguard::extensions::Extensions::none(),
    });
    let mut sig = sender.sign(&hi);
    sig[ED_SIG_LEN..].copy_from_slice(dsa_half);
    Message::Hello {
        version: version::V2,
        max_version: version::V2,
        session_id: sid,
        timestamp: NOW,
        sender_eph: eph,
        kem_ek: Box::new(kem),
        sender_pk: pk,
        recipient: recipient.0,
        extensions: pathguard::extensions::Extensions::none(),
        sig,
    }
    .encode()
}

#[test]
fn hello_needs_both_signature_halves() {
    let (mut recv, _) = new_receiver();
    recv.allow_any_authenticated_sender();
    let sender = Identity::generate();
    // Someone holding only the Ed25519 key (for example after a quantum attack on it) cannot
    // produce the ML-DSA half.
    let forged = hello_with_dsa_half(&sender, &recv.public(), &[0x11; HYBRID_SIG_LEN - ED_SIG_LEN]);
    assert_eq!(reject(&recv.handle(&forged)), Some(RejectCode::AuthFailed));
    // A valid ML-DSA signature over a different message does not help either.
    let other = Identity::generate().sign(b"other");
    let forged = hello_with_dsa_half(&sender, &recv.public(), &other[ED_SIG_LEN..]);
    assert_eq!(reject(&recv.handle(&forged)), Some(RejectCode::AuthFailed));
    assert_eq!(recv.session_count(), 0);
}

#[test]
fn allow_list_is_by_hybrid_id() {
    let (mut recv, _) = new_receiver();
    let sender = Identity::generate();
    recv.allow_sender(sender.public());
    let h = make_hello(&sender, &recv.public());
    let ack = recv.handle(&h.bytes);
    assert!(h.finish(&ack).is_some(), "allowed id gets a session");
    // Same Ed25519 key, different ML-DSA key: a different identity, not on the list.
    let mut seed = sender.seed_bytes();
    seed[40] ^= 1;
    let twin = Identity::from_seed(seed);
    assert_eq!(twin.public_keys().ed, sender.public_keys().ed);
    assert_ne!(twin.public(), sender.public());
    let h = make_hello(&twin, &recv.public());
    assert_eq!(reject(&recv.handle(&h.bytes)), Some(RejectCode::AuthFailed));
}

#[test]
fn ack_with_a_substituted_mldsa_key_fails_the_pin() {
    let (mut recv, _) = new_receiver();
    recv.allow_any_authenticated_sender();
    let h = make_hello(&Identity::generate(), &recv.public());
    let mut ack = recv.handle(&h.bytes);
    let pk_start = 1 + 1 + 16 + 32 + crypto::KEM_CT_LEN;
    ack[pk_start + 32 + 5] ^= 1; // inside the ML-DSA public key
    assert!(h.finish(&ack).is_none());
}

#[test]
fn ack_needs_both_signature_halves() {
    let (mut recv, _) = new_receiver();
    recv.allow_any_authenticated_sender();
    let h = make_hello(&Identity::generate(), &recv.public());
    let mut ack = recv.handle(&h.bytes);
    let sig_start = ack.len() - HYBRID_SIG_LEN;
    ack[sig_start + ED_SIG_LEN + 7] ^= 1; // inside the ML-DSA signature
    assert!(h.finish(&ack).is_none());
}

#[test]
fn identity_seed_and_id() {
    let id = Identity::generate();
    assert_eq!(Identity::from_seed(id.seed_bytes()).public(), id.public());
    let keys = id.public_keys();
    assert_eq!(keys.to_bytes().len(), PUBLIC_KEYS_LEN);
    assert_eq!(PublicKeys::from_bytes(&keys.to_bytes()).id(), id.public());
    // Signatures are hedged: two signatures of one message differ, both verify.
    let (a, b) = (id.sign(b"m"), id.sign(b"m"));
    assert_ne!(a[ED_SIG_LEN..], b[ED_SIG_LEN..]);
    assert!(keys.verify(b"m", &a) && keys.verify(b"m", &b));
}
