<div align="center">

# PathGuard

**Verify the path. Then release the payload.**

An experimental, open-source, decoy-assisted and authenticated data transmission protocol, written in Rust.

[![CI](https://github.com/amalrn98/PathGuard/actions/workflows/ci.yml/badge.svg)](https://github.com/amalrn98/PathGuard/actions/workflows/ci.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)
![Status: beta](https://img.shields.io/badge/status-beta-yellow)
![Rust 1.97+](https://img.shields.io/badge/rust-1.97%2B-informational)

</div>

> **Beta. Not audited. Do not use it to protect real secrets.** What that label means, and what would change it, is in [Status and maturity](#status-and-maturity).
> The cryptographic guarantees come from standard primitives (hybrid Ed25519 + ML-DSA-65 identities, hybrid X25519 + ML-KEM-768 key agreement, HKDF, ChaCha20-Poly1305). The decoy, canary and multi-path layers add detection signals and have **not** been shown to add real-world security. Measuring whether they do is the point of this project. See [Limitations](#limitations).

## The idea

Normal secure transports encrypt data and authenticate the peer, then send. They do not look at what the network is doing around the connection. PathGuard adds a verification phase **before** the payload leaves the sender:

1. Authenticate the receiver with a signed handshake pinned to its public identity.
2. Send probes (plain probes, bait that looks like credentials, payload-shaped encrypted decoys) over one or several paths.
3. Check the answers: MACs, duplicates, odd timing, canary touches, path diversity. Only security findings (alerts) can block release; loss, delay and other path-quality notes are reported but never block.
4. Release the encrypted payload only if a configurable policy is satisfied. Otherwise withhold it, discard the keys, and retry with a fresh handshake, starting from another path.

```mermaid
flowchart TD
    H["Handshake<br/>receiver key pinned"] --> P["Probe each path<br/>policy picks probes and decoys"]
    P --> A["Security alerts<br/>tampering, forgery, replay, canary"]
    P -.-> Q["Path-quality notes<br/>loss, delay, busy, TransportSplit<br/>reported, never block"]
    A --> D{Policy met?}
    D -->|yes| R["Release encrypted payload"]
    R --> K["Receiver decrypts and acknowledges"]
    D -->|no| W["Withhold, discard keys"]
    W -->|"retry on next path (default 2)"| H
```

## The five mechanisms

Every mechanism is optional and switchable in a [policy file](policies/).

| | Mechanism | What it does | Evidence strength |
|---|---|---|---|
| A | Active-tampering detection (config key `interception_detection`) | Authenticated probes; flags bad MACs, rejected probes, duplicate replies, timing outliers | Detects relays that modify, replay, forge or duplicate. Does not detect a relay that only forwards: timing cannot see a forwarder adding under about 1 ms at practical probe counts (`docs/research/03-rtt-study.md`). A relay that terminates TCP can be reported as a `TransportSplit` note (off by default, on in `paranoid`) |
| B | Active decoy attraction | Plaintext bait with canary tokens, watched through a honeypot | Only fires if an attacker takes the bait |
| C | Multi-path verification | Probes several paths; requires N verified paths with enough hop diversity | Diversity is computed from the hops you declare, not measured |
| D | Payload-like decoys | Encrypted decoys of a configurable size, keyed independently of the payload | Hide decoy content only: their probe tag and fixed size tell them apart from the payload ([TRAFFIC_ANALYSIS.md](docs/TRAFFIC_ANALYSIS.md)) |
| E | Canary session invalidation | A canary trigger withholds the payload and kills the session | Indicator of exposure, not proof of interception |

## Try it

You need Rust 1.97 or newer.

```bash
git clone https://github.com/amalrn98/PathGuard.git
cd PathGuard
cargo run --release -- matrix
```

Result of running every built-in scenario under three policies (`baseline` is authenticated encryption with no probing):

```text
scenario                 baseline       balanced       paranoid      
--------------------------------------------------------------------
honest                   delivered      delivered      delivered     
lossy-link               delivered      delivered      delivered     
latency-spike            delivered      delivered      delivered     
mitm-all-paths           no-auth x3     no-auth x3     no-auth x3    
mitm-one-path            delivered x2*  delivered x2*  delivered x2* 
tamper-primary           unconfirmed    delivered x2*  delivered x2* 
tamper-secondary         delivered      delivered      delivered*    
tampered-hello-ack       delivered x2*  delivered x2*  delivered x2* 
forged-reply-mac         delivered      delivered x2*  delivered x2* 
replayed-reply           delivered      delivered x2*  delivered x2* 
rewritten-reply-ids      delivered      delivered x2*  delivered x2* 
payload-only-tamper      unconfirmed    unconfirmed    unconfirmed   
duplicate-replies        delivered      delivered x2*  delivered x2* 
snooping-primary         delivered      delivered x2*  delivered x2* 
snooping-secondary       delivered      delivered      delivered x2* 
passive-relay            delivered      delivered      delivered     
shared-infrastructure    delivered      delivered      withheld x3   

xN = succeeded or ended after N attempts (fresh handshake and keys each time)
*  = delivered, but security findings were recorded (alerts raised); path-quality notes do not count
payload plaintext ever visible to an on-path observer: false
```

How to read it:

* `mitm-all-paths`: an attacker that impersonates the receiver is never accepted, under any policy. This is the cryptographic handshake doing its job.
* `tamper-primary`: with `baseline` the tampered payload is sent and rejected by the receiver. With probing it is never sent, and a clean path is used on the next attempt.
* `passive-relay`: delivered under every policy. A relay that forwards everything verbatim cannot be told apart from a slow honest path. The attacker still learns nothing, because only the authenticated receiver holds the keys. This is a documented, expected result, not a bug.
* `payload-only-tamper`: every probe passes, then only the payload is modified. Probes cannot protect the payload; the AEAD tag does. The receiver rejects it, nothing reaches the application, and the sender invalidates the session without retrying. See [Threat model](docs/THREAT_MODEL.md).
* `snooping-*`: a touched canary token taints the path that carried it; retries avoid it and the send completes over clean paths, or is withheld when too few remain (issue #54).
* `shared-infrastructure`: three paths that share the same hops fail the diversity requirement of `paranoid`.

Walk through one scenario with the full audit trail:

```bash
cargo run -- demo --scenario tamper-primary --policy paranoid
cargo run -- scenarios            # list all scenarios
cargo run -- policy paranoid      # print a policy as TOML
cargo run --example basic
```

## Use it as a library

```rust
use pathguard::sim::World;
use pathguard::Policy;

let world = World::new();                       // simulated network, sender and receiver
let sender = world.sender(Policy::balanced());
let mut paths = vec![world.honest_path("p1", &["isp-a", "ix-1"], 1)];

let report = sender.send(b"hello", &mut paths)?;
assert!(report.delivered);
println!("{}", report.render());                // full audit trail
```

To use your own transport, implement the [`Path`](src/path.rs) trait (one request/response route to the receiver) and run a [`Receiver`](src/receiver.rs) behind it. A TCP transport ships in [`src/transport.rs`](src/transport.rs). TCP is the only planned transport; UDP and QUIC are not planned (owner decision, 2026-12-04).

## Run it over TCP

```bash
# receiver host: create an identity, then listen. It prints the public identity.
pathguard keygen receiver.key
pathguard recv --identity receiver.key --listen 0.0.0.0:9100 --allow-any

# sender host: verify the paths, then send. Several --path flags give multi-path verification.
pathguard send --receiver <PUBLIC_IDENTITY_HEX> \
  --path direct=203.0.113.10:9100@as64500,ix-a \
  --path other=198.51.100.7:9100@as64501,ix-b \
  --policy paranoid --message "hello"
```

`send` exits 0 on delivery, 3 if the policy withheld the payload, 4 if the payload was sent but not acknowledged, 5 if the receiver could not be authenticated. To run a receiver as a service (configuration file, systemd unit, container image `ghcr.io/amalrn98/pathguard`, JSON logs, metrics and health), see the [deployment guide](docs/DEPLOYMENT.md). `--allow-any` is for tests: use `--allow-sender <HEX>` to restrict who may send. `pathguard relay` is a **test tool** that plays a hostile on-path node, see the [network bench](docs/NETWORK_BENCH.md).

## Policy

```toml
name = "paranoid"

[mechanisms]
interception_detection = true
active_decoys = true
multipath = true
payload_like_decoys = true
canary = true

[verification]
probes_per_path = 4
min_verified_paths = 2
min_path_diversity = 0.5
tolerate_failed_secondary_paths = true

[failure]
max_retries = 2
close_session_on_failure = true

[padding]  # issue #23: hides the exact payload length, not the bucket; off unless enabled
enabled = true
buckets = [256, 1024, 4096, 16384, 65536]
```

Presets live in [`policies/`](policies/). Unknown keys are rejected, values are validated, and every decision is written to an audit log.

## Status and maturity

PathGuard is **beta** since 2026-12-04 (session 8, owner decision; first release `v0.2.0-beta.1`, see [releases](https://github.com/amalrn98/PathGuard/releases) and [`docs/RELEASE.md`](docs/RELEASE.md)). It was alpha (version 0.1.0) from earlier the same day. Protocol version 2 is frozen (2026-12-04, `docs/PROTOCOL.md` section 2.2): its wire format changes only through a new protocol version. The Rust API can still change.

| Status | What earns it | Where PathGuard is |
|---|---|---|
| Research prototype | Working reference implementation, tests, documented limits | Done |
| Alpha | Stage 1 of the [deployment checkpoint](docs/DEPLOYMENT_CHECKPOINT.md): hybrid post-quantum handshake, DoS hardening, real-network measurements with false-positive rates (via relay), long coverage-guided fuzz runs with no open findings, a formal (symbolic) model of the handshake, a restart-safe canary service | Done |
| **Beta** | Stage 2: a frozen, versioned wire format with compatibility tests, key management (rotation, revocation, pin updates), traffic-analysis options, deployment packaging, release process, documented operational limits | **Here** |
| Stable | An independent review of protocol and code (issue #21) with published fixes for its findings, then final checks. | Not yet |

The levels were redefined by the owner on 2026-12-04 to follow the deployment checkpoint (alpha after stage 1, beta after stage 2, stable after final checks). Earlier drafts put UDP or QUIC transports under alpha and the independent review under beta. The owner settled both in session 7: UDP and QUIC are not planned (TCP only), and the independent review is the gate to stable, so a beta release is still unaudited.

What is missing today, concretely:

* No one outside this project has reviewed the protocol or the code.
* Wide-area results are via relay (public TCP tunnels between GitHub runners and Vercel Sandbox regions), not direct internet paths.
* The only transport is TCP; UDP and QUIC are not planned.
* Key management (pin sets with backup keys, signed revocation files, an optional passphrase-encrypted identity file, an allow-list file reloaded on SIGHUP; `docs/KEY_MANAGEMENT.md`) is built, but revocations reach senders only as files the operator hands out, and there is no hardware key support.
* The formal model is symbolic (ProVerif); there is no computational proof.

The status moves up only when the evidence in the second column exists, not when the code feels ready. See the [roadmap](docs/ROADMAP.md) for the work that gets there.

## Limitations

Read these before drawing any conclusion from this project.

* **No decoy can prove a path is clean.** A relay attacker can forward probes to the real receiver and forward the answers back. PathGuard relies on endpoint authentication and keys for security, and treats route changes as normal, not as compromise.
* **Detection signals are evidence, not verdicts.** Timing and duplication are weak. Canaries only fire if someone touches them.
* **Path diversity is an input, not a discovery.** You supply hop identifiers (ASNs, routers). Wrong data gives a wrong diversity score. Unknown hops count as no diversity.
* **Canary service is basic.** It is a small standard-library HTTP listener with a shared-key protocol, one instance per state directory (`--state-dir` keeps its state across restarts). See [CANARY_SERVICE.md](docs/CANARY_SERVICE.md).
* **Wide-area measurements are via relay.** Besides the in-memory simulator and the network-namespace bench, real-network runs went between GitHub runners and Vercel Sandbox regions through public TCP tunnels (`assets/tests/wan-README.md`, `geo-README.md`). Those paths include the tunnel provider; they are not direct internet paths, and a probe success never shows a route is free of interception.
* **Post-quantum code is young.** The hybrid handshake uses `libcrux-ml-kem` (pre-release) and RustCrypto `ml-dsa` (never independently audited). Both are checked against NIST and Wycheproof vectors, and each is paired with a classical algorithm so a flaw in one alone does not break a session.
* **Traffic analysis:** opt-in payload padding hides the exact payload length within a bucket, nothing more. Message types, handshake sizes and identities, probes and timing stay visible to an observer ([TRAFFIC_ANALYSIS.md](docs/TRAFFIC_ANALYSIS.md)).
* **Not implemented yet:** timing obfuscation (not planned), Noise or TLS 1.3 integration, an independent audit. UDP and QUIC transports are not planned. A symbolic ProVerif model of the handshake exists ([FORMAL.md](docs/FORMAL.md)); there is no computational proof. See the [threat model](docs/THREAT_MODEL.md).

## Repository layout

```text
src/
  crypto.rs      Ed25519 + ML-DSA-65, X25519 + ML-KEM-768, HKDF, HMAC, ChaCha20-Poly1305 wrappers
  handshake.rs   signed hello and ack transcripts
  message.rs     wire format (bounded, panic-free decoding)
  sender.rs      verify, decide, release; retries with fresh keys
  receiver.rs    session state, replay protection, authenticated replies
  detect.rs      findings, severities, RTT baselines
  canary.rs      canary tokens, honeypot, CanarySource trait
  canary_service.rs  external canary listener and its authenticated client
  clock.rs       injectable time source
  limits.rs      shared protocol size and count limits
  multipath.rs   path diversity
  policy.rs      TOML policy, presets, validation
  path.rs        transport trait
  transport.rs   TCP framing, TcpPath, receiver server
  relay.rs       test-only hostile or faulty on-path relay
  sim.rs         deterministic network and adversary simulator
  main.rs        CLI
tests/           protocol properties and the scenario matrix
testing/         bench and research harness scripts
assets/          evidence archive: test runs, research runs, branch archive
docs/            protocol spec, threat model, architecture, evaluation, roadmap
policies/        example policies
```

## Documentation

* [Protocol specification](docs/PROTOCOL.md)
* [Keys, authentication and authorization](docs/KEYS_AND_AUTHORIZATION.md)
* [Canary service](docs/CANARY_SERVICE.md)
* [Threat model](docs/THREAT_MODEL.md)
* [Architecture](docs/ARCHITECTURE.md)
* [Evaluation plan and current results](docs/EVALUATION.md)
* [Testing and fuzzing](docs/TESTING.md)
* [Network bench](docs/NETWORK_BENCH.md)
* [Deployment checkpoint](docs/DEPLOYMENT_CHECKPOINT.md): where the project stands, engineering work left, all workflows
* [README claims and their evidence](assets/CLAIMS.md)
* [Release process](docs/RELEASE.md): versions, reproducible builds, security response
* [Evidence archive](assets/README.md): validation runs (test 1 to test 5: simulator, live TCP and network bench), handshake cost, distributed floods, research experiment data, branch archive
* [Post-quantum plan and crate choice](docs/PQ_PLAN.md)
* [Research: what endpoints can and cannot establish about a path](docs/research/07-c1-outline.md) (outline, experiments 1 to 3, prior art)
* [CI and branch protection](docs/CI.md)
* [Operational limits](docs/OPERATIONS.md): platforms, size and resource limits, what a deployment must provide
* [Deployment guide](docs/DEPLOYMENT.md): systemd unit, container image, configuration file, logs, metrics and health
* [Key management](docs/KEY_MANAGEMENT.md): encrypted identity files, pin sets, revocation files, allow-list reload
* [Roadmap](docs/ROADMAP.md)
* [Original proposal](docs/PROPOSAL.md)

## Contributing

Contributions are welcome, especially adversarial ones: new attack scenarios, protocol review, and real-network measurements. Start with [CONTRIBUTING.md](CONTRIBUTING.md). Security reports go through [SECURITY.md](SECURITY.md). Everyone is expected to follow the [Code of Conduct](CODE_OF_CONDUCT.md). You can reach the maintainer on Discord at **@mythicavalon**.

## License

Apache-2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE).
