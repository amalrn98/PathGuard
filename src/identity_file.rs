//! Identity files: the plain seed file and the optional passphrase-encrypted form (key management).
//!
//! Plain form (unchanged since protocol version 2, for automation): one line with the 64-byte hybrid seed in hex,
//! file mode 0600.
//!
//! Encrypted form, one line of space-separated fields:
//!
//! ```text
//! pathguard-identity-v2 argon2id m=<KiB> t=<passes> p=<lanes> salt=<32 hex> nonce=<24 hex> seed=<160 hex>
//! ```
//!
//! The key is Argon2id (RFC 9106, version 0x13) over the passphrase and the 16-byte salt, 32 bytes long. `seed` is
//! the ChaCha20-Poly1305 encryption of the 64-byte seed (80 bytes with the tag); the associated data is the line up
//! to and including `nonce=<hex>`, so the parameters cannot be changed without failing decryption. Default
//! parameters are the second recommended option of RFC 9106 (section 4): 64 MiB, 3 passes, 4 lanes. A file
//! asking for more than [`MAX_M_KIB`] or [`MAX_T`] is refused before any work, so a hostile file cannot make the
//! loader allocate without bound.

use crate::crypto::{Identity, IDENTITY_SEED_LEN};
use crate::util;
use zeroize::{Zeroize, Zeroizing};

/// First field of the encrypted form.
pub const MAGIC: &str = "pathguard-identity-v2";
/// Default Argon2id memory in KiB (64 MiB, RFC 9106 section 4).
pub const DEFAULT_M_KIB: u32 = 64 * 1024;
/// Default Argon2id passes.
pub const DEFAULT_T: u32 = 3;
/// Default Argon2id lanes.
pub const DEFAULT_P: u32 = 4;
/// Largest memory a file may ask for (1 GiB).
pub const MAX_M_KIB: u32 = 1024 * 1024;
/// Smallest memory a file may ask for (8 MiB); below this the passphrase is cheap to guess.
pub const MIN_M_KIB: u32 = 8 * 1024;
/// Most passes a file may ask for.
pub const MAX_T: u32 = 16;
/// Most lanes a file may ask for.
pub const MAX_P: u32 = 16;
/// Largest passphrase accepted, in bytes.
pub const MAX_PASSPHRASE: usize = 1024;

/// Argon2id cost parameters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KdfParams {
    /// Memory in KiB.
    pub m_kib: u32,
    /// Passes.
    pub t: u32,
    /// Lanes.
    pub p: u32,
}

impl Default for KdfParams {
    fn default() -> Self {
        Self { m_kib: DEFAULT_M_KIB, t: DEFAULT_T, p: DEFAULT_P }
    }
}

impl KdfParams {
    fn check(&self) -> Result<(), IdentityFileError> {
        let ok = (MIN_M_KIB..=MAX_M_KIB).contains(&self.m_kib)
            && (1..=MAX_T).contains(&self.t)
            && (1..=MAX_P).contains(&self.p)
            && self.m_kib >= 8 * self.p;
        if ok {
            Ok(())
        } else {
            Err(IdentityFileError::Format("Argon2id parameters out of range"))
        }
    }
}

/// Why an identity file could not be read or written.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum IdentityFileError {
    /// The file is not in a form this build reads.
    #[error("identity file: {0}")]
    Format(&'static str),
    /// The file is encrypted and no passphrase was given.
    #[error("identity file is encrypted: give the passphrase (--passphrase-file FILE)")]
    PassphraseNeeded,
    /// A passphrase was given for a plain file.
    #[error("identity file is not encrypted, but a passphrase was given")]
    NotEncrypted,
    /// Wrong passphrase, or the file was changed.
    #[error("identity file: wrong passphrase, or the file was altered")]
    Decrypt,
    /// The passphrase is empty or too long.
    #[error("passphrase must be 1 to {MAX_PASSPHRASE} bytes")]
    BadPassphrase,
}

/// Whether `text` is the encrypted form.
pub fn is_encrypted(text: &str) -> bool {
    text.trim_start().starts_with(MAGIC)
}

/// The plain form: the seed in hex and a newline.
pub fn to_plain(id: &Identity) -> Zeroizing<String> {
    let seed = Zeroizing::new(id.seed_bytes());
    Zeroizing::new(format!("{}\n", util::hex(&seed[..])))
}

/// Read a passphrase from file contents: one trailing line ending is removed, nothing else.
pub fn passphrase_from_file_bytes(mut bytes: Vec<u8>) -> Result<Zeroizing<Vec<u8>>, IdentityFileError> {
    if bytes.ends_with(b"\n") {
        bytes.pop();
        if bytes.ends_with(b"\r") {
            bytes.pop();
        }
    }
    let bytes = Zeroizing::new(bytes);
    if bytes.is_empty() || bytes.len() > MAX_PASSPHRASE {
        return Err(IdentityFileError::BadPassphrase);
    }
    Ok(bytes)
}

