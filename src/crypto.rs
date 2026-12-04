//! Cryptographic building blocks.
//!
//! Only well-reviewed primitives from the RustCrypto and dalek projects are
//! used: Ed25519 signatures, X25519 key agreement, HKDF-SHA256, HMAC-SHA256
//! and ChaCha20-Poly1305, plus ML-KEM-768 (FIPS 203) from libcrux for the
//! hybrid key agreement and ML-DSA-65 (FIPS 204) from RustCrypto for the
//! hybrid identity signatures of protocol version 2. No custom primitives are
//! implemented here.

use crate::error::{Error, Result};
use crate::util;
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use hkdf::Hkdf;
use hmac::{Hmac, Mac};
use libcrux_ml_kem::mlkem768;
use ml_dsa::{Keypair as _, MlDsa65};
use rand::rngs::SysRng;
use sha2::{Digest, Sha256};
use x25519_dalek::{EphemeralSecret, PublicKey};
use zeroize::{Zeroize, ZeroizeOnDrop};

type HmacSha256 = Hmac<Sha256>;

/// Ed25519 public key length.
pub const ED_PK_LEN: usize = 32;
/// Ed25519 signature length.
pub const ED_SIG_LEN: usize = 64;
/// ML-DSA-65 public key length (FIPS 204).
pub const DSA_PK_LEN: usize = 1952;
/// ML-DSA-65 signature length (FIPS 204).
pub const DSA_SIG_LEN: usize = 3309;
/// Hybrid public key on the wire: Ed25519 key, then ML-DSA-65 key.
pub const PUBLIC_KEYS_LEN: usize = ED_PK_LEN + DSA_PK_LEN;
/// Hybrid signature on the wire: Ed25519 signature, then ML-DSA-65 signature.
pub const HYBRID_SIG_LEN: usize = ED_SIG_LEN + DSA_SIG_LEN;
/// Identity seed: Ed25519 seed, then ML-DSA-65 seed `xi`.
pub const IDENTITY_SEED_LEN: usize = 64;

/// FIPS 204 context string for every PathGuard ML-DSA signature (domain separation).
const DSA_CONTEXT: &[u8] = b"pathguard/v2";

/// A hybrid signature, `Ed25519 || ML-DSA-65`. Both halves must verify.
pub type HybridSig = Box<[u8; HYBRID_SIG_LEN]>;

/// Long-term hybrid identity (private): an Ed25519 key and an ML-DSA-65 key.
pub struct Identity {
    signing: SigningKey,
    pq: Box<ml_dsa::SigningKey<MlDsa65>>,
    pq_seed: [u8; 32],
}

impl Drop for Identity {
    fn drop(&mut self) {
        self.pq_seed.zeroize();
    }
}

impl Identity {
    /// Generate a fresh identity from the OS CSPRNG.
    pub fn generate() -> Self {
        Self::from_seed(util::random::<IDENTITY_SEED_LEN>())
    }
    /// Rebuild an identity from its 64-byte seed (Ed25519 seed, then ML-DSA seed).
    pub fn from_seed(seed: [u8; IDENTITY_SEED_LEN]) -> Self {
        let mut ed = [0u8; 32];
        let mut pq_seed = [0u8; 32];
        ed.copy_from_slice(&seed[..32]);
        pq_seed.copy_from_slice(&seed[32..]);
        let pq = Box::new(ml_dsa::SigningKey::<MlDsa65>::from_seed(&pq_seed.into()));
        let id = Self { signing: SigningKey::from_bytes(&ed), pq, pq_seed };
        ed.zeroize();
        id
    }
    /// The 64-byte seed. Treat as secret.
    pub fn seed_bytes(&self) -> [u8; IDENTITY_SEED_LEN] {
        let mut s = [0u8; IDENTITY_SEED_LEN];
        s[..32].copy_from_slice(&self.signing.to_bytes());
        s[32..].copy_from_slice(&self.pq_seed);
        s
    }
    /// Both public keys.
    pub fn public_keys(&self) -> PublicKeys {
        let mut dsa = Box::new([0u8; DSA_PK_LEN]);
        dsa.copy_from_slice(&self.pq.verifying_key().encode());
        PublicKeys { ed: self.signing.verifying_key().to_bytes(), dsa }
    }
    /// The identity id that peers pin and allow-list: a hash of both public keys.
    pub fn public(&self) -> PublicIdentity {
        self.public_keys().id()
    }
    /// Sign with both keys. The ML-DSA half is hedged (fresh randomness, FIPS 204 Algorithm 2).
    pub fn sign(&self, msg: &[u8]) -> HybridSig {
        let mut out = Box::new([0u8; HYBRID_SIG_LEN]);
        out[..ED_SIG_LEN].copy_from_slice(&self.signing.sign(msg).to_bytes());
        let sig = self
            .pq
            .expanded_key()
            .sign_randomized(msg, DSA_CONTEXT, &mut SysRng)
            .expect("ML-DSA signing with a short context and OS randomness cannot fail");
        out[ED_SIG_LEN..].copy_from_slice(&sig.encode());
        out
    }
}

