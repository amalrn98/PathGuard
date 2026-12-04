//! Protocol versions and version negotiation.
//!
//! The hello names the version its own fields are laid out in (`version`) and the highest
//! version the sender implements (`max_version`). Both are inside the signed hello input, and
//! the acknowledgement repeats `version` inside its signed input, so neither can be changed in
//! transit without breaking a signature.
//!
//! Negotiation:
//! 1. The sender writes its hello in its latest version.
//! 2. A receiver that does not accept that version answers `VersionReject` with the list of
//!    versions it accepts. That answer is unauthenticated.
//! 3. The sender retries **once**, with the highest version on that list that it implements and
//!    that is at or above its own minimum. `max_version` stays at the sender's real maximum.
//! 4. Downgrade check: a receiver that accepts some version above `version` and at or below
//!    `max_version` refuses the hello with `Downgrade`. A forged `VersionReject` can therefore
//!    only push two peers to an older version when neither of them accepts a newer one.
//!
//! The minimum on each side is configuration. Raising it is how a version is retired.

/// First draft: X25519 key agreement, Ed25519 identities. **Retired** (issue #24 step 3): its layout
/// cannot carry a hybrid identity, so this build no longer implements it and answers `VersionReject`.
pub const V1: u8 = 1;
/// Hybrid key agreement X25519 + ML-KEM-768 and hybrid identities Ed25519 + ML-DSA-65 (issue #24).
/// Frozen 2026-12-04 (stage 2): golden vectors in `tests/vectors/wire_v2.txt`; changes need a new version.
pub const V2: u8 = 2;

/// Versions this build can encode and decode, in increasing order.
pub const IMPLEMENTED: &[u8] = &[V2];

/// Newest implemented version; senders try it first.
pub const LATEST: u8 = V2;

/// Default lowest version a sender or receiver accepts.
pub const DEFAULT_MIN: u8 = V2;

/// Most versions a `VersionReject` may list.
pub const MAX_LISTED: usize = 16;

// Compile-time consistency checks.
const _: () = assert!(LATEST == IMPLEMENTED[IMPLEMENTED.len() - 1]);
const _: () = assert!(DEFAULT_MIN >= IMPLEMENTED[0] && DEFAULT_MIN <= LATEST);
const _: () = assert!(IMPLEMENTED.len() <= MAX_LISTED);

/// Whether this build implements `v`.
pub fn is_implemented(v: u8) -> bool {
    IMPLEMENTED.contains(&v)
}

/// Implemented versions at or above `min`, in increasing order.
pub fn accepted(min: u8) -> Vec<u8> {
    IMPLEMENTED.iter().copied().filter(|&v| v >= min).collect()
}

/// Why a receiver refuses the versions in a hello.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// `max_version` is below `version`: the hello contradicts itself.
    Inconsistent,
    /// The receiver does not accept `version`.
    Unsupported,
    /// The receiver accepts a version newer than `version` that the sender also implements.
    Downgrade,
}

/// Receiver-side decision for a hello written in `version` by a sender whose highest is `max_version`.
pub fn check_hello(version: u8, max_version: u8, accepted: &[u8]) -> Result<(), Refusal> {
    if max_version < version {
        return Err(Refusal::Inconsistent);
    }
    if !accepted.contains(&version) {
        return Err(Refusal::Unsupported);
    }
    if accepted.iter().any(|&v| v > version && v <= max_version) {
        return Err(Refusal::Downgrade);
    }
    Ok(())
}

/// Sender-side choice after a `VersionReject` listing `offered`, having tried `tried`.
/// Returns the highest version below `tried` that the sender implements and accepts (`>= min`),
/// or `None` when there is no common version.
pub fn fallback(offered: &[u8], min: u8, tried: u8) -> Option<u8> {
    offered.iter().copied().filter(|&v| v < tried && v >= min && is_implemented(v)).max()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_matching_version() {
        assert_eq!(check_hello(1, 1, &[1]), Ok(()));
        assert_eq!(check_hello(2, 2, &[1, 2]), Ok(()));
        assert_eq!(check_hello(2, 3, &[1, 2]), Ok(()), "sender newer than receiver is fine");
    }

    #[test]
    fn refuses_inconsistent_and_unsupported() {
        assert_eq!(check_hello(2, 1, &[1, 2]), Err(Refusal::Inconsistent));
        assert_eq!(check_hello(3, 3, &[1, 2]), Err(Refusal::Unsupported));
        assert_eq!(check_hello(1, 2, &[2]), Err(Refusal::Unsupported), "below the receiver minimum");
    }

    #[test]
    fn detects_downgrade() {
        // Both sides accept 2, yet the hello is in 1: someone forged a VersionReject.
        assert_eq!(check_hello(1, 2, &[1, 2]), Err(Refusal::Downgrade));
        assert_eq!(check_hello(1, 3, &[1, 3]), Err(Refusal::Downgrade));
        // The receiver's newer version is above what the sender implements: a genuine fallback.
        assert_eq!(check_hello(1, 1, &[1, 2]), Ok(()));
    }

    #[test]
    fn fallback_picks_highest_common_at_or_above_min() {
        // Only version 2 is implemented, so no fallback below it exists in this build.
        assert_eq!(fallback(&[1], 1, 2), None, "version 1 is retired");
        assert_eq!(fallback(&[7, 9], 1, 2), None, "nothing implemented in common");
        assert_eq!(fallback(&[2], 1, 3), Some(2), "a future sender falls back to 2");
        assert_eq!(fallback(&[2], 3, 3), None, "sender minimum refuses 2");
        assert_eq!(fallback(&[1, 2], 1, 2), None, "never retries the version that was refused");
        assert_eq!(fallback(&[], 1, 1), None);
    }

    #[test]
    fn accepted_respects_minimum() {
        assert_eq!(accepted(1), IMPLEMENTED.to_vec());
        assert!(accepted(LATEST + 1).is_empty());
    }
}
