//! Interception indicators and scoring.
//!
//! Findings are evidence, not verdicts. Hard cryptographic failures are
//! `Critical`. Timing and duplication are weak signals and carry small weights.
//!
//! Every finding also has a [`FindingClass`]. **Security** findings need an active party: a MAC that
//! does not verify, an altered probe, a duplicated frame, a touched canary. **Path-quality** findings
//! are what loss, delay and congestion produce on their own: a lost probe, a slow reply, a `Busy`
//! answer. Only security findings count as alerts and toward the suspicion score. This is deliberate:
//! an attacker who can only drop or delay packets could otherwise raise alerts at will and train users
//! to ignore them before a real attack. Loss still matters, through verification: a path whose probes
//! mostly fail is not verified, and nothing is released over it.

use std::collections::HashMap;
use std::fmt;
use std::time::Duration;

/// How strong a finding is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    /// Weak signal (timing).
    Low,
    /// Plausibly benign alone (loss, duplication).
    Medium,
    /// Cryptographic failure or direct evidence of exposure.
    Critical,
}

impl Severity {
    /// Contribution to the suspicion score.
    pub fn weight(self) -> f64 {
        match self {
            Severity::Low => 0.25,
            Severity::Medium => 0.5,
            Severity::Critical => 100.0,
        }
    }
}

/// Whether a finding is evidence of an active party or only of a poor path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FindingClass {
    /// Needs an active party (or a key holder). Counts as an alert and toward the suspicion score.
    Security,
    /// Loss, delay, congestion or an outage can cause it alone. Reported, never an alert.
    PathQuality,
}

/// What was observed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FindingKind {
    /// Handshake failed (wrong identity, bad signature, rejection).
    HandshakeFailure,
    /// The receiver (or something on the path) answered `Busy` to the hello. The answer is not
    /// authenticated, so it only says "try later": it is an availability signal, not evidence of tampering.
    ReceiverBusy,
    /// Probe reply MAC did not verify.
    ReplyAuthFailure,
    /// Reply could not be parsed or answered a different probe.
    MalformedReply,
    /// Receiver rejected an authentic probe, so it was altered in transit.
    ProbeRejected,
    /// More than one reply to a single probe.
    DuplicateReply,
    /// No reply (loss, drop, timeout).
    NoReply,
    /// Round-trip time far above the path baseline.
    TimingAnomaly,
    /// A canary token was touched.
    CanaryTriggered,
    /// The receiver rejected the payload message (for example AEAD authentication failed).
    PayloadRejected,
    /// The payload acknowledgement had an invalid MAC or could not be parsed.
    PayloadAckInvalid,
    /// No acknowledgement arrived for the payload.
    PayloadUnacknowledged,
    /// The canary source could not be reached, or its answer was not authentic.
    CanarySourceFailure,
    /// Diagnostic: the TCP handshake completes much sooner than the request/reply exchange, which is what
    /// a relay that terminates TCP produces (docs/research/08-cross-layer-study.md). A relay that delays
    /// its own handshake replies hides this, and a slow receiver can mimic it, so it is never an alert.
    TransportSplit,
}

/// One observation.
#[derive(Debug, Clone)]
pub struct Finding {
    /// Kind.
    pub kind: FindingKind,
    /// Severity.
    pub severity: Severity,
    /// Path id, or `session` for session-level findings.
    pub path: String,
    /// Human-readable detail.
    pub detail: String,
}

impl Finding {
    /// Build a finding.
    pub fn new(kind: FindingKind, severity: Severity, path: &str, detail: impl Into<String>) -> Self {
        Self { kind, severity, path: path.to_string(), detail: detail.into() }
    }

    /// Security evidence or path quality. A canary-source failure is security evidence only when it is
    /// `Critical` (an untrusted answer, or an outage under `canary_required`).
    pub fn class(&self) -> FindingClass {
        match self.kind {
            FindingKind::NoReply
            | FindingKind::TimingAnomaly
            | FindingKind::ReceiverBusy
            | FindingKind::PayloadUnacknowledged
            | FindingKind::TransportSplit => FindingClass::PathQuality,
            FindingKind::CanarySourceFailure if self.severity < Severity::Critical => FindingClass::PathQuality,
            _ => FindingClass::Security,
        }
    }

    /// True for security evidence (an alert).
    pub fn is_alert(&self) -> bool {
        self.class() == FindingClass::Security
    }
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{:?}] {:?} on {}: {}", self.severity, self.kind, self.path, self.detail)
    }
}

/// Sum of finding weights.
pub fn score<'a>(findings: impl IntoIterator<Item = &'a Finding>) -> f64 {
    findings.into_iter().fold(0.0, |acc, f| acc + f.severity.weight())
}

/// Sum of the weights of security findings only. This is the suspicion score the sender compares with
/// `max_suspicion_score`; path-quality findings never move it.
pub fn security_score<'a>(findings: impl IntoIterator<Item = &'a Finding>) -> f64 {
    score(findings.into_iter().filter(|f| f.is_alert()))
}

