//! Key management: receiver pin sets with backup keys, signed revocations, the encrypted identity file and the
//! allow-list file reloaded on SIGHUP.

use pathguard::crypto::Identity;
use pathguard::message::Message;
use pathguard::path::{Path, PathError, PathResponse};
use pathguard::pinning::{PinSet, Revocation, RevocationReason};
use pathguard::receiver::SenderPolicy;
use pathguard::sender::SendError;
use pathguard::{allowlist, Policy, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// A direct path to an in-process receiver that records the recipient of every hello.
struct Direct {
    recv: Arc<Mutex<Receiver>>,
    hellos: Arc<Mutex<Vec<[u8; 32]>>>,
    hops: Vec<String>,
}

impl Path for Direct {
    fn id(&self) -> &str {
        "direct"
    }
    fn hops(&self) -> &[String] {
        &self.hops
    }
    fn exchange(&mut self, request: &[u8]) -> Result<PathResponse, PathError> {
        if let Ok(Message::Hello { recipient, .. }) = Message::decode(request) {
            self.hellos.lock().unwrap().push(recipient);
        }
        let reply = self.recv.lock().unwrap().handle(request);
        Ok(PathResponse { replies: vec![reply], rtt: Duration::from_millis(1), connect: None })
    }
}

struct Bed {
    recv: Arc<Mutex<Receiver>>,
    hellos: Arc<Mutex<Vec<[u8; 32]>>>,
}

impl Bed {
    /// A receiver holding `key`, accepting `sender`.
    fn new(key: &Identity, sender: &Identity) -> Self {
        let mut r = Receiver::new(Identity::from_seed(key.seed_bytes()));
        r.allow_sender(sender.public());
        Self { recv: Arc::new(Mutex::new(r)), hellos: Arc::new(Mutex::new(Vec::new())) }
    }
    fn paths(&self) -> Vec<Box<dyn Path>> {
        vec![Box::new(Direct { recv: self.recv.clone(), hellos: self.hellos.clone(), hops: vec!["x".into()] })]
    }
    fn hellos(&self) -> Vec<[u8; 32]> {
        std::mem::take(&mut *self.hellos.lock().unwrap())
    }
    fn delivered(&self) -> usize {
        self.recv.lock().unwrap().take_delivered().len()
    }
}

fn sender(me: &Identity, pins: PinSet) -> Sender {
    Sender::new(Identity::from_seed(me.seed_bytes()), pins.pins()[0], Policy::baseline()).with_pins(pins)
}

#[test]
fn primary_is_used_while_the_receiver_holds_it() {
    let (me, a, b) = (Identity::generate(), Identity::generate(), Identity::generate());
    let bed = Bed::new(&a, &me);
    let s = sender(&me, PinSet::new(a.public()).with_backup(b.public()).unwrap());
    assert!(s.send(b"one", &mut bed.paths()).unwrap().delivered);
    assert_eq!(bed.hellos(), vec![a.public().0]);
    assert_eq!(bed.delivered(), 1);
}

#[test]
fn sender_moves_to_the_backup_when_the_receiver_rotated_and_remembers_it() {
    let (me, a, b) = (Identity::generate(), Identity::generate(), Identity::generate());
    let bed = Bed::new(&b, &me); // the receiver was restarted with the backup key
    let s = sender(&me, PinSet::new(a.public()).with_backup(b.public()).unwrap());
    let rep = s.send(b"one", &mut bed.paths()).unwrap();
    assert!(rep.delivered);
    assert_eq!(bed.hellos(), vec![a.public().0, b.public().0]);
    assert!(rep.audit.iter().any(|l| l.contains("backup pin")), "{:?}", rep.audit);
    // The next send starts with the key that worked.
    assert!(s.send(b"two", &mut bed.paths()).unwrap().delivered);
    assert_eq!(bed.hellos(), vec![b.public().0]);
    assert_eq!(bed.delivered(), 2);
}

#[test]
fn an_unpinned_receiver_is_never_trusted() {
    let (me, a, b, x) = (Identity::generate(), Identity::generate(), Identity::generate(), Identity::generate());
    let bed = Bed::new(&x, &me);
    let s = sender(&me, PinSet::new(a.public()).with_backup(b.public()).unwrap());
    match s.send(b"secret", &mut bed.paths()) {
        Err(SendError::Handshake(rep)) => {
            assert!(rep.audit.iter().any(|l| l.contains("every pinned receiver key was refused")), "{:?}", rep.audit)
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(bed.delivered(), 0);
}

#[test]
fn a_revoked_primary_is_skipped_even_if_the_receiver_still_holds_it() {
    let (me, a, b) = (Identity::generate(), Identity::generate(), Identity::generate());
    let mut pins = PinSet::new(a.public()).with_backup(b.public()).unwrap();
    // The primary was stolen; the operator revokes it with the backup key.
    let r =
        Revocation::from_text(&Revocation::sign(&b, a.public(), RevocationReason::Compromised, 1).to_text()).unwrap();
    assert_eq!(pins.apply(&r), Ok(true));
    let stolen = Bed::new(&a, &me); // an attacker answering with the revoked key
    let s = sender(&me, pins);
    assert!(s.send(b"secret", &mut stolen.paths()).is_err());
    let hellos = stolen.hellos();
    assert!(
        !hellos.is_empty() && hellos.iter().all(|h| *h == b.public().0),
        "no hello is ever addressed to the revoked key"
    );
    assert_eq!(stolen.delivered(), 0);
    // The real receiver, now on the backup key, gets the data.
    let real = Bed::new(&b, &me);
    assert!(s.send(b"secret", &mut real.paths()).unwrap().delivered);
}

#[test]
fn every_pin_revoked_is_a_policy_error() {
    let (me, a) = (Identity::generate(), Identity::generate());
    let mut pins = PinSet::new(a.public());
    pins.apply(&Revocation::sign(&a, a.public(), RevocationReason::Superseded, 1)).unwrap();
    let bed = Bed::new(&a, &me);
    assert!(matches!(sender(&me, pins).send(b"x", &mut bed.paths()), Err(SendError::Policy(_))));
    assert!(bed.hellos().is_empty());
}

#[test]
fn allow_list_reload_closes_sessions_of_removed_senders() {
    let (me, other) = (Identity::generate(), Identity::generate());
    let mut r = Receiver::new(Identity::generate());
    let text = format!("{}\n{} # second\n", me.public().to_hex(), other.public().to_hex());
    r.set_sender_policy(SenderPolicy::AllowList(allowlist::parse(&text).unwrap()));
    let id = r.public();
    let recv = Arc::new(Mutex::new(r));
    let bed = Bed { recv: recv.clone(), hellos: Arc::new(Mutex::new(Vec::new())) };
    assert!(
        Sender::new(Identity::from_seed(me.seed_bytes()), id, Policy::baseline())
            .send(b"x", &mut bed.paths())
            .unwrap()
            .delivered
    );
    let reloaded = allowlist::parse(&format!("{}\n", other.public().to_hex())).unwrap();
    recv.lock().unwrap().set_sender_policy(SenderPolicy::AllowList(reloaded));
    assert!(Sender::new(Identity::from_seed(me.seed_bytes()), id, Policy::baseline())
        .send(b"x", &mut bed.paths())
        .is_err());
}

// ---- command line -------------------------------------------------------------------------------------------

#[cfg(unix)]
mod cli {
    use super::*;
    use pathguard::crypto::PublicIdentity;
    use pathguard::transport::TcpPath;
    use std::io::{BufRead, BufReader};
    use std::process::{Child, Command, Stdio};
    use std::sync::mpsc;

    const BIN: &str = env!("CARGO_BIN_EXE_pathguard");

    fn dir() -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("pg-keys-{}", pathguard::util::hex(&pathguard::util::random::<6>())));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn run(args: &[&str]) -> (bool, String) {
        let o = Command::new(BIN).args(args).output().unwrap();
        (o.status.success(), format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)))
    }

    fn public_of(out: &str) -> String {
        out.lines().find_map(|l| l.strip_prefix("public identity: ")).unwrap()[..64].to_string()
    }

    #[test]
    fn encrypted_identity_and_revocation_files() {
        let d = dir();
        let p = |n: &str| d.join(n).to_str().unwrap().to_string();
        std::fs::write(p("pass"), "a long passphrase\n").unwrap();
        let (ok, out) = run(&["keygen", &p("id"), "--passphrase-file", &p("pass"), "--revocation-out", &p("rev")]);
        assert!(ok, "{out}");
        let public = public_of(&out);
        let text = std::fs::read_to_string(p("id")).unwrap();
        assert!(text.starts_with("pathguard-identity-v2 argon2id m=65536 t=3 p=4 "), "{text}");
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(p("id")).unwrap().permissions().mode() & 0o777, 0o600);
        // Wrong or missing passphrase: refused.
        std::fs::write(p("wrong"), "another passphrase\n").unwrap();
        let (ok, out) = run(&["revoke", "--identity", &p("id"), "--passphrase-file", &p("wrong"), "--out", &p("r2")]);
        assert!(!ok && out.contains("wrong passphrase"), "{out}");
        let (ok, out) = run(&["revoke", "--identity", &p("id"), "--out", &p("r2")]);
        assert!(!ok && out.contains("encrypted"), "{out}");
        // Decrypt, re-encrypt: same key.
        let (ok, out) = run(&["key-decrypt", &p("id"), &p("plain"), "--passphrase-file", &p("pass")]);
        assert!(ok && public_of(&out) == public, "{out}");
        let (ok, out) = run(&["key-encrypt", &p("plain"), &p("again"), "--passphrase-file", &p("wrong")]);
        assert!(ok && public_of(&out) == public, "{out}");
        // The revocation written at keygen verifies and revokes this key.
        let r = Revocation::from_text(&std::fs::read_to_string(p("rev")).unwrap()).unwrap();
        let mut pins = PinSet::new(PublicIdentity::from_hex(&public).unwrap());
        assert_eq!(pins.apply(&r), Ok(true));
        // `send` refuses when every pin is revoked, before any network use.
        let (ok, out) = run(&[
            "send",
            "--receiver",
            &public,
            "--revocation",
            &p("rev"),
            "--path",
            "a=127.0.0.1:9",
            "--message",
            "x",
        ]);
        assert!(!ok && out.contains("every pinned receiver key is revoked"), "{out}");
        let _ = std::fs::remove_dir_all(&d);
    }

    struct Recv {
        child: Child,
        lines: mpsc::Receiver<String>,
    }

    impl Recv {
        fn wait_for(&self, needle: &str) -> String {
            loop {
                let l = self.lines.recv_timeout(Duration::from_secs(20)).expect("receiver output");
                if l.contains(needle) {
                    return l;
                }
            }
        }
        fn hup(&self) {
            assert!(Command::new("kill").args(["-HUP", &self.child.id().to_string()]).status().unwrap().success());
        }
    }

    impl Drop for Recv {
        fn drop(&mut self) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }

    fn send_tcp(me: &Identity, receiver: PublicIdentity, addr: &str) -> bool {
        let s = Sender::new(Identity::from_seed(me.seed_bytes()), receiver, Policy::baseline());
        let mut paths: Vec<Box<dyn Path>> = vec![Box::new(TcpPath::new("a", addr, vec!["x".into()]))];
        s.send(b"hello", &mut paths).map(|r| r.delivered).unwrap_or(false)
    }

    #[test]
    fn allow_list_file_is_reloaded_on_sighup() {
        let d = dir();
        let p = |n: &str| d.join(n).to_str().unwrap().to_string();
        let (a, b) = (Identity::generate(), Identity::generate());
        let (ok, out) = run(&["keygen", &p("recv")]);
        assert!(ok, "{out}");
        let recv_id = PublicIdentity::from_hex(&public_of(&out)).unwrap();
        std::fs::write(p("allow"), format!("# senders\n{}\n", a.public().to_hex())).unwrap();
        let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        let addr = format!("127.0.0.1:{port}");
        let mut child = Command::new(BIN)
            .args(["recv", "--identity", &p("recv"), "--listen", &addr, "--allow-file", &p("allow")])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let (tx, lines) = mpsc::channel();
        let out = child.stdout.take().unwrap();
        std::thread::spawn(move || {
            for l in BufReader::new(out).lines().map_while(Result::ok) {
                if tx.send(l).is_err() {
                    break;
                }
            }
        });
        let r = Recv { child, lines };
        r.wait_for("loaded 1 senders");
        r.wait_for("listening");
        assert!(send_tcp(&a, recv_id, &addr));
        assert!(!send_tcp(&b, recv_id, &addr));
        // A broken edit keeps the current list.
        std::fs::write(p("allow"), "not a key\n").unwrap();
        r.hup();
        assert!(r.wait_for("allow-list").contains("reload failed"));
        assert!(send_tcp(&a, recv_id, &addr));
        // Replace a with b.
        std::fs::write(p("allow"), format!("{}\n", b.public().to_hex())).unwrap();
        r.hup();
        assert!(r.wait_for("allow-list").contains("1 added, 1 removed"));
        assert!(send_tcp(&b, recv_id, &addr));
        assert!(!send_tcp(&a, recv_id, &addr));
        drop(r);
        let _ = std::fs::remove_dir_all(&d);
    }
}
