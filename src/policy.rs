//! Security policy: which mechanisms run and what must hold before release.

use crate::error::{Error, Result};
use crate::limits::{MAX_PROBES_PER_PATH, MAX_PROBE_PLAINTEXT};
use crate::padding;
use serde::{Deserialize, Serialize};

/// Independently switchable mechanisms.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Mechanisms {
    /// Mechanism A: probes that detect tampering, duplication, odd timing.
    pub interception_detection: bool,
    /// Mechanism B: plaintext bait carrying canary tokens, watched via a honeypot.
    pub active_decoys: bool,
    /// Mechanism C: verify several paths and require measured path diversity.
    pub multipath: bool,
    /// Mechanism D: encrypted payload-shaped decoys.
    pub payload_like_decoys: bool,
    /// Mechanism E: canary tokens in probes; a trigger invalidates the session.
    pub canary: bool,
}

impl Default for Mechanisms {
    fn default() -> Self {
        Self {
            interception_detection: true,
            active_decoys: false,
            multipath: false,
            payload_like_decoys: false,
            canary: true,
        }
    }
}

/// Verification thresholds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Verification {
    /// Probes sent on each verified path.
    pub probes_per_path: u32,
    /// Minimum number of fully verified paths (multipath only).
    pub min_verified_paths: u32,
    /// Minimum pairwise path diversity in [0, 1] when two or more paths are required.
    pub min_path_diversity: f64,
    /// Withhold when the summed finding weight reaches this value.
    pub max_suspicion_score: f64,
    /// Round-trip time z-score above which a timing finding is recorded.
    pub max_rtt_zscore: f64,
    /// Floor, in milliseconds, of the `TransportSplit` diagnostic threshold. A relay that terminates TCP
    /// answers the TCP handshake itself, so a path's request/reply time exceeds its connect time. The
    /// note is recorded when the median of (request/reply time - connect time) reaches
    /// `max(cross_layer_gap_ms, cross_layer_z * standard error of that median)`, the standard error
    /// being estimated from the spread of the measured gaps. Never an alert. `0` turns the diagnostic off.
    /// Off by default (on in `paranoid` at 5 ms): its timing probes about double send latency (test-5), and it
    /// only catches a relay that does not know about the check.
    pub cross_layer_gap_ms: f64,
    /// Gap samples needed before the diagnostic decides. When `probes_per_path` is smaller, extra
    /// timing probes (indistinguishable from ordinary probes) are sent; their loss is ignored and they
    /// do not count toward verification. Range 2..=64.
    pub cross_layer_min_probes: u32,
    /// How many standard errors above zero the median gap must be before the note is recorded.
    pub cross_layer_z: f64,
    /// Plaintext length of payload-like decoys.
    pub payload_like_len: u32,
    /// Let a failing secondary path be excluded instead of blocking release.
    pub tolerate_failed_secondary_paths: bool,
    /// Withhold when canary events cannot be observed (source down or untrusted).
    /// Without this, an outage only lowers confidence and is reported as such.
    pub canary_required: bool,
}

impl Default for Verification {
    fn default() -> Self {
        Self {
            probes_per_path: 3,
            min_verified_paths: 1,
            min_path_diversity: 0.5,
            max_suspicion_score: 1.0,
            max_rtt_zscore: 4.0,
            cross_layer_gap_ms: 0.0,
            cross_layer_min_probes: 10,
            cross_layer_z: 4.0,
            payload_like_len: 256,
            tolerate_failed_secondary_paths: false,
            canary_required: false,
        }
    }
}

/// Failure handling.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Failure {
    /// Fresh-handshake retries after a withheld attempt. Each retry uses new
    /// ephemeral keys and starts from the next path.
    pub max_retries: u32,
    /// Send an authenticated close so the receiver drops the session keys.
    pub close_session_on_failure: bool,
}

impl Default for Failure {
    fn default() -> Self {
        Self { max_retries: 2, close_session_on_failure: true }
    }
}

/// Payload length padding (issue #23). Opt-in: off in `baseline` and `balanced`, on in `paranoid`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Padding {
    /// Pad each payload, inside the encryption, to the smallest bucket that fits.
    pub enabled: bool,
    /// Padded data sizes in bytes, strictly increasing, 1 to 16 entries, each 16..=262144. Payloads larger than the
    /// last bucket are padded to the protocol maximum (262144). Each costs bandwidth only: up to the next bucket.
    pub buckets: Vec<u32>,
}

impl Default for Padding {
    fn default() -> Self {
        Self { enabled: false, buckets: padding::DEFAULT_BUCKETS.to_vec() }
    }
}

/// Complete policy.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Policy {
    /// Policy name, recorded in audit output.
    pub name: String,
    /// Mechanism switches.
    pub mechanisms: Mechanisms,
    /// Verification thresholds.
    pub verification: Verification,
    /// Failure handling.
    pub failure: Failure,
    /// Payload length padding.
    pub padding: Padding,
}

impl Default for Policy {
    fn default() -> Self {
        Self::balanced()
    }
}

