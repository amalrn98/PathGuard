# Security policy

PathGuard is **unaudited alpha software**. It is not suitable for protecting real secrets. That said, flaws in its protocol design or code are exactly what this project wants to find.

## Reporting a vulnerability

Please report privately. Do not open a public issue for a vulnerability.

* Use GitHub's private reporting: open the **Security** tab of this repository and choose **Report a vulnerability**.
* If that is unavailable, message the maintainer on Discord at **@mythicavalon** and ask for a private channel. Do not post vulnerability details in public servers or channels.
* Include: affected version or commit, a description, impact, and steps or a test that reproduces it.

You will get an acknowledgement within 7 days. This is a volunteer project with no bounty program. Reporters are credited in the changelog unless they prefer otherwise.

## What is in scope

* Flaws in the handshake, key schedule, message formats or decision rules ([PROTOCOL.md](docs/PROTOCOL.md)).
* Memory-safety, panic or resource-exhaustion bugs reachable from network input (`Message::decode`, `Receiver::handle`).
* Ways to get the sender to release a payload without an authenticated receiver, or to make the receiver accept forged data.
* Secret material leaking into probes, decoys, logs or errors.
* Incorrect use of cryptographic primitives.

## Known and intentionally out of scope

* Relay attacks are undetectable by design and documented in the [threat model](docs/THREAT_MODEL.md). They do not expose the payload.
* Traffic analysis, endpoint compromise, volumetric denial of service (link saturation) by a network attacker.
  Resource-exhaustion bugs and lockouts reachable through the protocol are in scope; known residuals are listed in the
  [threat model](docs/THREAT_MODEL.md).
* Post-quantum attacks are in scope since protocol version 2 (hybrid X25519 + ML-KEM-768 and Ed25519 + ML-DSA-65); an
  attack that needs both a classical and a post-quantum break is the expected limit, not a finding.
* Findings that only apply to the in-memory simulator.

## Supported versions

The latest release and the latest commit on `main`. Releases before 1.0.0 are pre-releases; there are no stable
releases yet, and older pre-releases get no fixes.

## Handling

Fixes for confirmed issues are developed privately (a draft GitHub security advisory and its private fork), released
as a new version with a changelog entry, and disclosed in the advisory once the fix is available. The steps and
target times are in [the release process](docs/RELEASE.md), section 4.
