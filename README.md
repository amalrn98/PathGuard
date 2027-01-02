<div align="center">

# PathGuard

**Verify the path. Then release the payload.**

Fail-closed authenticated data transfer with a pinned receiver key, a hybrid post-quantum handshake,
and decoy-based detection of active tampering. Written in Rust.

[![CI](https://img.shields.io/github/actions/workflow/status/amalrn98/PathGuard/ci.yml?branch=main&style=flat-square&logo=githubactions&logoColor=white&label=CI)](https://github.com/amalrn98/PathGuard/actions/workflows/ci.yml)
[![Release: 0.2.0-beta.1](https://img.shields.io/badge/version-0.2.0--beta.1-yellow?style=flat-square)](https://github.com/amalrn98/PathGuard/releases)
[![Protocol: v2 frozen](https://img.shields.io/badge/protocol-v2%20%28frozen%29-2ea44f?style=flat-square)](docs/PROTOCOL.md)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-0969da?style=flat-square)](LICENSE)
![Platform: Linux x86_64 | aarch64](https://img.shields.io/badge/platform-linux%20x86__64%20%7C%20aarch64-555555?style=flat-square&logo=linux&logoColor=white)

![Rust 1.97+ (edition 2021)](https://img.shields.io/badge/Rust-1.97%2B%20%28ed.%202021%29-000000?style=flat-square&logo=rust&logoColor=white)
[![ML-KEM-768: libcrux 0.0.13](https://img.shields.io/badge/ML--KEM--768-libcrux%200.0.13-6f42c1?style=flat-square)](docs/POST_QUANTUM.md)
[![ML-DSA-65: 0.1.3](https://img.shields.io/badge/ML--DSA--65-0.1.3-6f42c1?style=flat-square)](docs/POST_QUANTUM.md)
[![X25519 + Ed25519: dalek 3.0.0](https://img.shields.io/badge/X25519%20%2B%20Ed25519-dalek%203.0.0-1f6feb?style=flat-square)](docs/POST_QUANTUM.md)
![ChaCha20-Poly1305: 0.11.0](https://img.shields.io/badge/ChaCha20--Poly1305-0.11.0-1f6feb?style=flat-square)
![HKDF / HMAC / SHA-2: 0.13 / 0.13 / 0.11](https://img.shields.io/badge/HKDF%20%2F%20HMAC%20%2F%20SHA--2-0.13%20%2F%200.13%20%2F%200.11-1f6feb?style=flat-square)

[![Argon2id: 0.6.0](https://img.shields.io/badge/Argon2id-0.6.0-1f6feb?style=flat-square)](docs/KEY_MANAGEMENT.md)
[![ProVerif: 2.05](https://img.shields.io/badge/ProVerif-2.05-238636?style=flat-square)](docs/FORMAL.md)
[![Fuzzing: cargo-fuzz / libfuzzer-sys 0.4](https://img.shields.io/badge/fuzzing-cargo--fuzz%20%2F%20libFuzzer%200.4-bf8700?style=flat-square)](docs/TESTING.md)
![proptest: 1.12.0](https://img.shields.io/badge/proptest-1.12.0-bf8700?style=flat-square)
[![Container: rust:1.101.0 / distroless debian12](https://img.shields.io/badge/container-rust%3A1.101.0%20%2F%20distroless%20debian12-2496ed?style=flat-square&logo=docker&logoColor=white)](docs/DEPLOYMENT.md)
![Harness: Bash & Python](https://img.shields.io/badge/harness-Bash%20%26%20Python-3776ab?style=flat-square&logo=python&logoColor=white)

</div>

> [!WARNING]
> **Beta. Not independently audited. Do not use it to protect real secrets.**
> Confidentiality and authenticity come from standard primitives. The decoy, canary and multi-path layers add
> detection signals; whether they add real-world security is what this project measures.

## What it does, and what it does not

| PathGuard does | PathGuard does not |
|---|---|
| Authenticate the receiver against a pinned key before sending anything sensitive | Detect a relay that only forwards traffic: such a relay learns nothing, and is invisible to the endpoints |
| Detect active tampering (modified, forged, replayed or duplicated messages) before the payload leaves | Prove that a path is free of interception: no probe result can |
| Withhold the payload and retry with fresh keys on another path when a policy is not met | Hide traffic shape: message types, sizes and timing stay visible ([details](docs/TRAFFIC_ANALYSIS.md)) |
| Refuse to fall back: no classical-only mode, no downgrade | Replace a general-purpose transport: it moves discrete messages, over TCP only |

## How it works

```mermaid
sequenceDiagram
    autonumber
    participant S as Sender
    participant R as Receiver (pinned key)
    S->>R: Hello: X25519 + ML-KEM-768 share, signed Ed25519 + ML-DSA-65
    R->>S: HelloAck: KEM ciphertext, signed, checked against the pin
    Note over S,R: Keys from HKDF over both shared secrets and the transcript
    loop each path, per policy
        S->>R: Probe (plain, canary bait, or encrypted decoy), MAC
        R->>S: ProbeReply, MAC
    end
    Note over S: Alerts (bad MAC, replay, forgery, duplicate, canary touch) block release.<br/>Loss and delay are notes and never block.
    alt policy met
        S->>R: Payload (ChaCha20-Poly1305)
        R->>S: PayloadAck, MAC
    else policy not met
        Note over S: Withhold, discard keys, retry from a fresh handshake on another path
    end
```

The wire format is frozen as protocol version 2 ([specification](docs/PROTOCOL.md)). Every mechanism below is
switchable in a [policy file](policies/).

| Mechanism | What it does | Limit |
|---|---|---|
| Tampering detection | Authenticated probes; flags bad MACs, rejections, duplicates, replays | A pure forwarder is not detected; timing sees a relay only if it adds more delay than the path's jitter ([study](docs/research/03-rtt-study.md)) |
| Canary bait | Plaintext bait carrying canary tokens, watched by a [canary service](docs/CANARY_SERVICE.md) | Fires only if someone uses the bait |
| Multi-path verification | Requires N verified paths with enough hop diversity | Diversity is computed from hops you declare, not measured |
| Payload-like decoys | Encrypted decoys keyed independently of the payload | Their tag and size tell them apart from the payload |
| Session invalidation | A canary touch taints that path; retries avoid it | An indicator of exposure, not proof of interception |

## Install

Linux x86_64 and aarch64. Release binaries are built twice on separate runners and must be bit-for-bit identical
([how to rebuild](docs/RELEASE.md)).

```bash
# binary from a release (replace VERSION and ARCH: x86_64 or aarch64)
curl -LO https://github.com/amalrn98/PathGuard/releases/download/vVERSION/pathguard-VERSION-ARCH-unknown-linux-gnu
curl -LO https://github.com/amalrn98/PathGuard/releases/download/vVERSION/SHA256SUMS
sha256sum --check --ignore-missing SHA256SUMS

# container image of the receiver (amd64, arm64)
docker pull ghcr.io/amalrn98/pathguard:VERSION

# from source (Rust 1.97 or newer)
cargo install --locked --git https://github.com/amalrn98/PathGuard
```

## Quick start

```bash
# each side creates an identity; keygen prints its public identity (hex)
pathguard keygen receiver.key        # on the receiver
pathguard keygen sender.key          # on the sender

# receiver: accept only that sender
pathguard recv --identity receiver.key --listen 0.0.0.0:9100 --allow-sender <SENDER_ID_HEX>

# sender: pin the receiver, verify two paths, send
pathguard send --identity sender.key --receiver <RECEIVER_ID_HEX> \
  --path a=203.0.113.10:9100@as64500,ix-a \
  --path b=198.51.100.7:9100@as64501,ix-b \
  --policy paranoid --message "hello"
```

Exit codes of `send`: 0 delivered, 3 withheld by policy, 4 sent but not acknowledged, 5 handshake failed, 6 receiver
busy.
To run the receiver as a service (configuration file, systemd unit, container, JSON logs, Prometheus metrics, health
checks), see the [deployment guide](docs/DEPLOYMENT.md).

## Try it in the simulator

`cargo run --release -- matrix` runs every built-in attack scenario under three policies (`baseline` is authenticated
encryption without probing):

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

* `mitm-all-paths`: an impersonated receiver is never accepted, under any policy.
* `tamper-primary`: without probing, the tampered payload is sent and rejected; with probing it is never sent, and a
  clean path is used.
* `passive-relay`: delivered everywhere. A verbatim forwarder looks like a slow honest path and learns nothing.
* `payload-only-tamper`: probes pass, then only the payload is altered. The AEAD tag catches it; nothing reaches the
  application.

`cargo run -- demo --scenario tamper-primary --policy paranoid` prints the full audit trail of one scenario.

## Evidence

Every claim above is mapped to its evidence in [`assets/CLAIMS.md`](assets/CLAIMS.md). Each result is labelled by
its test bed.

| What | Result | Test bed |
|---|---|---|
| Handshake security | ProVerif model: authentication, payload secrecy and forward secrecy hold while one scheme of each hybrid pair holds ([FORMAL.md](docs/FORMAL.md)) | Symbolic model |
| Wire format | 45 golden vectors; NIST ACVP and Wycheproof vectors for ML-KEM-768 and ML-DSA-65 | Unit tests |
| Tampering under loss | No altered payload delivered; 0% honest false alerts at 0.5% and 5% loss | Network namespaces with `tc netem` |
| Real networks | 7,443 sends; honest alerts 0 of 3,420; attacks withheld 100% ([WAN.md](docs/WAN.md)) | GitHub runners, via relay (public tunnels) |
| Direct cross-region TCP | 142 harness sends plus 76 extra sends (117 delivered). Altered payloads delivered: 0 of 7. Honest `TransportSplit` notes: 0 of 12 (0 of 6 with `tc netem`). A 15 s delayed snooper bypassed pre-release canary blocks on 4 of 4 runs, but late polls caught all 4 ([report](assets/tests/aws-ec2-direct-tcp-results/official-test/report.md)) | AWS EC2 `eu-central-1` to `ap-south-1`, direct TCP (single cloud provider) |
| Hello floods | Returning senders 180 of 180 delivered under a 200-source flood ([THREAT_MODEL.md](docs/THREAT_MODEL.md)) | Network namespaces |
| Parsers | Long coverage-guided fuzz runs, no crashes ([TESTING.md](docs/TESTING.md)) | GitHub-hosted runners |

## Status

| Level | Requires | |
|---|---|---|
| Alpha | Hybrid post-quantum handshake, DoS hardening, real-network measurements, long fuzz runs, formal model | Done |
| Beta | Frozen wire format, key management, traffic-analysis options, operational limits, deployment packaging, reproducible releases | **Current** (`0.2.0-beta.1`) |
| Stable | Independent review of protocol and code ([#21](https://github.com/amalrn98/PathGuard/issues/21)), its findings fixed, 30 days on the fixed pre-release ([criteria](docs/RELEASE.md#criteria-for-a-stable-release)) | |

Known limits:

- No independent review exists yet.
- Prior wide-area results use public TCP tunnels. The AWS EC2 direct-TCP run uses one cloud provider, so multi-AS public internet paths remain untested.
- In `paranoid` mode, `TransportSplit` is diagnostic only. It does not move payload release away from a relay path when a direct path exists.
- A delayed canary snooper can pass pre-release checks if it waits longer than the probe window, though late polls still record its source IP.
- The protocol uses TCP only.
- The formal model is symbolic, with no computational proof.
- The post-quantum crates are young, so each is paired with a classical algorithm.

See the [threat model](docs/THREAT_MODEL.md) and [operational limits](docs/OPERATIONS.md) for the full list.

## Documentation

| Topic | Documents |
|---|---|
| Protocol | [Specification](docs/PROTOCOL.md) · [Threat model](docs/THREAT_MODEL.md) · [Post-quantum design](docs/POST_QUANTUM.md) · [Formal model](docs/FORMAL.md) · [Keys and authorization](docs/KEYS_AND_AUTHORIZATION.md) · [Traffic analysis](docs/TRAFFIC_ANALYSIS.md) |
| Running it | [Deployment](docs/DEPLOYMENT.md) · [Operational limits](docs/OPERATIONS.md) · [Key management](docs/KEY_MANAGEMENT.md) · [Canary service](docs/CANARY_SERVICE.md) |
| Evidence | [Claims and evidence](assets/CLAIMS.md) · [Evaluation](docs/EVALUATION.md) · [Testing and fuzzing](docs/TESTING.md) · [Network bench](docs/NETWORK_BENCH.md) · [WAN](docs/WAN.md) · [Geographic](docs/GEO.md) · [EC2 direct TCP](assets/tests/aws-ec2-direct-tcp-results/official-test/report.md) · [Archive](assets/README.md) |
| Project | [Architecture](docs/ARCHITECTURE.md) · [Review package](docs/REVIEW.md) · [Releases](docs/RELEASE.md) · [CI](docs/CI.md) · [Research notes](docs/research/) · [Changelog](CHANGELOG.md) |

As a library: [`examples/basic.rs`](examples/basic.rs) drives a send through the simulator; implement the
[`Path`](src/path.rs) trait to use your own transport.

## Contributing and security

Adversarial contributions are welcome: attack scenarios, protocol review, real-network measurements. See
[CONTRIBUTING.md](CONTRIBUTING.md) and the [Code of Conduct](CODE_OF_CONDUCT.md). Report vulnerabilities privately as
described in [SECURITY.md](SECURITY.md). Maintainer: Amal Nair (Discord **@mythicavalon**).

Apache-2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE).
