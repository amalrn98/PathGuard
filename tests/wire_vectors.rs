//! Wire-format freeze: byte-exact golden vectors for protocol version 2 (`tests/vectors/wire_v2.txt`).
//!
//! Every message type, both signed inputs, the transcript hash, the key schedule, every MAC, the payload AAD and
//! ciphertext (with the padding frame), the decoy ciphertext and a canary token, all from fixed inputs. A change to
//! any of them fails this test: after the freeze, such a change needs a new protocol version.
//!
//! `signed_hello` is a hello with a real hybrid signature (ML-DSA signing is hedged, so it cannot be recomputed);
//! it was generated once, and every later build must accept it: a compatibility test across builds.
//!
//! To regenerate after an intended change (only before the freeze, or for a new version's file):
//! `PATHGUARD_WRITE_VECTORS=1 cargo test --release --test wire_vectors`.

use pathguard::canary::CanaryIssuer;
use pathguard::clock::ManualClock;
use pathguard::crypto::{self, Identity, KemEphemeral, HYBRID_SIG_LEN, KEM_CT_LEN, KEM_EK_LEN, PUBLIC_KEYS_LEN};
use pathguard::extensions::Extensions;
use pathguard::handshake::{ack_input, hello_input, transcript, HelloFields};
use pathguard::message::{Message, ProbeKind, RejectCode};
use pathguard::padding;
use pathguard::receiver::{ack_mac, close_mac, decoy_nonce, payload_aad, reply_mac};
use pathguard::util::hex;
use pathguard::{version, Receiver};
use std::collections::BTreeMap;
use std::sync::Arc;

const FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/vectors/wire_v2.txt");
const TS: u64 = 1_800_000_000;
const SID: [u8; 16] = [0x11; 16];

fn seed(b: u8) -> [u8; 64] {
    let mut s = [0u8; 64];
    for (i, x) in s.iter_mut().enumerate() {
        *x = b.wrapping_add(i as u8);
    }
    s
}

fn sender() -> Identity {
    Identity::from_seed(seed(0x20))
}
fn receiver() -> Identity {
    Identity::from_seed(seed(0x40))
}

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}