/// Both public keys of an identity, as carried in hellos and acks.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PublicKeys {
    /// Ed25519 public key.
    pub ed: [u8; ED_PK_LEN],
    /// ML-DSA-65 public key.
    pub dsa: Box<[u8; DSA_PK_LEN]>,
}

impl PublicKeys {
    /// Wire form: Ed25519 key, then ML-DSA key.
    pub fn to_bytes(&self) -> Box<[u8; PUBLIC_KEYS_LEN]> {
        let mut out = Box::new([0u8; PUBLIC_KEYS_LEN]);
        out[..ED_PK_LEN].copy_from_slice(&self.ed);
        out[ED_PK_LEN..].copy_from_slice(&self.dsa[..]);
        out
    }
    /// Parse the wire form.
    pub fn from_bytes(b: &[u8; PUBLIC_KEYS_LEN]) -> Self {
        let mut ed = [0u8; ED_PK_LEN];
        ed.copy_from_slice(&b[..ED_PK_LEN]);
        let mut dsa = Box::new([0u8; DSA_PK_LEN]);
        dsa.copy_from_slice(&b[ED_PK_LEN..]);
        Self { ed, dsa }
    }
    /// The identity id: SHA-256 over a label and both keys. Pinning the id pins both halves, so a
    /// peer cannot be downgraded to one algorithm by swapping the other key.
    pub fn id(&self) -> PublicIdentity {
        PublicIdentity(sha256(&[b"pathguard/identity/v2", &self.ed, &self.dsa[..]]))
    }
    /// Verify a hybrid signature. Both halves must verify. Ed25519 (strict) is checked first, so a
    /// forger without the Ed25519 key never makes the verifier do the more expensive ML-DSA work.
    pub fn verify(&self, msg: &[u8], sig: &[u8; HYBRID_SIG_LEN]) -> bool {
        let Ok(vk) = VerifyingKey::from_bytes(&self.ed) else {
            return false;
        };
        let mut ed_sig = [0u8; ED_SIG_LEN];
        ed_sig.copy_from_slice(&sig[..ED_SIG_LEN]);
        if vk.verify_strict(msg, &Signature::from_bytes(&ed_sig)).is_err() {
            return false;
        }
        dsa_verify(&self.dsa[..], msg, DSA_CONTEXT, &sig[ED_SIG_LEN..])
    }
}

/// Verify one ML-DSA-65 signature with a context string. Wrong lengths and undecodable signatures
/// are rejected. Public for known-answer tests.
pub fn dsa_verify(pk: &[u8], msg: &[u8], ctx: &[u8], sig: &[u8]) -> bool {
    let (Ok(pk), Ok(sig)) =
        (<&ml_dsa::EncodedVerifyingKey<MlDsa65>>::try_from(pk), <&ml_dsa::EncodedSignature<MlDsa65>>::try_from(sig))
    else {
        return false;
    };
    let Some(sig) = ml_dsa::Signature::<MlDsa65>::decode(sig) else {
        return false;
    };
    ml_dsa::VerifyingKey::<MlDsa65>::decode(pk).verify_with_context(msg, ctx, &sig)
}

/// ML-DSA-65 public key from a 32-byte seed `xi` (known-answer tests only).
pub fn dsa_public_from_seed(xi: [u8; 32]) -> Vec<u8> {
    ml_dsa::SigningKey::<MlDsa65>::from_seed(&xi.into()).verifying_key().encode().to_vec()
}