fn derive(passphrase: &[u8], salt: &[u8; 16], p: KdfParams) -> Result<Zeroizing<[u8; 32]>, IdentityFileError> {
    p.check()?;
    if passphrase.is_empty() || passphrase.len() > MAX_PASSPHRASE {
        return Err(IdentityFileError::BadPassphrase);
    }
    let params = argon2::Params::new(p.m_kib, p.t, p.p, Some(32))
        .map_err(|_| IdentityFileError::Format("Argon2id parameters out of range"))?;
    let a = argon2::Argon2::new(argon2::Algorithm::Argon2id, argon2::Version::V0x13, params);
    let mut key = Zeroizing::new([0u8; 32]);
    a.hash_password_into(passphrase, salt, &mut key[..]).map_err(|_| IdentityFileError::Format("Argon2id failed"))?;
    Ok(key)
}

fn header(p: KdfParams, salt: &[u8; 16], nonce: &[u8; 12]) -> String {
    format!("{MAGIC} argon2id m={} t={} p={} salt={} nonce={}", p.m_kib, p.t, p.p, util::hex(salt), util::hex(nonce))
}

/// The encrypted form of `id` under `passphrase`, with a fresh salt and nonce.
pub fn encrypt(id: &Identity, passphrase: &[u8], params: KdfParams) -> Result<String, IdentityFileError> {
    let salt = util::random::<16>();
    let nonce = util::random::<12>();
    let key = derive(passphrase, &salt, params)?;
    let head = header(params, &salt, &nonce);
    let seed = Zeroizing::new(id.seed_bytes());
    let ct = crate::crypto::seal(&key, &nonce, head.as_bytes(), &seed[..])
        .map_err(|_| IdentityFileError::Format("encryption failed"))?;
    Ok(format!("{head} seed={}\n", util::hex(&ct)))
}

fn field<'a>(parts: &mut impl Iterator<Item = &'a str>, name: &str) -> Result<&'a str, IdentityFileError> {
    parts
        .next()
        .and_then(|f| f.strip_prefix(name))
        .and_then(|f| f.strip_prefix('='))
        .ok_or(IdentityFileError::Format("encrypted identity line is malformed"))
}

fn num(s: &str) -> Result<u32, IdentityFileError> {
    if s.is_empty() || s.len() > 10 || !s.bytes().all(|b| b.is_ascii_digit()) {
        return Err(IdentityFileError::Format("encrypted identity line is malformed"));
    }
    s.parse().map_err(|_| IdentityFileError::Format("encrypted identity line is malformed"))
}

/// The parameters of an encrypted identity file, without deriving anything.
pub fn params_of(text: &str) -> Result<KdfParams, IdentityFileError> {
    let line = single_line(text)?;
    let mut parts = line.split(' ');
    if parts.next() != Some(MAGIC) || parts.next() != Some("argon2id") {
        return Err(IdentityFileError::Format("not an encrypted identity file"));
    }
    let p = KdfParams {
        m_kib: num(field(&mut parts, "m")?)?,
        t: num(field(&mut parts, "t")?)?,
        p: num(field(&mut parts, "p")?)?,
    };
    p.check()?;
    Ok(p)
}

fn single_line(text: &str) -> Result<&str, IdentityFileError> {
    let line = text.strip_suffix('\n').unwrap_or(text);
    let line = line.strip_suffix('\r').unwrap_or(line);
    if line.contains(['\n', '\r']) || line.len() > 1024 {
        return Err(IdentityFileError::Format("identity file must be one line"));
    }
    Ok(line)
}

fn decrypt(text: &str, passphrase: &[u8]) -> Result<Identity, IdentityFileError> {
    let line = single_line(text)?;
    let params = params_of(line)?;
    let mut parts = line.split(' ').skip(5);
    let salt = util::from_hex::<16>(field(&mut parts, "salt")?).ok_or(IdentityFileError::Format("bad salt"))?;
    let nonce = util::from_hex::<12>(field(&mut parts, "nonce")?).ok_or(IdentityFileError::Format("bad nonce"))?;
    let ct = util::from_hex::<{ IDENTITY_SEED_LEN + 16 }>(field(&mut parts, "seed")?)
        .ok_or(IdentityFileError::Format("bad sealed seed"))?;
    if parts.next().is_some() {
        return Err(IdentityFileError::Format("encrypted identity line is malformed"));
    }
    let head = header(params, &salt, &nonce);
    if !line.starts_with(&head) {
        // Same values, different spelling (for example leading zeros): refuse, the header is authenticated as text.
        return Err(IdentityFileError::Format("encrypted identity line is not in canonical form"));
    }
    let key = derive(passphrase, &salt, params)?;
    let mut seed = crate::crypto::open(&key, &nonce, head.as_bytes(), &ct).map_err(|_| IdentityFileError::Decrypt)?;
    let mut arr = Zeroizing::new([0u8; IDENTITY_SEED_LEN]);
    if seed.len() != IDENTITY_SEED_LEN {
        seed.zeroize();
        return Err(IdentityFileError::Decrypt);
    }
    arr.copy_from_slice(&seed);
    seed.zeroize();
    Ok(Identity::from_seed(*arr))
}

