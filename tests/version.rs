//! Protocol version field and negotiation (issue #24, step 1).

use pathguard::crypto::Identity;
use pathguard::message::{Message, RejectCode, TAG_HELLO, TAG_PAYLOAD};
use pathguard::path::{Path, PathError, PathResponse};
use pathguard::{version, Policy, ReceiverConfig, SendError, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

mod common;
use common::{make_hello, make_hello_versioned, new_receiver, reject, NOW};

fn version_reject(bytes: &[u8]) -> Option<Vec<u8>> {
    match Message::decode(bytes) {
        Ok(Message::VersionReject { versions }) => Some(versions),
        _ => None,
    }
}

#[test]
fn hello_in_an_unknown_version_gets_the_accepted_list() {
    let (mut recv, _) = new_receiver();
    recv.allow_any_authenticated_sender();
    let mut bytes = make_hello(&Identity::generate(), &recv.public()).bytes;
    assert_eq!(bytes[0], TAG_HELLO);
    bytes[1] = 200;
    assert_eq!(version_reject(&recv.handle(&bytes)), Some(version::accepted(version::DEFAULT_MIN)));
    // A future version may have any layout; the receiver reads only the version byte.
    assert_eq!(version_reject(&recv.handle(&[TAG_HELLO, 200])), Some(version::accepted(version::DEFAULT_MIN)));
    assert_eq!(recv.stats().rejected_version, 2);
    assert_eq!(recv.session_count(), 0);
}

#[test]
fn version_bytes_are_signed() {
    let (mut recv, _) = new_receiver();
    recv.allow_any_authenticated_sender();
    // Raising max_version in transit passes the version checks but breaks the signature.
    let mut bytes = make_hello(&Identity::generate(), &recv.public()).bytes;
    bytes[2] = bytes[2].wrapping_add(1);
    assert_eq!(reject(&recv.handle(&bytes)), Some(RejectCode::AuthFailed));
    assert_eq!(recv.session_count(), 0);
}

#[test]
fn inconsistent_versions_are_a_bad_request() {
    let (mut recv, _) = new_receiver();
    recv.allow_any_authenticated_sender();
    let h = make_hello_versioned(&Identity::generate(), &recv.public(), NOW, version::LATEST, version::LATEST - 1);
    assert_eq!(reject(&recv.handle(&h.bytes)), Some(RejectCode::BadRequest));
}

#[test]
fn sender_newer_than_receiver_is_accepted() {
    // A sender that implements a future version but writes its hello in one the receiver accepts.
    let (mut recv, _) = new_receiver();
    recv.allow_any_authenticated_sender();
    let h = make_hello_versioned(&Identity::generate(), &recv.public(), NOW, version::LATEST, 250);
    let ack = recv.handle(&h.bytes);
    assert!(h.finish(&ack).is_some());
}

#[test]
fn ack_must_repeat_the_hello_version() {
    let (mut recv, _) = new_receiver();
    recv.allow_any_authenticated_sender();
    let h = make_hello(&Identity::generate(), &recv.public());
    let mut ack = recv.handle(&h.bytes);
    ack[1] = 200;
    assert!(Message::decode(&ack).is_err(), "ack in an unknown version does not parse");
    assert!(h.finish(&ack).is_none());
}

#[test]
fn receiver_min_version_must_be_implemented() {
    let cfg = ReceiverConfig { min_version: version::LATEST + 1, ..ReceiverConfig::default() };
    assert!(cfg.validate().is_err());
    assert!(ReceiverConfig::default().validate().is_ok());
}

/// A path that answers every request with the same bytes and records what it was sent.
struct Canned {
    answer: Vec<u8>,
    seen: Arc<Mutex<Vec<Vec<u8>>>>,
}

impl Path for Canned {
    fn id(&self) -> &str {
        "canned"
    }
    fn hops(&self) -> &[String] {
        &[]
    }
    fn exchange(&mut self, request: &[u8]) -> Result<PathResponse, PathError> {
        self.seen.lock().unwrap().push(request.to_vec());
        Ok(PathResponse { replies: vec![self.answer.clone()], rtt: Duration::from_millis(1), connect: None })
    }
}

fn send_against(answer: Message, sender: Sender) -> (Result<pathguard::SendReport, SendError>, Vec<Vec<u8>>) {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let mut paths: Vec<Box<dyn Path>> = vec![Box::new(Canned { answer: answer.encode(), seen: seen.clone() })];
    let r = sender.send(b"secret", &mut paths);
    let seen = seen.lock().unwrap().clone();
    (r, seen)
}

fn handshake_failure_text(r: &Result<pathguard::SendReport, SendError>) -> String {
    match r {
        Err(SendError::Handshake(rep)) => rep.findings.iter().map(|f| f.detail.clone()).collect::<Vec<_>>().join("; "),
        other => panic!("expected a handshake failure, got {other:?}"),
    }
}

fn new_sender() -> Sender {
    Sender::new(Identity::generate(), Identity::generate().public(), Policy::baseline())
}

#[test]
fn no_common_version_fails_closed() {
    let (r, seen) = send_against(Message::VersionReject { versions: vec![200] }, new_sender());
    assert!(handshake_failure_text(&r).contains("no common protocol version"));
    assert!(!seen.is_empty());
    for req in &seen {
        assert_eq!(req[0], TAG_HELLO, "only hellos may be sent");
        assert_eq!(req[1], version::LATEST);
        assert_ne!(req[0], TAG_PAYLOAD);
    }
}

#[test]
fn sender_never_retries_the_refused_version() {
    // A forged VersionReject that lists only the version just tried cannot cause a retry loop.
    let (r, seen) = send_against(Message::VersionReject { versions: vec![version::LATEST] }, new_sender());
    assert!(handshake_failure_text(&r).contains("no common protocol version"));
    let attempts = match &r {
        Err(SendError::Handshake(rep)) => rep.attempts as usize,
        _ => unreachable!(),
    };
    assert_eq!(seen.len(), attempts, "one hello per attempt, no version retry");
}

#[test]
fn downgrade_reject_fails_closed() {
    let (r, _) = send_against(Message::Reject { code: RejectCode::Downgrade }, new_sender());
    assert!(handshake_failure_text(&r).contains("Downgrade"));
}

#[test]
fn sender_min_version_above_implemented_sends_nothing() {
    let (r, seen) =
        send_against(Message::Reject { code: RejectCode::Busy }, new_sender().with_min_version(version::LATEST + 1));
    assert!(handshake_failure_text(&r).contains("min_version"));
    assert!(seen.is_empty(), "no hello leaves a misconfigured sender");
}