/// Identity id that receivers are pinned to and senders are allow-listed by: SHA-256 of both
/// public keys (see [`PublicKeys::id`]).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PublicIdentity(pub [u8; 32]);

impl PublicIdentity {
    /// Hex form of the id.
    pub fn to_hex(&self) -> String {
        util::hex(&self.0)
    }
    /// Parse from hex.
    pub fn from_hex(s: &str) -> Option<Self> {
        util::from_hex::<32>(s).map(Self)
    }
    /// Short fingerprint for display (first 8 bytes of SHA-256).
    pub fn fingerprint(&self) -> String {
        util::hex(&sha256(&[&self.0])[..8])
    }
}

/// One-shot X25519 key pair.
pub struct Ephemeral {
    secret: EphemeralSecret,
    /// Public key to send to the peer.
    pub public: [u8; 32],
}

impl Ephemeral {
    /// Generate a fresh key pair.
    pub fn generate() -> Self {
        let secret = EphemeralSecret::random_from_rng(&mut rand::rand_core::UnwrapErr(SysRng));
        let public = PublicKey::from(&secret).to_bytes();
        Self { secret, public }
    }
    /// Complete the key agreement. Rejects non-contributory (low-order) peer keys.
    pub fn agree(self, peer: &[u8; 32]) -> Result<[u8; 32]> {
        let shared = self.secret.diffie_hellman(&PublicKey::from(*peer));
        if !shared.was_contributory() {
            return Err(Error::Crypto("non-contributory key agreement"));
        }
        Ok(shared.to_bytes())
    }
}

/// ML-KEM-768 encapsulation key length (FIPS 203).
pub const KEM_EK_LEN: usize = 1184;
/// ML-KEM-768 ciphertext length (FIPS 203).
pub const KEM_CT_LEN: usize = 1088;
/// ML-KEM shared secret length.
pub const KEM_SS_LEN: usize = 32;

/// One-shot ML-KEM-768 key pair. The decapsulation key never leaves this value.
pub struct KemEphemeral {
    pair: mlkem768::MlKem768KeyPair,
}

impl KemEphemeral {
    /// Generate a fresh key pair from the OS CSPRNG.
    pub fn generate() -> Self {
        Self::from_seed(util::random::<64>())
    }
    /// Deterministic key generation from the FIPS 203 seed `d || z` (known-answer tests only).
    pub fn from_seed(seed: [u8; 64]) -> Self {
        Self { pair: mlkem768::generate_key_pair(seed) }
    }
    /// Encapsulation key to send to the peer.
    pub fn public(&self) -> [u8; KEM_EK_LEN] {
        *self.pair.public_key().as_slice()
    }
    /// Decapsulation key bytes (known-answer tests only).
    pub fn private_bytes(&self) -> [u8; 2400] {
        *self.pair.private_key().as_slice()
    }
    /// Recover the shared secret. ML-KEM uses implicit rejection: a modified ciphertext yields an
    /// unrelated secret rather than an error, so a tampered exchange shows up as a key mismatch.
    pub fn decapsulate(self, ct: &[u8; KEM_CT_LEN]) -> [u8; KEM_SS_LEN] {
        mlkem768::decapsulate(self.pair.private_key(), &mlkem768::MlKem768Ciphertext::from(ct))
    }
}

/// Decapsulate with raw key bytes (known-answer tests only).
pub fn kem_decapsulate_raw(dk: &[u8; 2400], ct: &[u8; KEM_CT_LEN]) -> [u8; KEM_SS_LEN] {
    mlkem768::decapsulate(&mlkem768::MlKem768PrivateKey::from(dk), &mlkem768::MlKem768Ciphertext::from(ct))
}

/// Check an encapsulation key as FIPS 203 requires before use (modulus check).
pub fn kem_validate(ek: &[u8; KEM_EK_LEN]) -> bool {
    mlkem768::validate_public_key(&mlkem768::MlKem768PublicKey::from(ek))
}

/// Encapsulate to a peer's key with fresh randomness. Rejects keys that fail the FIPS 203 check.
pub fn kem_encapsulate(ek: &[u8; KEM_EK_LEN]) -> Result<([u8; KEM_CT_LEN], [u8; KEM_SS_LEN])> {
    kem_encapsulate_with(ek, util::random::<32>())
}