/// Collapse repeated findings of the same kind on the same path, keeping the
/// first occurrence and a count. Order of first appearance is preserved.
pub fn summarize<'a>(findings: impl IntoIterator<Item = &'a Finding>) -> Vec<(&'a Finding, usize)> {
    let mut out: Vec<(&Finding, usize)> = Vec::new();
    for f in findings {
        match out.iter_mut().find(|(g, _)| g.kind == f.kind && g.path == f.path) {
            Some((_, n)) => *n += 1,
            None => out.push((f, 1)),
        }
    }
    out
}

#[derive(Default)]
struct Welford {
    n: u32,
    mean: f64,
    m2: f64,
}

/// Per-path round-trip time baseline using Welford's online algorithm.
pub struct Detector {
    max_z: f64,
    min_samples: u32,
    base: HashMap<String, Welford>,
}

impl Detector {
    /// New detector flagging samples above `max_z` standard deviations.
    pub fn new(max_z: f64) -> Self {
        Self { max_z, min_samples: 2, base: HashMap::new() }
    }

    /// Record an RTT sample. Returns a `Low` finding when it is far above the
    /// baseline. The deviation has a floor (10% of the mean, at least 1 ms) so
    /// very stable links do not produce spurious alerts.
    pub fn observe_rtt(&mut self, path: &str, rtt: Duration) -> Option<Finding> {
        let x = rtt.as_secs_f64() * 1000.0;
        let w = self.base.entry(path.to_string()).or_default();
        let mut out = None;
        if w.n >= self.min_samples {
            let var = w.m2 / (w.n as f64 - 1.0);
            let sd = var.sqrt().max(0.1 * w.mean).max(1.0);
            let z = (x - w.mean) / sd;
            if z > self.max_z {
                out = Some(Finding::new(
                    FindingKind::TimingAnomaly,
                    Severity::Low,
                    path,
                    format!("rtt {x:.1} ms is {z:.1} deviations above baseline {:.1} ms", w.mean),
                ));
            }
        }
        w.n += 1;
        let d = x - w.mean;
        w.mean += d / w.n as f64;
        w.m2 += d * (x - w.mean);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_spike_not_jitter() {
        let mut d = Detector::new(4.0);
        let ms = |v: f64| Duration::from_secs_f64(v / 1000.0);
        assert!(d.observe_rtt("p", ms(20.0)).is_none());
        assert!(d.observe_rtt("p", ms(21.0)).is_none());
        assert!(d.observe_rtt("p", ms(19.5)).is_none());
        assert!(d.observe_rtt("p", ms(80.0)).is_some());
    }

    #[test]
    fn summarize_groups_repeats() {
        let f = vec![
            Finding::new(FindingKind::NoReply, Severity::Medium, "p", "a"),
            Finding::new(FindingKind::NoReply, Severity::Medium, "p", "b"),
            Finding::new(FindingKind::NoReply, Severity::Medium, "q", "c"),
        ];
        let s = summarize(&f);
        assert_eq!(s.len(), 2);
        assert_eq!(s[0].1, 2);
    }

    #[test]
    fn empty_score_is_positive_zero() {
        assert!(score(&[]).is_sign_positive());
    }

    #[test]
    fn loss_delay_and_busy_are_path_quality_not_alerts() {
        let q = [
            FindingKind::NoReply,
            FindingKind::TimingAnomaly,
            FindingKind::ReceiverBusy,
            FindingKind::PayloadUnacknowledged,
            FindingKind::TransportSplit,
        ];
        for k in q {
            assert!(!Finding::new(k, Severity::Medium, "p", "").is_alert(), "{k:?}");
        }
        let s = [
            FindingKind::ReplyAuthFailure,
            FindingKind::MalformedReply,
            FindingKind::ProbeRejected,
            FindingKind::DuplicateReply,
            FindingKind::CanaryTriggered,
            FindingKind::PayloadRejected,
            FindingKind::PayloadAckInvalid,
            FindingKind::HandshakeFailure,
        ];
        for k in s {
            assert!(Finding::new(k, Severity::Medium, "p", "").is_alert(), "{k:?}");
        }
        // A canary-source outage is quality unless the policy made it blocking (Critical).
        assert!(!Finding::new(FindingKind::CanarySourceFailure, Severity::Medium, "s", "").is_alert());
        assert!(Finding::new(FindingKind::CanarySourceFailure, Severity::Critical, "s", "").is_alert());
    }

    #[test]
    fn security_score_ignores_path_quality() {
        let f = vec![
            Finding::new(FindingKind::NoReply, Severity::Medium, "p", ""),
            Finding::new(FindingKind::NoReply, Severity::Medium, "p", ""),
            Finding::new(FindingKind::TimingAnomaly, Severity::Low, "p", ""),
            Finding::new(FindingKind::DuplicateReply, Severity::Medium, "p", ""),
        ];
        assert!((security_score(&f) - 0.5).abs() < 1e-9);
    }

    #[test]
    fn score_sums_weights() {
        let f = vec![
            Finding::new(FindingKind::NoReply, Severity::Medium, "p", ""),
            Finding::new(FindingKind::TimingAnomaly, Severity::Low, "p", ""),
        ];
        assert!((score(&f) - 0.75).abs() < 1e-9);
    }
}
