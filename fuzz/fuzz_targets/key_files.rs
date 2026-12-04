#![no_main]
use libfuzzer_sys::fuzz_target;
use pathguard::crypto::PublicIdentity;
use pathguard::identity_file;
use pathguard::pinning::{PinSet, Revocation};

// Key management parsers (identity file, revocation file, allow-list file) on arbitrary text must not panic.
// The identity file is parsed without a passphrase, so no Argon2id work runs: an encrypted file stops at
// "passphrase needed", after its parameters were range-checked by `params_of`.
fuzz_target!(|text: &str| {
    let _ = identity_file::params_of(text);
    let _ = identity_file::load(text, None);
    let _ = pathguard::allowlist::parse(text);
    if let Ok(r) = Revocation::from_text(text) {
        assert_eq!(Revocation::from_text(&r.to_text()).unwrap(), r);
        let mut pins = PinSet::new(r.revoked).with_backup(PublicIdentity([0; 32])).unwrap();
        // The signature is almost never valid; applying it must refuse cleanly.
        let _ = pins.apply(&r);
    }
});