/// Load an identity from file contents. Encrypted files need `passphrase`; plain files must not get one, so a
/// passphrase never silently does nothing.
pub fn load(text: &str, passphrase: Option<&[u8]>) -> Result<Identity, IdentityFileError> {
    if is_encrypted(text) {
        return match passphrase {
            Some(p) => decrypt(text.trim_start(), p),
            None => Err(IdentityFileError::PassphraseNeeded),
        };
    }
    if passphrase.is_some() {
        return Err(IdentityFileError::NotEncrypted);
    }
    let t = text.trim();
    if t.len() == 64 {
        return Err(IdentityFileError::Format(
            "Ed25519-only identity from before protocol version 2; create a hybrid one with `pathguard keygen`",
        ));
    }
    let seed = Zeroizing::new(
        util::from_hex::<IDENTITY_SEED_LEN>(t)
            .ok_or(IdentityFileError::Format("identity file must contain 128 hex characters (hybrid seed)"))?,
    );
    Ok(Identity::from_seed(*seed))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FAST: KdfParams = KdfParams { m_kib: MIN_M_KIB, t: 1, p: 1 };

    #[test]
    fn plain_round_trip_and_refusals() {
        let id = Identity::generate();
        let text = to_plain(&id);
        assert_eq!(load(&text, None).unwrap().public(), id.public());
        assert_eq!(load(&text, Some(b"x")).err(), Some(IdentityFileError::NotEncrypted));
        assert!(load(&"ab".repeat(32), None).is_err());
        assert!(load("zz", None).is_err());
    }

    #[test]
    fn encrypted_round_trip() {
        let id = Identity::generate();
        let text = encrypt(&id, b"correct horse", FAST).unwrap();
        assert!(is_encrypted(&text));
        assert!(!text.contains(&util::hex(&id.seed_bytes())));
        assert_eq!(params_of(&text).unwrap(), FAST);
        assert_eq!(load(&text, Some(b"correct horse")).unwrap().public(), id.public());
        assert_eq!(load(&text, Some(b"wrong horse")).err(), Some(IdentityFileError::Decrypt));
        assert_eq!(load(&text, None).err(), Some(IdentityFileError::PassphraseNeeded));
    }

    #[test]
    fn header_is_authenticated() {
        let id = Identity::generate();
        let text = encrypt(&id, b"pw", FAST).unwrap();
        // Raise t: a valid value, but the header is in the associated data.
        let changed = text.replace(" t=1 ", " t=2 ");
        assert_eq!(load(&changed, Some(b"pw")).err(), Some(IdentityFileError::Decrypt));
        let padded = text.replace(" t=1 ", " t=01 ");
        assert!(matches!(load(&padded, Some(b"pw")), Err(IdentityFileError::Format(_))));
    }

    #[test]
    fn hostile_parameters_are_refused_before_work() {
        let id = Identity::generate();
        let text = encrypt(&id, b"pw", FAST).unwrap();
        for (from, to) in [
            (" m=8192 ", " m=4294967295 "),
            (" m=8192 ", " m=1024 "),
            (" t=1 ", " t=0 "),
            (" t=1 ", " t=1000 "),
            (" p=1 ", " p=99 "),
        ] {
            let bad = text.replace(from, to);
            assert!(matches!(load(&bad, Some(b"pw")), Err(IdentityFileError::Format(_))), "{to}");
        }
        assert!(matches!(load(&format!("{text}{text}"), Some(b"pw")), Err(IdentityFileError::Format(_))));
    }

    #[test]
    fn passphrase_file_handling() {
        assert_eq!(&passphrase_from_file_bytes(b"abc\n".to_vec()).unwrap()[..], b"abc");
        assert_eq!(&passphrase_from_file_bytes(b"abc\r\n".to_vec()).unwrap()[..], b"abc");
        assert_eq!(&passphrase_from_file_bytes(b" abc \n\n".to_vec()).unwrap()[..], b" abc \n");
        assert!(passphrase_from_file_bytes(b"\n".to_vec()).is_err());
        assert!(passphrase_from_file_bytes(vec![b'a'; MAX_PASSPHRASE + 1]).is_err());
    }
}