/// Encapsulate with given randomness `m` (known-answer tests only).
pub fn kem_encapsulate_with(ek: &[u8; KEM_EK_LEN], m: [u8; 32]) -> Result<([u8; KEM_CT_LEN], [u8; KEM_SS_LEN])> {
    let pk = mlkem768::MlKem768PublicKey::from(ek);
    if !mlkem768::validate_public_key(&pk) {
        return Err(Error::Crypto("invalid ML-KEM encapsulation key"));
    }
    let (ct, ss) = mlkem768::encapsulate(&pk, m);
    Ok((*ct.as_slice(), ss))
}

/// Independent keys derived for one session. Zeroized on drop.
#[derive(Zeroize, ZeroizeOnDrop)]
pub struct SessionKeys {
    /// AEAD key for the real payload.
    pub payload: [u8; 32],
    /// MAC key for probes, replies, acks and close messages.
    pub probe: [u8; 32],
    /// AEAD key for payload-like decoys. Never reused for real data.
    pub decoy: [u8; 32],
    /// MAC key for deriving canary tokens.
    pub canary: [u8; 32],
}

/// Derive session keys from the key-agreement secret and the handshake transcript hash.
///
/// Version 1: `shared` is the X25519 output. Version 2: `shared` is `X25519 output || ML-KEM secret`
/// (concatenation, as in the TLS hybrid design); the transcript binds both ephemeral X25519 keys, the
/// ML-KEM encapsulation key and the ciphertext, so the result stays secret while either secret does.
pub fn derive_session_keys(shared: &[u8], transcript: &[u8; 32]) -> SessionKeys {
    let hk = Hkdf::<Sha256>::new(Some(transcript), shared);
    let mut k = SessionKeys { payload: [0; 32], probe: [0; 32], decoy: [0; 32], canary: [0; 32] };
    hk.expand(b"pathguard/v1/payload", &mut k.payload).expect("32 bytes is a valid HKDF output length");
    hk.expand(b"pathguard/v1/probe", &mut k.probe).expect("32 bytes is a valid HKDF output length");
    hk.expand(b"pathguard/v1/decoy", &mut k.decoy).expect("32 bytes is a valid HKDF output length");
    hk.expand(b"pathguard/v1/canary", &mut k.canary).expect("32 bytes is a valid HKDF output length");
    k
}

/// SHA-256 over length-prefixed parts.
pub fn sha256(parts: &[&[u8]]) -> [u8; 32] {
    let mut h = Sha256::new();
    for p in parts {
        h.update((p.len() as u32).to_be_bytes());
        h.update(p);
    }
    h.finalize().into()
}

/// HMAC-SHA256 over length-prefixed parts (no ambiguity between part boundaries).
pub fn mac(key: &[u8; 32], parts: &[&[u8]]) -> [u8; 32] {
    let mut m = <HmacSha256 as KeyInit>::new_from_slice(key).expect("HMAC accepts any key length");
    for p in parts {
        m.update(&(p.len() as u32).to_be_bytes());
        m.update(p);
    }
    m.finalize().into_bytes().into()
}

/// Constant-time MAC verification.
pub fn mac_verify(key: &[u8; 32], parts: &[&[u8]], tag: &[u8; 32]) -> bool {
    util::ct_eq(&mac(key, parts), tag)
}

/// 96-bit nonce from a sequence number. Safe because each key is used with a
/// strictly increasing sequence (payload) or a unique probe id (decoys).
pub fn seq_nonce(seq: u64) -> [u8; 12] {
    let mut n = [0u8; 12];
    n[4..].copy_from_slice(&seq.to_be_bytes());
    n
}

/// ChaCha20-Poly1305 encrypt.
pub fn seal(key: &[u8; 32], nonce: &[u8; 12], aad: &[u8], plaintext: &[u8]) -> Result<Vec<u8>> {
    ChaCha20Poly1305::new(&Key::from(*key))
        .encrypt(&Nonce::from(*nonce), Payload { msg: plaintext, aad })
        .map_err(|_| Error::Crypto("encryption failed"))
}

