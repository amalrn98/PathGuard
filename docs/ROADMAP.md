# Roadmap

Phases follow the original [proposal](PROPOSAL.md).

| Phase | Scope | Status |
|---|---|---|
| 1 | Threat model, trust model, packet formats, handshake, policy, documented limits | Done (draft v1) |
| 2 | Authenticated communication, receiver identity, encrypted delivery, replay protection, session termination | Done in the reference implementation |
| 3 | Decoy generator, interception indicators, payload-like decoys, decoy monitoring, canaries | Done in simulation |
| 4 | Multi-path probing, response comparison, diversity, route manipulation tests, overhead | Core logic done. Needs real paths |
| 5 | Configurable policy, incident logging, automated revalidation | Policy and audit log done. Structured logs and OpenTelemetry pending |
| 6 | Independent evaluation, pen test, relay and replay testing, FP/FN rates, audits | Not started |

## Maturity levels

The project status is tracked by evidence, not by feel. The criteria are the same as in the [README](../README.md#status-and-maturity):

* **Research prototype:** reference implementation, tests, documented limits. Done.
* **Alpha (current, since 2026-12-04):** stage 1 of `docs/DEPLOYMENT_CHECKPOINT.md` complete.
* **Beta:** stage 2 complete (wire-format freeze, key management, traffic-analysis options, packaging, release process, operational limits).
* **Stable:** an independent review (issue #21) with published fixes, then final checks; release and packaging decided then.

Redefined by the owner on 2026-12-04. In session 7 the owner decided that UDP and QUIC transports are not planned (TCP only) and that the independent review gates stable, not beta.

## Next up

- [x] Receiver session expiry, caps and rate limits (session lifetime, per-sender caps, handshake rate limit)
- [x] `cargo-fuzz` targets for the decoder, receiver, policy parser and canary service (scheduled in CI)
- [x] Long coverage-guided fuzz runs and triage of results (run 47335213266: 5.5 h per target, no findings)
- [x] Traffic padding: opt-in length padding to fixed buckets (#23, `docs/TRAFFIC_ANALYSIS.md`); timing obfuscation not planned
- [x] Network namespace test bench with `tc netem` (`testing/bench/`, first results in `assets/tests/test-2/`)
- [x] Make the probe layer usable on lossy links (0% honest false alerts at 0.5% and 5% loss since the alert classes; `assets/tests/test-4/`)
- [x] Group IPv6 sources by prefix in the per-IP hello limit (/56, issue #26)
- [x] Handshake fairness under distributed floods (issue #26; `assets/tests/dflood-README.md`)
- [x] Real wide-area measurements (issue #22; via relay, `assets/tests/wan-README.md`, `geo-README.md`)
- [ ] Structured logs (JSON) and a Prometheus metrics endpoint (stage 2); OpenTelemetry not planned
- [ ] Hop discovery helpers (traceroute and ASN lookup) feeding diversity scoring
- [ ] Noise Protocol Framework handshake option and TLS 1.3 transport option
- [x] Post-quantum hybrid key establishment (X25519 plus ML-KEM-768) and hybrid identities (Ed25519 plus ML-DSA-65), issue #24
- [x] Formal model of the handshake (ProVerif, symbolic; `docs/FORMAL.md`)
- [x] Wire-format freeze: protocol version 2 frozen with golden vectors and compatibility tests (`docs/PROTOCOL.md` 2.2)
- [x] Operational limits documented (`docs/OPERATIONS.md`)
- [x] Key management: pin sets, signed revocation files, encrypted identity file, allow-list reload on SIGHUP (`docs/KEY_MANAGEMENT.md`)
- [ ] External cryptographic and implementation audit
