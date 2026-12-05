# Release process

How PathGuard versions are numbered, built, checked and published, and how
a security fix becomes a release. The workflow is `.github/workflows/release.yml`; the security policy is
`SECURITY.md`.

## 1. Versions

* [Semantic Versioning](https://semver.org/). Before 1.0.0, a minor version (0.2 to 0.3) may break compatibility.
* Maturity is in the pre-release part: `0.2.0-beta.1`, `0.2.0-beta.2`, ... A release without a pre-release part comes
  only after the independent review (issue #21) and the maintainer's decision to call it stable.
* The protocol version (2) is separate from the software version. Within protocol version 2 the wire format is
  frozen (`docs/PROTOCOL.md` 2.2); a release that changes it is a new protocol version and says so in the changelog.
* Git tags are `v<version>` (for example `v0.2.0-beta.1`), created by the workflow, never moved or deleted.

## 2. Making a release

1. On a branch off `main`: set `version` in `Cargo.toml` (and run `cargo check` so `Cargo.lock` follows), rename the
   `## [Unreleased]` heading in `CHANGELOG.md` to `## [<version>] - <date>` and add a new empty
   `## [Unreleased]` above it. Open a pull request; it merges like any other (`ci-success`).
2. Wait for `package.yml` on the resulting push to `main` to pass: it builds, tests and pushes the image
   `ghcr.io/amalrn98/pathguard:sha-<commit>`. The release reuses that tested image.
3. Dispatch `release.yml` on `main` with `version` and `publish=false`. It checks the version against `Cargo.toml`,
   extracts the notes from `CHANGELOG.md` (`scripts/release-notes.sh`), builds each target twice on a native runner,
   runs each binary's `version`, and compares the binaries. Read the notes and the sums in the run summary.
4. Dispatch it again with `publish=true`. It repeats the checks and builds, then creates the tag and the GitHub
   release (marked pre-release when the version has a pre-release part) with the two binaries and `SHA256SUMS`, and
   adds the version tag to the image of that commit.
5. Check the release page, download one binary, verify it with `sha256sum --check --ignore-missing SHA256SUMS`, and
   pull the image by its version tag.

The maintainer decides when a version is released and what maturity label it carries.

## 3. Reproducible builds

Each release binary is built in the Rust image named by `RUST_IMAGE` in `.github/workflows/release.yml` at that
release's tag, pinned by digest (Debian 12 "bookworm", glibc 2.36; `rust:1.97.1` for 0.2.0-beta.1). It is built at the path
`/build`, with `RUSTFLAGS="--remap-path-prefix=/usr/local/cargo=/cargo"`, `CARGO_INCREMENTAL=0` and the release
profile in `Cargo.toml` (LTO, one codegen unit, `panic = "abort"`, stripped). The workflow builds every target twice,
on two separate GitHub-hosted runners, and fails unless both binaries are byte-identical.

To rebuild a release binary yourself and compare it with the published one (x86_64 shown; on an arm64 host use
`aarch64-unknown-linux-gnu`):

```bash
git clone https://github.com/amalrn98/PathGuard && cd PathGuard && git checkout v<version>
```

```bash
img=$(sed -nE 's/^  RUST_IMAGE: (.+)$/\1/p' .github/workflows/release.yml)   # the image this release was built in
docker run --rm -v "$PWD:/src:ro" "$img" sh -c 'mkdir /build && cp -a /src/Cargo.toml /src/Cargo.lock /src/src /build/ && cd /build && RUSTFLAGS="--remap-path-prefix=/usr/local/cargo=/cargo" CARGO_INCREMENTAL=0 cargo build --release --locked --bin pathguard --target x86_64-unknown-linux-gnu && sha256sum target/x86_64-unknown-linux-gnu/release/pathguard'
```

The hash must match the line for that target in `SHA256SUMS`. What this shows and does not: two clean builds in the
same pinned image give the same bytes, so the published binary corresponds to the tagged source and that image. It
does not remove trust in the image, the Rust toolchain or crates.io; the container image itself is not built
reproducibly.

## 4. Security response

How a vulnerability report becomes a fix release. Reports arrive as described in `SECURITY.md`: GitHub private
vulnerability reporting (enabled on the repository; checked 2026-12-04) or a private message to the maintainer.

| Step | Who | Target time |
|---|---|---|
| Acknowledge the report | Maintainer | 7 days (`SECURITY.md`) |
| Reproduce, decide whether it is in scope, rate severity (CVSS 3.1 or 4.0) | Maintainer, with the reporter | 14 days |
| Open a draft GitHub security advisory; develop the fix in the advisory's temporary private fork, with a regression test | Maintainer | Depends on the fix |
| Fix release: next patch or pre-release version (for example `0.2.0-beta.2`), changelog entry under "Security" naming the advisory | Maintainer, through section 2 | As soon as the fix is ready |
| Publish the advisory (request a CVE through GitHub if warranted), credit the reporter unless they decline | Maintainer | With the release |
| Tell users: the advisory notifies watchers; the release notes say who must upgrade and whether keys must be rotated or revoked (`docs/KEY_MANAGEMENT.md`) | Maintainer | With the release |

Rules: no details in public issues, pull requests or commit messages before the advisory is published; the fix's
pull request merges from the private fork. A finding that needs a protocol change follows `docs/PROTOCOL.md` 2.2
(new protocol version, deprecation window). Supported versions: the latest release and `main` (`SECURITY.md`).

## 5. What has been tested

* The build and check part of `release.yml` ran on its pull request and with `publish=false` on `main`; results in
  `assets/tests/release-*/`.
* The first published release is the test of the publish part.
* The security response steps above have not been exercised with a real report. A dry run of the fix-release path is
  the same as section 2 with a patch version. Creating a draft advisory has not been tried.
