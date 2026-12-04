//! Issue #54, option 2 (owner decision 2026-12-04): a canary alert taints every path that carried the touched token;
//! later attempts of the same send leave tainted paths out of the handshake, probing and release; the send is withheld
//! when fewer clean paths remain than the policy needs.
//!
//! The regression case is the one the WAN runs found: the snooper's touch of attempt 1's bait is seen, attempt 1 is
//! withheld, and the snooper's touch of attempt 2's fresh bait arrives only after attempt 2's canary poll. Before the
//! fix, attempt 2 released the payload over the snooping path. The `LateSnoop` wrapper reproduces that timing
//! deterministically: it touches the tokens of the first session at once, and the tokens of later sessions never
//! (as if every later touch landed after the poll).

use pathguard::canary::{self, Honeypot};
use pathguard::detect::FindingKind;
use pathguard::message::TAG_HELLO;
use pathguard::sender::SendError;
use pathguard::sim::{Behavior, World};
use pathguard::{Path, PathError, PathResponse, Policy, SendReport};
use std::sync::{Arc, Mutex};

/// When a wrapped path touches the canary tokens it reads.
#[derive(Clone, Copy, PartialEq)]
enum Touch {
    /// During the first session it sees only; tokens of later sessions are never touched before the poll.
    FirstSessionOnly,
    /// Never on its own; tokens are kept in `seen` for another path to touch later.
    Record,
    /// At every hello on this path, touch whatever `seen` holds (tokens another path recorded).
    RecordedOnHello,
}

struct LateSnoop {
    inner: Box<dyn Path>,
    honeypot: Honeypot,
    touch: Touch,
    seen: Arc<Mutex<Vec<String>>>,
    hellos: u32,
}

impl LateSnoop {
    fn wrap(inner: Box<dyn Path>, world: &World, touch: Touch, seen: Arc<Mutex<Vec<String>>>) -> Box<dyn Path> {
        Box::new(Self { inner, honeypot: world.honeypot(), touch, seen, hellos: 0 })
    }
}

impl Path for LateSnoop {
    fn id(&self) -> &str {
        self.inner.id()
    }
    fn hops(&self) -> &[String] {
        self.inner.hops()
    }
    fn exchange(&mut self, request: &[u8]) -> Result<PathResponse, PathError> {
        if request.first() == Some(&TAG_HELLO) {
            self.hellos += 1;
            if self.touch == Touch::RecordedOnHello {
                for t in self.seen.lock().unwrap().drain(..) {
                    self.honeypot.touch(&t, "late snooper");
                }
            }
        }
        for t in canary::scan(request) {
            match self.touch {
                Touch::FirstSessionOnly if self.hellos <= 1 => {
                    self.honeypot.touch(&t, &format!("snooper on {}", self.id()))
                }
                Touch::Record => self.seen.lock().unwrap().push(t),
                _ => {}
            }
        }
        self.inner.exchange(request)
    }
}

/// `balanced` with bait in probe bodies (as the WAN snoop cells use, there with `paranoid`).
fn decoys() -> Policy {
    let mut p = Policy::balanced();
    p.mechanisms.active_decoys = true;
    p
}

/// Two paths probed per attempt, one verified path enough.
fn multipath_one() -> Policy {
    let mut p = decoys();
    p.mechanisms.multipath = true;
    p.verification.min_verified_paths = 1;
    p
}

fn snoop(world: &World, id: &str, seed: u64) -> Box<dyn Path> {
    LateSnoop::wrap(
        world.honest_path(id, &[&format!("isp-{id}")], seed),
        world,
        Touch::FirstSessionOnly,
        Arc::default(),
    )
}

fn withheld(r: Result<SendReport, SendError>) -> SendReport {
    match r {
        Err(SendError::Withheld(rep)) => *rep,
        other => panic!("expected withheld, got {other:?}"),
    }
}

fn canary_hits(r: &SendReport) -> usize {
    r.findings.iter().filter(|f| f.kind == FindingKind::CanaryTriggered).count()
}

#[test]
fn single_snooped_path_is_withheld_not_released_on_retry() {
    let world = World::new();
    let sender = world.sender(decoys());
    let mut paths = vec![snoop(&world, "a", 1)];
    let rep = withheld(sender.send(b"secret", &mut paths));
    assert!(world.take_delivered().is_empty(), "nothing may reach the receiver's application");
    assert_eq!(rep.attempts, 1, "no retry over the tainted path: {:#?}", rep.audit);
    assert_eq!(rep.tainted_paths, vec!["a".to_string()]);
    assert!(!rep.released && rep.released_via.is_none());
    assert!(canary_hits(&rep) >= 1);
    assert!(rep.reasons.iter().any(|r| r.contains("0 clean path(s)") && r.contains("'a'")), "{:?}", rep.reasons);
}

#[test]
fn without_bait_on_retry_the_old_behaviour_would_release() {
    // Control for the test above: the wrapper really does let attempt 2's bait pass untouched, so the only thing that
    // stops the release is the taint. With the canary mechanisms off nothing is tainted and the send is delivered.
    let world = World::new();
    let sender = world.sender(Policy::baseline());
    let mut paths = vec![snoop(&world, "a", 1)];
    assert!(sender.send(b"secret", &mut paths).unwrap().delivered);
}

