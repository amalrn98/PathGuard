//! Receiver key pin sets and signed revocation statements (key management).
//!
//! A sender pins a primary receiver key and up to [`MAX_PINS`]` - 1` backup keys, in order of preference. The
//! operator keeps the backup's secret offline. When the primary is retired, the receiver starts with the backup
//! and senders move to it without a configuration change: a hello addressed to a key the receiver does not hold is
//! refused, and the sender tries the next pin. Every pin is a full pin (the hash of both public keys), so moving to
//! a backup never weakens authentication; a forged refusal can only make the handshake fail, as dropping it could.
//!
//! A revocation statement says "do not use key K". It is signed by K itself (prepared at key generation and kept
//! offline, as with an OpenPGP revocation certificate) or by another key in the same pin set (a backup revoking a
//! lost primary). Revocation only ever removes trust, so the worst a holder of a stolen pinned key can do with it is
//! revoke pins: denial of service, never a new trusted key. There is no online service: statements are files the
//! operator hands to senders.
//!
//! File form, one `name=value` per line after the first:
//!
//! ```text
//! pathguard-revocation-v1
//! revoked=<64 hex: id of the revoked key>
//! reason=compromised|superseded|unspecified
//! issued=<unix seconds>
//! signer=<hex: both public keys of the signer, 1984 bytes>
//! signature=<hex: hybrid signature, 3373 bytes>
//! ```
//!
//! The signed input is `"pathguard/revocation/v1" || revoked || reason u8 || issued u64 || signer id`.

use crate::crypto::{Identity, PublicIdentity, PublicKeys, HYBRID_SIG_LEN, PUBLIC_KEYS_LEN};
use crate::util;
use std::collections::HashSet;

/// Most keys in one pin set (primary and backups).
pub const MAX_PINS: usize = 4;
/// First line of a revocation file.
pub const REVOCATION_MAGIC: &str = "pathguard-revocation-v1";
/// Largest revocation file accepted, in bytes.
pub const MAX_REVOCATION_FILE: usize = 16 * 1024;

/// Why a key is revoked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RevocationReason {
    /// No reason given.
    Unspecified = 0,
    /// The secret key was or may have been exposed.
    Compromised = 1,
    /// The key was retired in favour of another.
    Superseded = 2,
}

impl RevocationReason {
    /// Parse the file spelling.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "unspecified" => Some(Self::Unspecified),
            "compromised" => Some(Self::Compromised),
            "superseded" => Some(Self::Superseded),
            _ => None,
        }
    }
    /// File spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unspecified => "unspecified",
            Self::Compromised => "compromised",
            Self::Superseded => "superseded",
        }
    }
}

/// Pin set and revocation errors.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum PinError {
    /// A key appears twice.
    #[error("key {0} is pinned twice")]
    Duplicate(String),
    /// More than [`MAX_PINS`] keys.
    #[error("at most {MAX_PINS} receiver keys can be pinned")]
    TooMany,
    /// The revocation file is malformed.
    #[error("revocation file: {0}")]
    Format(&'static str),
    /// The signature does not verify.
    #[error("revocation signature is invalid")]
    BadSignature,
    /// The signer is neither the revoked key nor another key of this pin set.
    #[error("revocation is signed by {0}, which is not in the pin set")]
    UntrustedSigner(String),
}

/// A signed statement that a receiver key must no longer be used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Revocation {
    /// The revoked key.
    pub revoked: PublicIdentity,
    /// Why.
    pub reason: RevocationReason,
    /// When it was signed (unix seconds; informational).
    pub issued: u64,
    /// Both public keys of the signer.
    pub signer: Box<[u8; PUBLIC_KEYS_LEN]>,
    /// Hybrid signature over [`Revocation::signed_input`].
    pub signature: Box<[u8; HYBRID_SIG_LEN]>,
}

impl Revocation {
    fn input(revoked: &PublicIdentity, reason: RevocationReason, issued: u64, signer: &PublicIdentity) -> Vec<u8> {
        let mut v = b"pathguard/revocation/v1".to_vec();
        v.extend_from_slice(&revoked.0);
        v.push(reason as u8);
        v.extend_from_slice(&issued.to_be_bytes());
        v.extend_from_slice(&signer.0);
        v
    }