/// Every deterministic vector, by name.
fn computed() -> BTreeMap<&'static str, Vec<u8>> {
    let mut v = BTreeMap::new();
    let (s, r) = (sender(), receiver());
    let spk = s.public_keys().to_bytes();
    let rpk = r.public_keys().to_bytes();
    let kem = KemEphemeral::from_seed([0x33; 64]);
    let ek = kem.public();
    let (ct, kem_ss) = crypto::kem_encapsulate_with(&ek, [0x44; 32]).unwrap();
    let eph_s = [0x55; 32];
    let eph_r = [0x66; 32];
    let none = Extensions::none();
    let ext = Extensions::new(vec![(0x0001, vec![0xaa, 0xbb]), (0x8002, vec![])]).unwrap();

    v.insert("sender_public_keys", spk.to_vec());
    v.insert("sender_id", s.public().0.to_vec());
    v.insert("receiver_public_keys", rpk.to_vec());
    v.insert("receiver_id", r.public().0.to_vec());
    v.insert("kem_ek", ek.to_vec());
    v.insert("kem_ct", ct.to_vec());
    v.insert("kem_ss", kem_ss.to_vec());

    let hi = hello_input(&HelloFields {
        version: version::V2,
        max_version: version::V2,
        session_id: &SID,
        timestamp: TS,
        sender_eph: &eph_s,
        kem_ek: &ek,
        sender_pk: &spk[..],
        recipient: &r.public().0,
        extensions: &none,
    });
    let ai = ack_input(version::V2, &crypto::sha256(&[&hi]), &SID, &eph_r, &ct, &rpk[..], &none);
    let th = transcript(&hi, &ai);
    v.insert("hello_input", hi.clone());
    v.insert("ack_input", ai.clone());
    v.insert("transcript", th.to_vec());
    let mut shared = [0x77u8; 32].to_vec();
    shared.extend_from_slice(&kem_ss);
    let k = crypto::derive_session_keys(&shared, &th);
    v.insert("key_payload", k.payload.to_vec());
    v.insert("key_probe", k.probe.to_vec());
    v.insert("key_decoy", k.decoy.to_vec());
    v.insert("key_canary", k.canary.to_vec());

    let pid = [0x88; 16];
    let body = b"pgprobe:0123456789abcdef".to_vec();
    let probe_mac = crypto::mac(&k.probe, &[b"probe", &SID, &pid, &[0u8], &7u64.to_be_bytes(), &body]);
    v.insert("probe_mac", probe_mac.to_vec());
    let rmac = reply_mac(&k.probe, &SID, &pid, 7, &body);
    v.insert("reply_mac", rmac.to_vec());
    let aad = payload_aad(&SID, &r.public().0, 1);
    v.insert("payload_aad", aad.clone());
    let pct_plain = crypto::seal(&k.payload, &crypto::seq_nonce(1), &aad, &padding::frame(b"hello", 0)).unwrap();
    v.insert("payload_ct_unpadded", pct_plain.clone());
    let pct_pad = crypto::seal(&k.payload, &crypto::seq_nonce(1), &aad, &padding::frame(b"hello", 256)).unwrap();
    v.insert("payload_ct_padded_256", pct_pad);
    let amac = ack_mac(&k.probe, &SID, 1, &pct_plain);
    v.insert("payload_ack_mac", amac.to_vec());
    let cmac = close_mac(&k.probe, &SID);
    v.insert("close_mac", cmac.to_vec());
    let decoy = crypto::seal(&k.decoy, &decoy_nonce(&pid), &SID, &[0x99; 32]).unwrap();
    v.insert("decoy_ct", decoy.clone());
    v.insert("canary_token", CanaryIssuer::new(k.canary).issue("probe").into_bytes());

    let sig = Box::new([0xee; HYBRID_SIG_LEN]);
    let hello = |extensions: Extensions| Message::Hello {
        version: version::V2,
        max_version: version::V2,
        session_id: SID,
        timestamp: TS,
        sender_eph: eph_s,
        kem_ek: Box::new(ek),
        sender_pk: spk.clone(),
        recipient: r.public().0,
        extensions,
        sig: sig.clone(),
    };
    v.insert("msg_hello", hello(none.clone()).encode());
    v.insert("msg_hello_with_extensions", hello(ext.clone()).encode());
    let ack = |extensions: Extensions| Message::HelloAck {
        version: version::V2,
        session_id: SID,
        recv_eph: eph_r,
        kem_ct: Box::new(ct),
        recv_pk: rpk.clone(),
        extensions,
        sig: sig.clone(),
    };
    v.insert("msg_hello_ack", ack(none.clone()).encode());
    v.insert("msg_hello_ack_with_extensions", ack(ext).encode());
    for (name, kind, b) in [
        ("msg_probe_interception", ProbeKind::Interception, body.clone()),
        ("msg_probe_bait", ProbeKind::Bait, b"svc-backup credentials: user=backup".to_vec()),
        ("msg_probe_payload_like", ProbeKind::PayloadLike, decoy.clone()),
    ] {
        v.insert(
            name,
            Message::Probe { session_id: SID, probe_id: pid, kind, seq: 7, body: b, mac: probe_mac }.encode(),
        );
    }
    v.insert("msg_probe_reply", Message::ProbeReply { session_id: SID, probe_id: pid, seq: 7, mac: rmac }.encode());
    v.insert("msg_payload", Message::Payload { session_id: SID, seq: 1, ciphertext: pct_plain }.encode());
    v.insert("msg_payload_ack", Message::PayloadAck { session_id: SID, seq: 1, mac: amac }.encode());
    v.insert("msg_close", Message::Close { session_id: SID, mac: cmac }.encode());
    for (i, code) in [
        RejectCode::BadRequest,
        RejectCode::UnknownSession,
        RejectCode::AuthFailed,
        RejectCode::Replay,
        RejectCode::Busy,
        RejectCode::Stale,
        RejectCode::TooLarge,
        RejectCode::Downgrade,
        RejectCode::UnsupportedExtension,
    ]
    .into_iter()
    .enumerate()
    {
        let name: &'static str = Box::leak(format!("msg_reject_{}", i + 1).into_boxed_str());
        v.insert(name, Message::Reject { code }.encode());
    }
    v.insert("msg_version_reject", Message::VersionReject { versions: vec![2] }.encode());
    assert_eq!(KEM_EK_LEN + KEM_CT_LEN + PUBLIC_KEYS_LEN, ek.len() + ct.len() + spk.len());
    v
}