impl Policy {
    /// Authenticated encryption only. No probing.
    pub fn baseline() -> Self {
        Self {
            name: "baseline".into(),
            mechanisms: Mechanisms {
                interception_detection: false,
                active_decoys: false,
                multipath: false,
                payload_like_decoys: false,
                canary: false,
            },
            ..Self::balanced()
        }
    }
    /// Interception detection plus canary tokens on the primary path.
    pub fn balanced() -> Self {
        Self {
            name: "balanced".into(),
            mechanisms: Mechanisms::default(),
            verification: Verification::default(),
            failure: Failure::default(),
            padding: Padding::default(),
        }
    }
    /// Everything on, two independent verified paths required.
    pub fn paranoid() -> Self {
        Self {
            name: "paranoid".into(),
            mechanisms: Mechanisms {
                interception_detection: true,
                active_decoys: true,
                multipath: true,
                payload_like_decoys: true,
                canary: true,
            },
            verification: Verification {
                probes_per_path: 4,
                min_verified_paths: 2,
                cross_layer_gap_ms: 5.0,
                tolerate_failed_secondary_paths: true,
                canary_required: true,
                ..Verification::default()
            },
            failure: Failure::default(),
            padding: Padding { enabled: true, ..Padding::default() },
        }
    }
    /// Look up a preset by name.
    pub fn preset(name: &str) -> Option<Self> {
        match name {
            "baseline" => Some(Self::baseline()),
            "balanced" => Some(Self::balanced()),
            "paranoid" => Some(Self::paranoid()),
            _ => None,
        }
    }
    /// Parse and validate a TOML policy.
    pub fn from_toml_str(s: &str) -> Result<Self> {
        let p: Policy = toml::from_str(s).map_err(|e| Error::Policy(e.to_string()))?;
        p.validate()?;
        Ok(p)
    }
    /// Serialize to TOML.
    pub fn to_toml(&self) -> String {
        toml::to_string_pretty(self).expect("policy is always serializable")
    }
    /// Reject nonsensical values.
    pub fn validate(&self) -> Result<()> {
        let v = &self.verification;
        let bad = |m: &str| Err(Error::Policy(m.to_string()));
        if !(1..=MAX_PROBES_PER_PATH).contains(&v.probes_per_path) {
            return bad("probes_per_path must be 1..=64");
        }
        if v.min_verified_paths == 0 || v.min_verified_paths > 16 {
            return bad("min_verified_paths must be 1..=16");
        }
        if !(0.0..=1.0).contains(&v.min_path_diversity) {
            return bad("min_path_diversity must be within 0..=1");
        }
        if !v.max_suspicion_score.is_finite() || v.max_suspicion_score < 0.0 {
            return bad("max_suspicion_score must be a non-negative number");
        }
        if !v.max_rtt_zscore.is_finite() || v.max_rtt_zscore <= 0.0 {
            return bad("max_rtt_zscore must be positive");
        }
        if !v.cross_layer_gap_ms.is_finite() || v.cross_layer_gap_ms < 0.0 {
            return bad("cross_layer_gap_ms must be a non-negative number (0 disables)");
        }
        if !(2..=MAX_PROBES_PER_PATH).contains(&v.cross_layer_min_probes) {
            return bad("cross_layer_min_probes must be 2..=64");
        }
        if !v.cross_layer_z.is_finite() || v.cross_layer_z <= 0.0 {
            return bad("cross_layer_z must be positive");
        }
        if !(16..=MAX_PROBE_PLAINTEXT as u32).contains(&v.payload_like_len) {
            return bad("payload_like_len must be 16..=16384");
        }
        if let Err(m) = padding::validate_buckets(&self.padding.buckets) {
            return bad(m);
        }
        if self.failure.max_retries > 10 {
            return bad("max_retries must be at most 10");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_validate_and_roundtrip() {
        for name in ["baseline", "balanced", "paranoid"] {
            let p = Policy::preset(name).unwrap();
            p.validate().unwrap();
            assert_eq!(Policy::from_toml_str(&p.to_toml()).unwrap(), p);
        }
    }

    #[test]
    fn partial_toml_uses_defaults() {
        let p = Policy::from_toml_str("[mechanisms]\nmultipath = true\n").unwrap();
        assert!(p.mechanisms.multipath);
        assert!(p.mechanisms.interception_detection);
    }

    #[test]
    fn rejects_unknown_and_invalid() {
        assert!(Policy::from_toml_str("[mechanisms]\nbogus = true\n").is_err());
        assert!(Policy::from_toml_str("[verification]\nprobes_per_path = 0\n").is_err());
        assert!(Policy::from_toml_str("[verification]\nmin_path_diversity = 2.0\n").is_err());
        assert!(Policy::from_toml_str("[verification]\ncross_layer_min_probes = 1\n").is_err());
        assert!(Policy::from_toml_str("[verification]\ncross_layer_min_probes = 65\n").is_err());
        assert!(Policy::from_toml_str("[verification]\ncross_layer_z = 0.0\n").is_err());
    }
}