/// ChaCha20-Poly1305 decrypt.
pub fn open(key: &[u8; 32], nonce: &[u8; 12], aad: &[u8], ciphertext: &[u8]) -> Result<Vec<u8>> {
    ChaCha20Poly1305::new(&Key::from(*key))
        .decrypt(&Nonce::from(*nonce), Payload { msg: ciphertext, aad })
        .map_err(|_| Error::Auth("decryption failed"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_verify() {
        let id = Identity::generate();
        let sig = id.sign(b"msg");
        assert!(id.public_keys().verify(b"msg", &sig));
        assert!(!id.public_keys().verify(b"other", &sig));
        let other = Identity::generate();
        assert!(!other.public_keys().verify(b"msg", &sig));
    }

    #[test]
    fn both_halves_must_verify() {
        let id = Identity::generate();
        let pk = id.public_keys();
        let good = id.sign(b"msg");
        let mut bad_ed = good.clone();
        bad_ed[3] ^= 1;
        assert!(!pk.verify(b"msg", &bad_ed));
        let mut bad_dsa = good.clone();
        bad_dsa[ED_SIG_LEN + 100] ^= 1;
        assert!(!pk.verify(b"msg", &bad_dsa));
        // Mixing halves from two identities fails even if each half is valid for its own key.
        let other = Identity::generate();
        let o = other.sign(b"msg");
        let mut mixed = good.clone();
        mixed[ED_SIG_LEN..].copy_from_slice(&o[ED_SIG_LEN..]);
        assert!(!pk.verify(b"msg", &mixed));
    }

    #[test]
    fn seed_roundtrip_and_id_covers_both_keys() {
        let id = Identity::generate();
        let again = Identity::from_seed(id.seed_bytes());
        assert_eq!(id.public(), again.public());
        let mut pk = id.public_keys();
        pk.dsa[0] ^= 1;
        assert_ne!(pk.id(), id.public(), "changing the ML-DSA key changes the id");
        let mut pk = id.public_keys();
        pk.ed[0] ^= 1;
        assert_ne!(pk.id(), id.public(), "changing the Ed25519 key changes the id");
        assert_eq!(PublicKeys::from_bytes(&id.public_keys().to_bytes()), id.public_keys());
    }

    #[test]
    fn key_agreement_matches() {
        let a = Ephemeral::generate();
        let b = Ephemeral::generate();
        let (ap, bp) = (a.public, b.public);
        assert_eq!(a.agree(&bp).unwrap(), b.agree(&ap).unwrap());
    }

    #[test]
    fn rejects_low_order_point() {
        let a = Ephemeral::generate();
        assert!(a.agree(&[0u8; 32]).is_err());
    }

    #[test]
    fn aead_roundtrip_and_tamper() {
        let key = [9u8; 32];
        let n = seq_nonce(1);
        let mut ct = seal(&key, &n, b"aad", b"secret").unwrap();
        assert_eq!(open(&key, &n, b"aad", &ct).unwrap(), b"secret");
        assert!(open(&key, &n, b"other", &ct).is_err());
        ct[0] ^= 1;
        assert!(open(&key, &n, b"aad", &ct).is_err());
    }

    #[test]
    fn kem_roundtrip_and_implicit_rejection() {
        let kp = KemEphemeral::generate();
        let ek = kp.public();
        assert!(kem_validate(&ek));
        let (mut ct, ss) = kem_encapsulate(&ek).unwrap();
        ct[0] ^= 1;
        let kp2 = KemEphemeral::generate();
        assert_ne!(kp2.decapsulate(&ct), ss, "fresh key cannot decapsulate");
        ct[0] ^= 1;
        assert_eq!(kp.decapsulate(&ct), ss);
    }

    #[test]
    fn kem_rejects_out_of_range_key() {
        // Every coefficient 0xFFF is above q = 3329: fails the FIPS 203 modulus check.
        let ek = [0xFF; KEM_EK_LEN];
        assert!(!kem_validate(&ek));
        assert!(kem_encapsulate(&ek).is_err());
    }

    #[test]
    fn mac_binds_part_boundaries() {
        let k = [1u8; 32];
        assert_ne!(mac(&k, &[b"ab", b"c"]), mac(&k, &[b"a", b"bc"]));
    }
}