    /// The bytes the signature covers.
    pub fn signed_input(&self) -> Vec<u8> {
        Self::input(&self.revoked, self.reason, self.issued, &self.signer_id())
    }

    /// Sign a revocation of `revoked` with `signer` (the revoked key itself, or another key of the same pin set).
    pub fn sign(signer: &Identity, revoked: PublicIdentity, reason: RevocationReason, issued: u64) -> Self {
        let input = Self::input(&revoked, reason, issued, &signer.public());
        Self { revoked, reason, issued, signer: signer.public_keys().to_bytes(), signature: signer.sign(&input) }
    }

    /// Id of the signing key.
    pub fn signer_id(&self) -> PublicIdentity {
        PublicKeys::from_bytes(&self.signer).id()
    }

    /// Whether the signature verifies (says nothing about whether the signer is trusted).
    pub fn verify(&self) -> bool {
        PublicKeys::from_bytes(&self.signer).verify(&self.signed_input(), &self.signature)
    }

    /// File form.
    pub fn to_text(&self) -> String {
        format!(
            "{REVOCATION_MAGIC}\nrevoked={}\nreason={}\nissued={}\nsigner={}\nsignature={}\n",
            self.revoked.to_hex(),
            self.reason.as_str(),
            self.issued,
            util::hex(&self.signer[..]),
            util::hex(&self.signature[..])
        )
    }

    /// Parse the file form. The signature is not checked here; see [`PinSet::apply`].
    pub fn from_text(text: &str) -> Result<Self, PinError> {
        if text.len() > MAX_REVOCATION_FILE {
            return Err(PinError::Format("file too large"));
        }
        let mut lines = text.lines();
        if lines.next() != Some(REVOCATION_MAGIC) {
            return Err(PinError::Format("not a revocation file"));
        }
        let mut get = |name: &str| -> Result<&str, PinError> {
            lines
                .next()
                .and_then(|l| l.strip_prefix(name))
                .and_then(|l| l.strip_prefix('='))
                .ok_or(PinError::Format("fields missing or out of order"))
        };
        let revoked = PublicIdentity::from_hex(get("revoked")?).ok_or(PinError::Format("bad revoked key"))?;
        let reason = RevocationReason::parse(get("reason")?).ok_or(PinError::Format("unknown reason"))?;
        let issued_s = get("issued")?;
        if issued_s.is_empty() || issued_s.len() > 20 || !issued_s.bytes().all(|b| b.is_ascii_digit()) {
            return Err(PinError::Format("bad issued time"));
        }
        let issued = issued_s.parse().map_err(|_| PinError::Format("bad issued time"))?;
        let signer =
            Box::new(util::from_hex::<PUBLIC_KEYS_LEN>(get("signer")?).ok_or(PinError::Format("bad signer keys"))?);
        let signature =
            Box::new(util::from_hex::<HYBRID_SIG_LEN>(get("signature")?).ok_or(PinError::Format("bad signature"))?);
        if lines.any(|l| !l.is_empty()) {
            return Err(PinError::Format("trailing content"));
        }
        Ok(Self { revoked, reason, issued, signer, signature })
    }
}

/// The receiver keys a sender trusts, in order of preference, and which of them are revoked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PinSet {
    pins: Vec<PublicIdentity>,
    revoked: HashSet<PublicIdentity>,
}

impl PinSet {
    /// A set with one key.
    pub fn new(primary: PublicIdentity) -> Self {
        Self { pins: vec![primary], revoked: HashSet::new() }
    }

    /// Add a backup key (tried after the keys already in the set).
    pub fn with_backup(mut self, backup: PublicIdentity) -> Result<Self, PinError> {
        if self.pins.contains(&backup) {
            return Err(PinError::Duplicate(backup.fingerprint()));
        }
        if self.pins.len() >= MAX_PINS {
            return Err(PinError::TooMany);
        }
        self.pins.push(backup);
        Ok(self)
    }

