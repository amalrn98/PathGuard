//! Payload length padding (issue #23): what goes on the wire, what is delivered, what is refused.

mod common;

use common::{handshake, new_receiver, reject};
use pathguard::crypto::{self, Identity};
use pathguard::limits::{AEAD_TAG_LEN, MAX_PAYLOAD_BYTES};
use pathguard::message::{Message, RejectCode};
use pathguard::padding::{self, DEFAULT_BUCKETS};
use pathguard::path::{Path, PathError, PathResponse};
use pathguard::policy::Padding;
use pathguard::receiver::payload_aad;
use pathguard::sim::World;
use pathguard::Policy;
use std::sync::{Arc, Mutex};

/// Passes every request through and records the ciphertext length of each payload message.
struct Recording {
    inner: Box<dyn Path>,
    seen: Arc<Mutex<Vec<usize>>>,
}

impl Path for Recording {
    fn id(&self) -> &str {
        self.inner.id()
    }
    fn hops(&self) -> &[String] {
        self.inner.hops()
    }
    fn exchange(&mut self, request: &[u8]) -> Result<PathResponse, PathError> {
        if let Ok(Message::Payload { ciphertext, .. }) = Message::decode(request) {
            self.seen.lock().unwrap().push(ciphertext.len());
        }
        self.inner.exchange(request)
    }
}

fn send_and_measure(policy: Policy, data: &[u8]) -> (usize, Vec<Vec<u8>>) {
    let w = World::new();
    let s = w.sender(policy);
    let seen = Arc::new(Mutex::new(Vec::new()));
    let mut paths: Vec<Box<dyn Path>> =
        vec![Box::new(Recording { inner: w.honest_path("a", &["x"], 1), seen: seen.clone() })];
    let rep = s.send(data, &mut paths).unwrap();
    assert!(rep.delivered, "{:?}", rep.reasons);
    let seen = seen.lock().unwrap();
    assert_eq!(seen.len(), 1);
    (seen[0], w.take_delivered())
}

fn padded(enabled: bool) -> Policy {
    Policy { padding: Padding { enabled, ..Padding::default() }, ..Policy::baseline() }
}

const SIZES: [usize; 12] = [0, 1, 100, 255, 256, 257, 1000, 1024, 5000, 20_000, 65_537, MAX_PAYLOAD_BYTES];

#[test]
fn padded_ciphertext_length_is_the_bucket_and_data_is_exact() {
    for len in SIZES {
        let data: Vec<u8> = (0..len).map(|i| (i % 251) as u8).collect();
        let (ct_len, delivered) = send_and_measure(padded(true), &data);
        let bucket = padding::target_len(len, &DEFAULT_BUCKETS);
        assert_eq!(ct_len, bucket + 1 + AEAD_TAG_LEN, "len {len}");
        assert_eq!(delivered, vec![data], "len {len}");
    }
}

#[test]
fn unpadded_ciphertext_reveals_length_plus_marker_and_tag() {
    for len in SIZES {
        let data = vec![0u8; len]; // zero data must survive the zero padding too
        let (ct_len, delivered) = send_and_measure(padded(false), &data);
        assert_eq!(ct_len, len + 1 + AEAD_TAG_LEN);
        assert_eq!(delivered, vec![data]);
    }
}

#[test]
fn every_length_in_a_bucket_looks_the_same() {
    let sizes: Vec<usize> =
        [257, 600, 1023, 1024].iter().map(|&l| send_and_measure(padded(true), &vec![7; l]).0).collect();
    assert!(sizes.windows(2).all(|w| w[0] == w[1]), "{sizes:?}");
}

#[test]
fn custom_buckets_are_used() {
    let p = Policy { padding: Padding { enabled: true, buckets: vec![64, 128] }, ..Policy::baseline() };
    assert_eq!(send_and_measure(p.clone(), &[1; 10]).0, 64 + 17);
    assert_eq!(send_and_measure(p.clone(), &[1; 100]).0, 128 + 17);
    assert_eq!(send_and_measure(p, &[1; 129]).0, MAX_PAYLOAD_BYTES + 17);
}

#[test]
fn paranoid_pads_and_the_other_presets_do_not() {
    assert!(Policy::paranoid().padding.enabled);
    assert!(!Policy::balanced().padding.enabled);
    assert!(!Policy::baseline().padding.enabled);
}

#[test]
fn padding_policy_parses_from_toml_and_is_validated() {
    let p = Policy::from_toml_str("[padding]\nenabled = true\nbuckets = [512, 8192]\n").unwrap();
    assert!(p.padding.enabled);
    assert_eq!(p.padding.buckets, vec![512, 8192]);
    // A policy file without a padding section keeps padding off.
    assert!(!Policy::from_toml_str("name = \"x\"\n").unwrap().padding.enabled);
    for bad in [
        "[padding]\nbuckets = []\n",
        "[padding]\nbuckets = [8]\n",
        "[padding]\nbuckets = [1024, 512]\n",
        "[padding]\nbuckets = [300000]\n",
        "[padding]\nsize = 4\n",
    ] {
        assert!(Policy::from_toml_str(bad).is_err(), "{bad}");
    }
}

#[test]
fn authentic_plaintext_without_marker_is_refused_and_keeps_the_sequence_number() {
    let (mut recv, _) = new_receiver();
    let alice = Identity::generate();
    recv.allow_sender(alice.public());
    let (sid, keys) = handshake(&mut recv, &alice).unwrap();
    let aad = payload_aad(&sid, &recv.public().0, 1);
    for inner in [vec![0u8; 32], b"no marker".to_vec(), vec![2, 0, 0]] {
        let ct = crypto::seal(&keys.payload, &crypto::seq_nonce(1), &aad, &inner).unwrap();
        let r = recv.handle(&Message::Payload { session_id: sid, seq: 1, ciphertext: ct }.encode());
        assert_eq!(reject(&r), Some(RejectCode::BadRequest));
    }
    assert!(recv.take_delivered().is_empty());
    let ct = crypto::seal(&keys.payload, &crypto::seq_nonce(1), &aad, &padding::frame(b"ok", 256)).unwrap();
    let r = recv.handle(&Message::Payload { session_id: sid, seq: 1, ciphertext: ct }.encode());
    assert!(matches!(Message::decode(&r), Ok(Message::PayloadAck { seq: 1, .. })));
    assert_eq!(recv.take_delivered(), vec![b"ok".to_vec()]);
}

#[test]
fn preset_files_match_the_built_in_presets() {
    for name in ["baseline", "balanced", "paranoid"] {
        let path = format!("{}/policies/{name}.toml", env!("CARGO_MANIFEST_DIR"));
        let file = Policy::from_toml_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(file, Policy::preset(name).unwrap(), "{path}");
    }
}
