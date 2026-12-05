# Architecture

```text
            +-----------------+
policy.toml |  Policy engine  |  which mechanisms, what thresholds
            +--------+--------+
                     |
+--------+   +-------v--------+   probes / payload   +----------+   +----------+
| Sender +-->| verify + decide+--------------------->|   Path   +-->| Receiver |
+--------+   +-------+--------+   (trait object)     +----------+   +----------+
                     |
            +--------v--------+
            | findings, audit |
            +-----------------+
```

| Module | Responsibility |
|---|---|
| `crypto` | The only place cryptographic primitives are called. Thin wrappers, no custom primitives. |
| `handshake` | Byte layouts that are signed and hashed. Shared by sender, receiver and the simulator. |
| `message`, `codec` | Wire format. Decoding is total: arbitrary bytes give an error, never a panic. |
| `extensions` | Signed extension block of the hello and the ack. |
| `version` | Protocol versions, negotiation and the downgrade check. |
| `limits` | Size and count limits shared by sender, receiver and decoder. |
| `sender` | Orchestrates handshake, probes, decision, release and retry. Holds no network code. |
| `receiver` | Pure state machine: bytes in, bytes out. Easy to fuzz and to embed behind any transport. |
| `padding` | Payload framing and optional length padding inside the AEAD. |
| `pinning` | Receiver key pin sets and signed revocation statements. |
| `identity_file`, `allowlist` | Identity files (plain and passphrase-encrypted) and the receiver's allow-list file. |
| `detect` | Findings, weights, RTT baseline. |
| `canary` | Token issue and scan, honeypot log. |
| `canary_service`, `canary_journal` | The separately deployed canary service, its client, and its restart journal. |
| `multipath` | Diversity maths over caller-supplied hop lists. |
| `policy` | TOML schema, presets, validation. |
| `path` | `Path` trait: one request/response route. |
| `transport`, `source` | TCP framing and `TcpPath`; per-source limits with IPv6 /56 grouping. |
| `service` | The receiver as a service: configuration file, logs, metrics, health check. |
| `clock`, `util`, `error` | Injectable time source; hex, randomness, constant-time comparison; error types. |
| `sim` | Deterministic network with explicit adversaries and the scenario matrix. |
| `relay` | Test tool: a hostile or transparent on-path node. |

The binary (`src/main.rs`) is the command line around these modules. For a review, the modules are grouped by
priority in [REVIEW.md](REVIEW.md).

Design rules:

* Sender and receiver are transport-agnostic. All I/O goes through `Path`.
* Time is injected as a value (`PathResponse::rtt`), which keeps tests deterministic.
* Anything the network can influence is parsed with bounds checks and answered with `Reject`.
* Secrets (`SessionKeys`, the canary key) are zeroized on drop.
* `#![deny(unsafe_code)]` is set for the crate.