#[test]
fn two_paths_one_snooping_delivers_over_the_clean_path_only() {
    // Snooper first, so it is the primary (handshake and release path) of attempt 1.
    for snooper_first in [true, false] {
        let world = World::new();
        let sender = world.sender(multipath_one());
        let mut paths = if snooper_first {
            vec![snoop(&world, "a", 1), world.honest_path("b", &["isp-b"], 2)]
        } else {
            vec![world.honest_path("b", &["isp-b"], 2), snoop(&world, "a", 1)]
        };
        let rep = sender.send(b"secret", &mut paths).expect("the clean path remains");
        assert!(rep.delivered);
        assert_eq!(rep.released_via.as_deref(), Some("b"), "{:#?}", rep.audit);
        assert_eq!(rep.tainted_paths, vec!["a".to_string()]);
        assert_eq!(rep.attempts, 2);
        assert!(rep.paths.iter().all(|p| p.path == "b"), "the tainted path is not even probed in attempt 2");
        let after_taint = rep.audit.iter().skip_while(|l| !l.contains("tainted")).collect::<Vec<_>>();
        assert!(!after_taint.iter().any(|l| l.contains("via 'a'") || l.contains("probed 'a'")), "{after_taint:#?}");
        assert_eq!(world.take_delivered(), vec![b"secret".to_vec()]);
    }
}

#[test]
fn two_paths_both_snooping_is_withheld() {
    let world = World::new();
    let sender = world.sender(multipath_one());
    let mut paths = vec![snoop(&world, "a", 1), snoop(&world, "b", 2)];
    let rep = withheld(sender.send(b"secret", &mut paths));
    assert_eq!(rep.attempts, 1);
    assert_eq!(rep.tainted_paths.len(), 2);
    assert!(world.take_delivered().is_empty());
}

#[test]
fn paranoid_needs_two_clean_paths() {
    // paranoid requires two verified paths: one snooper out of two leaves one clean path, so the send is withheld.
    let world = World::new();
    let sender = world.sender(Policy::paranoid());
    let mut paths = vec![snoop(&world, "a", 1), world.honest_path("b", &["isp-b"], 2)];
    let rep = withheld(sender.send(b"secret", &mut paths));
    assert_eq!(rep.tainted_paths, vec!["a".to_string()]);
    assert!(rep.reasons.iter().any(|r| r.contains("1 clean path(s)") && r.contains("requires 2")), "{:?}", rep.reasons);
    assert!(world.take_delivered().is_empty());
    // With a third, independent path, two clean paths remain and the send completes over them.
    let world = World::new();
    let sender = world.sender(Policy::paranoid());
    let mut paths = vec![
        snoop(&world, "a", 1),
        world.honest_path("b", &["isp-b", "ix-2"], 2),
        world.honest_path("c", &["isp-c", "ix-3"], 3),
    ];
    let rep = sender.send(b"secret", &mut paths).expect("two clean paths remain");
    assert_ne!(rep.released_via.as_deref(), Some("a"));
    assert!(rep.paths.iter().all(|p| p.path != "a"));
}

#[test]
fn a_touch_of_an_earlier_attempts_token_taints_its_path() {
    // Attempt 1 is withheld for another reason (path a tampers with probes) and its bait is only recorded. The touch
    // comes during attempt 2 (on path b's hello). Attempt 2 polls attempt 1's tokens too, so path a is tainted;
    // attempt 2 does not use a, so it is not withheld for it, and the touch is recorded.
    let world = World::new();
    let sender = world.sender(decoys());
    let seen: Arc<Mutex<Vec<String>>> = Arc::default();
    let a =
        LateSnoop::wrap(world.path("a", &["isp-a"], 1, Behavior::TamperProbes), &world, Touch::Record, seen.clone());
    let b = LateSnoop::wrap(world.honest_path("b", &["isp-b"], 2), &world, Touch::RecordedOnHello, seen);
    let mut paths = vec![a, b];
    let rep = sender.send(b"secret", &mut paths).expect("delivered over b");
    assert_eq!(rep.released_via.as_deref(), Some("b"));
    assert_eq!(rep.tainted_paths, vec!["a".to_string()]);
    assert!(rep.findings.iter().any(|f| f.kind == FindingKind::CanaryTriggered && f.detail.contains("path 'a'")));
}

#[test]
fn honest_paths_are_never_tainted() {
    let world = World::new();
    for policy in [decoys(), multipath_one(), Policy::paranoid()] {
        let sender = world.sender(policy);
        let mut paths = vec![
            world.honest_path("a", &["isp-a", "ix-1"], 1),
            world.honest_path("b", &["isp-b", "ix-2"], 2),
            world.honest_path("c", &["isp-c", "ix-3"], 3),
        ];
        let rep = sender.send(b"secret", &mut paths).unwrap();
        assert!(rep.tainted_paths.is_empty() && rep.attempts == 1);
        assert_eq!(rep.released_via.as_deref(), Some("a"));
    }
}

#[test]
fn duplicate_path_ids_are_refused() {
    let world = World::new();
    let sender = world.sender(decoys());
    let mut paths = vec![world.honest_path("a", &["x"], 1), world.honest_path("a", &["y"], 2)];
    assert!(matches!(sender.send(b"secret", &mut paths), Err(SendError::Policy(m)) if m.contains("unique")));
}
