//! Measures the receiver's work per hello and the primitives behind it (issue #26 budget check).
//!
//! Run with: `cargo run --release --example handshake_cost`
//! Prints one line per measurement: name, iterations, median microseconds, p90 microseconds.

use pathguard::clock::ManualClock;
use pathguard::crypto::{self, Ephemeral, Identity, KemEphemeral};
use pathguard::handshake::{hello_input, HelloFields};
use pathguard::message::Message;
use pathguard::{version, Receiver, ReceiverConfig};
use std::sync::Arc;
use std::time::Instant;

const NOW: u64 = 1_700_000_000;
const WARM: usize = 20;

fn measure(name: &str, n: usize, mut f: impl FnMut(usize)) {
    for i in 0..WARM {
        f(n + i); // warm-up on its own inputs, so stateful receivers see no replays
    }
    let mut t: Vec<f64> = (0..n)
        .map(|i| {
            let s = Instant::now();
            f(i);
            s.elapsed().as_secs_f64() * 1e6
        })
        .collect();
    t.sort_by(|a, b| a.partial_cmp(b).unwrap());
    println!("{name:<44} n={n:<5} median_us={:>9.1} p90_us={:>9.1}", t[n / 2], t[n * 9 / 10]);
}

fn hello(sender: &Identity, recipient: [u8; 32], sid: [u8; 16], ts: u64) -> Vec<u8> {
    let eph = Ephemeral::generate().public;
    let kem = KemEphemeral::generate().public();
    let pk = sender.public_keys().to_bytes();
    let hi = hello_input(&HelloFields {
        version: version::V2,
        max_version: version::V2,
        session_id: &sid,
        timestamp: ts,
        sender_eph: &eph,
        kem_ek: &kem,
        sender_pk: &pk[..],
        recipient: &recipient,
        extensions: &pathguard::extensions::Extensions::none(),
    });
    Message::Hello {
        version: version::V2,
        max_version: version::V2,
        session_id: sid,
        timestamp: ts,
        sender_eph: eph,
        kem_ek: Box::new(kem),
        sender_pk: pk,
        recipient,
        extensions: pathguard::extensions::Extensions::none(),
        sig: sender.sign(&hi),
    }
    .encode()
}

fn main() {
    let n = 400;
    let id = Identity::generate();
    let keys = id.public_keys();
    let msg = vec![7u8; 6000];
    let sig = id.sign(&msg);

    measure("identity sign (Ed25519 + ML-DSA-65)", n, |_| {
        let _ = id.sign(&msg);
    });
    measure("identity verify, both halves valid", n, |_| assert!(keys.verify(&msg, &sig)));
    let mut bad_ed = sig.clone();
    bad_ed[0] ^= 1;
    measure("identity verify, Ed25519 half invalid", n, |_| assert!(!keys.verify(&msg, &bad_ed)));
    let kp = KemEphemeral::generate();
    let ek = kp.public();
    measure("ML-KEM-768 keygen", n, |_| {
        let _ = KemEphemeral::generate();
    });
    measure("ML-KEM-768 encapsulate (with key check)", n, |_| {
        let _ = crypto::kem_encapsulate(&ek).unwrap();
    });

    // Receiver, cheap rejections and the full accepted path.
    let cfg = ReceiverConfig { max_handshakes_per_window: u32::MAX, max_sessions: 65_536, ..ReceiverConfig::default() };
    let sender = Identity::generate();
    let mut recv =
        Receiver::new(Identity::generate()).with_clock(Arc::new(ManualClock::new(NOW))).with_config(cfg).unwrap();
    recv.allow_any_authenticated_sender();
    let rid = recv.public().0;

    let forged: Vec<Vec<u8>> = (0..n + WARM)
        .map(|i| {
            let mut b = hello(&sender, rid, [i as u8, (i >> 8) as u8, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], NOW);
            let last = b.len() - 1;
            b[last] ^= 1; // ML-DSA half broken, Ed25519 half valid
            b
        })
        .collect();
    measure("receiver: hello, Ed25519 ok, ML-DSA invalid", n, |i| {
        let _ = recv.handle(&forged[i]);
    });
    let random_sig: Vec<Vec<u8>> = (0..n + WARM)
        .map(|i| {
            let mut b = hello(&sender, rid, [i as u8, (i >> 8) as u8, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], NOW);
            let s = b.len() - crypto::HYBRID_SIG_LEN;
            b[s] ^= 1; // Ed25519 half broken (an attacker without any key)
            b
        })
        .collect();
    measure("receiver: hello, unauthenticated (bad Ed25519)", n, |i| {
        let _ = recv.handle(&random_sig[i]);
    });
    let good: Vec<Vec<u8>> = (0..n + WARM)
        .map(|i| hello(&sender, rid, [i as u8, (i >> 8) as u8, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], NOW))
        .collect();
    let cfg2 = ReceiverConfig {
        max_handshakes_per_window: u32::MAX,
        max_sessions: 65_536,
        max_sessions_per_sender: 65_536,
        ..ReceiverConfig::default()
    };
    let mut recv2 =
        Receiver::new(Identity::generate()).with_clock(Arc::new(ManualClock::new(NOW))).with_config(cfg2).unwrap();
    recv2.allow_any_authenticated_sender();
    let rid2 = recv2.public().0;
    let good2: Vec<Vec<u8>> = good
        .iter()
        .enumerate()
        .map(|(i, _)| hello(&sender, rid2, [i as u8, (i >> 8) as u8, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], NOW))
        .collect();
    measure("receiver: hello accepted (verify, KEM, X25519, sign)", n, |i| {
        let r = recv2.handle(&good2[i]);
        assert!(
            matches!(Message::decode(&r), Ok(Message::HelloAck { .. })),
            "{:?}",
            Message::decode(&r).map(|m| format!("{m:?}").chars().take(60).collect::<String>())
        );
    });
    println!("hello_bytes={} ack_bytes={}", good2[0].len(), {
        let mut r3 = Receiver::new(Identity::generate()).with_clock(Arc::new(ManualClock::new(NOW)));
        r3.allow_any_authenticated_sender();
        r3.handle(&hello(&sender, r3.public().0, [9; 16], NOW)).len()
    });
}
