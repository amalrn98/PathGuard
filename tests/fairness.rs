//! Handshake fairness under floods (issue #26): authorization before signature work, budgets per
//! (identity, source group), IPv6 /56 grouping, and known-good pairs that a flood cannot lock out.

mod common;

use common::{make_hello, make_hello_at, new_receiver, reject, NOW};
use pathguard::crypto::{Identity, HYBRID_SIG_LEN};
use pathguard::message::{Message, RejectCode};
use pathguard::{Receiver, ReceiverConfig};
use std::net::{IpAddr, Ipv4Addr};

fn v4(i: u32) -> IpAddr {
    IpAddr::V4(Ipv4Addr::from(0x0a00_0000 + i))
}

/// Full handshake from `ip`; true if the receiver answered with a valid ack.
fn handshake_from(recv: &mut Receiver, who: &Identity, ip: IpAddr) -> bool {
    let h = make_hello(who, &recv.public());
    let ack = recv.handle_from(&h.bytes, Some(ip));
    h.finish(&ack).is_some()
}

/// A hello that claims `who`'s identity (its real public keys) but carries a broken signature,
/// as an attacker who copied the public keys would send. Never accepted, so one copy can be resent.
fn forged_hello(recv: &Receiver, who: &Identity) -> Vec<u8> {
    forged_hello_at(recv, who, NOW)
}

fn forged_hello_at(recv: &Receiver, who: &Identity, ts: u64) -> Vec<u8> {
    let mut b = make_hello_at(who, &recv.public(), ts).bytes;
    let s = b.len() - HYBRID_SIG_LEN;
    b[s + 10] ^= 1; // Ed25519 half
    b
}

fn alice_receiver() -> (Receiver, Identity) {
    let (mut recv, _clock) = new_receiver();
    let alice = Identity::generate();
    recv.allow_sender(alice.public());
    (recv, alice)
}

#[test]
fn unauthorized_flood_costs_no_budget_and_no_signature_checks() {
    let (mut recv, alice) = alice_receiver();
    let strangers: Vec<Identity> = (0..4).map(|_| Identity::generate()).collect();
    for i in 0..5000u32 {
        let h = make_hello(&strangers[(i % 4) as usize], &recv.public());
        assert_eq!(reject(&recv.handle_from(&h.bytes, Some(v4(i)))), Some(RejectCode::AuthFailed));
    }
    let st = recv.stats();
    assert_eq!(st.rejected_unauthorized, 5000);
    assert_eq!(st.rejected_bad_signature, 0, "no signature was checked for a stranger");
    assert_eq!(st.rejected_rate_limited, 0, "strangers used no budget");
    assert!(handshake_from(&mut recv, &alice, v4(99_999)), "a first-contact allowed sender still gets in");
}

#[test]
fn distributed_flood_with_copied_keys_cannot_lock_out_a_returning_sender() {
    let (mut recv, alice) = alice_receiver();
    let home = v4(1);
    assert!(handshake_from(&mut recv, &alice, home), "alice succeeds once: (alice, home) is known-good");
    // 2000 attacker addresses, each sending 16 forged hellos that copy alice's public keys:
    // 32 000 hellos, far above the global cap of 2048.
    let fh = forged_hello(&recv, &alice);
    let mut busy = 0;
    for src in 0..2000u32 {
        for _ in 0..16 {
            if reject(&recv.handle_from(&fh, Some(v4(10_000 + src)))) == Some(RejectCode::Busy) {
                busy += 1;
            }
        }
    }
    let st = recv.stats().clone();
    assert!(busy > 0, "the global cap was reached");
    assert_eq!(st.rejected_bad_signature, 2048 - 1, "signature checks are bounded by the global cap");
    // Alice from her usual address is not locked out.
    assert!(handshake_from(&mut recv, &alice, home));
    assert!(recv.stats().admitted_known_good >= 1);
}

#[test]
fn first_contact_during_a_distributed_flood_is_the_documented_residual() {
    let (mut recv, alice) = alice_receiver();
    let bob = Identity::generate();
    recv.allow_sender(bob.public());
    let fh = forged_hello(&recv, &alice);
    for src in 0..200u32 {
        for _ in 0..16 {
            recv.handle_from(&fh, Some(v4(10_000 + src)));
        }
    }
    // Bob never connected before, so his pair is not known-good and the exhausted global cap applies.
    let h = make_hello(&bob, &recv.public());
    assert_eq!(reject(&recv.handle_from(&h.bytes, Some(v4(5)))), Some(RejectCode::Busy));
}