/// A hello from `sender()` to `receiver()` at `TS` with a real (hedged, so non-reproducible) signature.
fn fresh_signed_hello() -> Vec<u8> {
    let (s, r) = (sender(), receiver());
    let spk = s.public_keys().to_bytes();
    let ek = KemEphemeral::from_seed([0x34; 64]).public();
    let none = Extensions::none();
    let f = HelloFields {
        version: version::V2,
        max_version: version::V2,
        session_id: &[0x12; 16],
        timestamp: TS,
        sender_eph: &crypto::Ephemeral::generate().public,
        kem_ek: &ek,
        sender_pk: &spk[..],
        recipient: &r.public().0,
        extensions: &none,
    };
    let sig = s.sign(&hello_input(&f));
    Message::Hello {
        version: f.version,
        max_version: f.max_version,
        session_id: *f.session_id,
        timestamp: TS,
        sender_eph: *f.sender_eph,
        kem_ek: Box::new(ek),
        sender_pk: spk,
        recipient: r.public().0,
        extensions: none,
        sig,
    }
    .encode()
}

fn read_file() -> BTreeMap<String, Vec<u8>> {
    std::fs::read_to_string(FILE)
        .unwrap()
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| {
            let (n, h) = l.split_once(' ').unwrap();
            (n.to_string(), unhex(h.trim()))
        })
        .collect()
}

#[test]
fn golden_vectors_match_byte_for_byte() {
    let c = computed();
    if std::env::var_os("PATHGUARD_WRITE_VECTORS").is_some() {
        let mut out = String::from(
            "# PathGuard protocol version 2 golden vectors (wire-format freeze). Generated by tests/wire_vectors.rs.\n\
             # Format: name hex. Do not edit by hand; a change here is a protocol change.\n",
        );
        for (n, b) in &c {
            out.push_str(&format!("{n} {}\n", hex(b)));
        }
        out.push_str(&format!("signed_hello {}\n", hex(&fresh_signed_hello())));
        std::fs::write(FILE, out).unwrap();
    }
    let f = read_file();
    for (n, b) in &c {
        let want = f.get(*n).unwrap_or_else(|| panic!("vector {n} missing from {FILE}"));
        assert_eq!(hex(b), hex(want), "vector {n} changed");
    }
    assert_eq!(f.len(), c.len() + 1, "the vector file has entries this test does not compute");
}

#[test]
fn every_message_vector_decodes_and_re_encodes_identically() {
    for (n, b) in read_file() {
        if n.starts_with("msg_") || n == "signed_hello" {
            let m = Message::decode(&b).unwrap_or_else(|e| panic!("{n}: {e}"));
            assert_eq!(m.encode(), b, "{n}");
        }
    }
}

#[test]
fn recorded_signed_hello_is_accepted_by_this_build() {
    let hello = read_file().remove("signed_hello").unwrap();
    let mut recv = Receiver::new(receiver()).with_clock(Arc::new(ManualClock::new(TS)));
    recv.allow_sender(sender().public());
    let reply = recv.handle(&hello);
    assert!(matches!(Message::decode(&reply), Ok(Message::HelloAck { .. })), "{:?}", Message::decode(&reply));
}