    /// Every pinned key, revoked or not, in order.
    pub fn pins(&self) -> &[PublicIdentity] {
        &self.pins
    }

    /// Pinned keys that are not revoked, in order.
    pub fn active(&self) -> Vec<PublicIdentity> {
        self.pins.iter().filter(|p| !self.revoked.contains(p)).copied().collect()
    }

    /// Whether `id` is pinned and revoked.
    pub fn is_revoked(&self, id: &PublicIdentity) -> bool {
        self.revoked.contains(id)
    }

    /// Apply a revocation. `Ok(true)`: a pinned key is now revoked. `Ok(false)`: the statement is about a key this
    /// set does not pin, so it is ignored (nothing is verified). Errors: a statement about a pinned key whose
    /// signature fails, or whose signer is not in the set.
    pub fn apply(&mut self, r: &Revocation) -> Result<bool, PinError> {
        if !self.pins.contains(&r.revoked) {
            return Ok(false);
        }
        let signer = r.signer_id();
        if !self.pins.contains(&signer) {
            return Err(PinError::UntrustedSigner(signer.fingerprint()));
        }
        if !r.verify() {
            return Err(PinError::BadSignature);
        }
        self.revoked.insert(r.revoked);
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pin_set_bounds() {
        let ids: Vec<_> = (0..5).map(|_| Identity::generate().public()).collect();
        let mut s = PinSet::new(ids[0]);
        assert!(matches!(s.clone().with_backup(ids[0]), Err(PinError::Duplicate(_))));
        for id in &ids[1..4] {
            s = s.with_backup(*id).unwrap();
        }
        assert_eq!(s.with_backup(ids[4]).err(), Some(PinError::TooMany));
    }

    #[test]
    fn text_round_trip_and_strict_parse() {
        let k = Identity::generate();
        let r = Revocation::sign(&k, k.public(), RevocationReason::Compromised, 1_800_000_000);
        let t = r.to_text();
        let back = Revocation::from_text(&t).unwrap();
        assert_eq!(back, r);
        assert!(back.verify());
        assert!(Revocation::from_text(&t.replace("reason=compromised", "reason=lost")).is_err());
        assert!(Revocation::from_text(&t.replace("issued=1800000000", "issued=-1")).is_err());
        assert!(Revocation::from_text(&format!("{t}extra\n")).is_err());
        assert!(Revocation::from_text(&t.replacen("pathguard-revocation-v1", "x", 1)).is_err());
    }

    #[test]
    fn self_signed_and_backup_signed_revocations() {
        let (a, b) = (Identity::generate(), Identity::generate());
        let mut s = PinSet::new(a.public()).with_backup(b.public()).unwrap();
        // Backup revokes the lost primary.
        assert_eq!(s.apply(&Revocation::sign(&b, a.public(), RevocationReason::Superseded, 1)), Ok(true));
        assert_eq!(s.active(), vec![b.public()]);
        // Self-signed revocation of the backup.
        assert_eq!(s.apply(&Revocation::sign(&b, b.public(), RevocationReason::Compromised, 2)), Ok(true));
        assert!(s.active().is_empty());
    }

    #[test]
    fn untrusted_forged_and_unrelated_statements() {
        let (a, b, x) = (Identity::generate(), Identity::generate(), Identity::generate());
        let mut s = PinSet::new(a.public()).with_backup(b.public()).unwrap();
        let outsider = Revocation::sign(&x, a.public(), RevocationReason::Compromised, 1);
        assert!(matches!(s.apply(&outsider), Err(PinError::UntrustedSigner(_))));
        let mut forged = Revocation::sign(&a, a.public(), RevocationReason::Compromised, 1);
        forged.issued += 1;
        assert_eq!(s.apply(&forged), Err(PinError::BadSignature));
        let mut retarget = Revocation::sign(&a, a.public(), RevocationReason::Compromised, 1);
        retarget.revoked = b.public();
        assert_eq!(s.apply(&retarget), Err(PinError::BadSignature));
        assert_eq!(s.apply(&Revocation::sign(&x, x.public(), RevocationReason::Unspecified, 1)), Ok(false));
        assert_eq!(s.active().len(), 2);
    }
}