#[test]
fn per_pair_budget_and_window() {
    let (mut recv, clock) = new_receiver();
    let alice = Identity::generate();
    recv.allow_sender(alice.public());
    let attacker = v4(7);
    let fh = forged_hello(&recv, &alice);
    for _ in 0..16 {
        assert_ne!(reject(&recv.handle_from(&fh, Some(attacker))), Some(RejectCode::Busy));
    }
    assert_eq!(reject(&recv.handle_from(&fh, Some(attacker))), Some(RejectCode::Busy));
    // The same identity from another address has its own budget.
    assert!(handshake_from(&mut recv, &alice, v4(8)));
    // After the window rolls the attacker's pair budget is back.
    clock.advance(ReceiverConfig::default().handshake_window_secs);
    assert_ne!(reject(&recv.handle_from(&fh, Some(attacker))), Some(RejectCode::Busy));
}

#[test]
fn ipv6_rotation_inside_one_56_shares_one_budget() {
    let (mut recv, alice) = alice_receiver();
    let fh = forged_hello(&recv, &alice);
    let mut busy = 0;
    for i in 0..64u16 {
        // Same /56 (2001:db8:1:2a00::/56), different addresses and /64s.
        let ip: IpAddr = format!("2001:db8:1:2a{:02x}::{:x}", i, i + 1).parse().unwrap();
        if reject(&recv.handle_from(&fh, Some(ip))) == Some(RejectCode::Busy) {
            busy += 1;
        }
    }
    assert_eq!(busy, 64 - 16, "one /56 gets one pair budget");
    // A different /56 is unaffected.
    assert!(handshake_from(&mut recv, &alice, "2001:db8:1:2b00::1".parse().unwrap()));
}

#[test]
fn known_good_expires() {
    let (mut recv, clock) = new_receiver();
    let alice = Identity::generate();
    recv.allow_sender(alice.public());
    let cfg = recv.config().clone();
    let home = v4(1);
    assert!(handshake_from(&mut recv, &alice, home));
    clock.advance(cfg.known_good_ttl_secs + 1);
    let later = NOW + cfg.known_good_ttl_secs + 1;
    // Exhaust the global cap from other addresses.
    let fh = forged_hello_at(&recv, &alice, later);
    for src in 0..(cfg.max_handshakes_per_window / 16 + 1) {
        for _ in 0..16 {
            recv.handle_from(&fh, Some(v4(10_000 + src)));
        }
    }
    let h = make_hello_at(&alice, &recv.public(), later);
    assert_eq!(
        reject(&recv.handle_from(&h.bytes, Some(home))),
        Some(RejectCode::Busy),
        "expired pairs are not trusted"
    );
}

#[test]
fn config_validation_for_the_fairness_limits() {
    let d = ReceiverConfig::default;
    assert!(d().validate().is_ok());
    for bad in [
        ReceiverConfig { max_handshakes_per_pair: 0, ..d() },
        ReceiverConfig { known_good_ttl_secs: 86_401, ..d() },
        ReceiverConfig { known_good_capacity: 65_537, ..d() },
    ] {
        assert!(bad.validate().is_err());
    }
    // Zero TTL disables the bypass and is valid.
    assert!(ReceiverConfig { known_good_ttl_secs: 0, ..d() }.validate().is_ok());
}

#[test]
fn messages_other_than_hello_are_unaffected() {
    let (mut recv, alice) = alice_receiver();
    let fh = forged_hello(&recv, &alice);
    let mut decoded = 0;
    for src in 0..300u32 {
        for _ in 0..16 {
            let r = recv.handle_from(&fh, Some(v4(10_000 + src)));
            decoded += usize::from(Message::decode(&r).is_ok());
        }
    }
    assert_eq!(decoded, 300 * 16, "every flood hello gets a well-formed answer");
}

#[test]
fn a_returning_sender_is_not_throttled_by_the_pair_budget() {
    // Regression found by bench run 47286893390: with a per-pair cap that also applied to
    // known-good pairs, a sender making more than 16 handshakes per window got Busy from send 17 on.
    let (mut recv, alice) = alice_receiver();
    let home = v4(1);
    for i in 0..40 {
        // A full send closes its session, so the per-sender session cap is not what is tested here.
        let h = make_hello(&alice, &recv.public());
        let (sid, bytes) = (h.session_id, h.bytes.clone());
        let keys = h.finish(&recv.handle_from(&bytes, Some(home))).unwrap_or_else(|| panic!("handshake {i} refused"));
        let close = Message::Close { session_id: sid, mac: pathguard::receiver::close_mac(&keys.probe, &sid) };
        recv.handle_from(&close.encode(), Some(home));
    }
    assert_eq!(recv.stats().rejected_rate_limited, 0);
    assert_eq!(recv.stats().admitted_known_good, 39);
}
