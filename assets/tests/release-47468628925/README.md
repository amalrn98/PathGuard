# Release of 0.2.0-beta.1, run 47468628925

Test bed: **GitHub-hosted runners**. Workflow `release.yml`, dispatched on `main` at merge commit `a56b47b` (PR #85),
2026-12-05, with `version=0.2.0-beta.1` and `publish=true`. Run:
https://github.com/amalrn98/PathGuard/actions/runs/47468628925. Release:
https://github.com/amalrn98/PathGuard/releases/tag/v0.2.0-beta.1 (pre-release).

## Result

| Job | Result |
|---|---|
| version and notes (`check-job.log`) | Passed: `0.2.0-beta.1` matches `Cargo.toml`, notes taken from `CHANGELOG.md` |
| build x86_64 (a), (b); build aarch64 (a), (b) | Passed: each target built twice, on separate runners, in the pinned `rust:1.97.1-slim-bookworm` image |
| reproducibility and sums (`verify-job.log`) | Passed: both builds of each target identical; the x86_64 binary runs `version`, the aarch64 binary is checked with `file` only; `SHA256SUMS` written |
| publish (`publish-job.log`) | Passed: tag `v0.2.0-beta.1` and the GitHub release created; image `sha-a56b47b…` retagged `0.2.0-beta.1` |

```text
9893ca082249fd71dc0ade2416c8c3f73416a3676793fa3f453db8486156568e  pathguard-0.2.0-beta.1-x86_64-unknown-linux-gnu
b4c03b669b59ecee9c6e5108abe1ff43a2a5395a9e23b439e42c85a1dc4c8bfd  pathguard-0.2.0-beta.1-aarch64-unknown-linux-gnu
```

These are the same hashes as the pull-request run of PR #85 (run 47467790438, `publish=false`), built from the same
source on other runners at another time. The binaries were reproduced across two workflow runs as well as within each
run. They have not been reproduced outside GitHub-hosted runners.

Container image `ghcr.io/amalrn98/pathguard:0.2.0-beta.1`: index digest
`sha256:34c282333e3beebb9af60bbce8d3357ed16e2b6e021a7d62b968a0852288e40d`, the same index as
`sha-a56b47bd4e1600b7c83986c529064a6d2ca53d1a`, with linux/amd64, linux/arm64 and an attestation manifest.

## Checks after publishing

Test bed: **a Linux x86_64 container outside GitHub**, without GitHub credentials, 2026-12-05.

| Check | Result |
|---|---|
| Download both binaries and `SHA256SUMS` from the release page | Passed |
| `sha256sum --check SHA256SUMS` | Both `OK` |
| x86_64 binary: `version` | `pathguard 0.2.0-beta.1` |
| x86_64 binary: `help` | Prints usage, `(beta)` in the header |
| `file` | x86_64 and aarch64 ELF, dynamically linked, stripped |
| Anonymous GHCR token, manifest of `0.2.0-beta.1` | Digest `sha256:34c28233…`, equal to `sha-a56b47b…`; platforms linux/amd64, linux/arm64 |

The aarch64 binary was not run in this check (no aarch64 host). The release run does not execute it either: it is
built natively on an `ubuntu-24.04-arm` runner and checked with `file` only. The arm64 container image is built from
source and tested in CI separately; that is not a test of this binary.

## Files

Job logs fetched with `gh api repos/amalrn98/PathGuard/actions/jobs/<id>/logs`, ANSI colour codes removed. Secrets are
masked by GitHub as `***`. No key material. SHA-256:

```text
6b0bb92fa1e5beb02f37c938353a493dbbc1165aae24fe817aec053e5cfd4cb9  build-aarch64-a-job.log
72fae9de2512042ccd52adaacb8c385e9c631f8aa09ce8b46c4ccf32cae48765  build-aarch64-b-job.log
16030448601afde2d5049f36c3b2d45a91e3b61d089a4541d447be5dbcf92637  build-x86_64-a-job.log
f5b00102c51c3efd19540a2426acf6f11e19e687ca5d2c4d8a46d9573a94ee23  build-x86_64-b-job.log
f523e7d4426f859f4bc84c2b43aa7a82cca1a172088118224734216febc8f379  check-job.log
571c70b390f719f61c14762f366669713d2f9eeda5f3c67e49c5166f8f35d534  publish-job.log
7f35739e4621859c218a08866ef19482861f1f9b583305a21ed150688dd615f7  verify-job.log
```
