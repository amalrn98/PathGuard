# Continuous integration

## What runs

`.github/workflows/ci.yml` runs on every push to `main`, every pull request, and on demand.

| Job (check name) | What it verifies |
|---|---|
| `test (stable)` | Build all targets and run every test (unit, integration, property tests, deterministic fuzz smoke test, doc tests) on the latest stable Rust. |
| `test (1.97)` | The same on the **minimum supported Rust version**, 1.97. |
| `test (aarch64)` | The same with Rust 1.97 on a GitHub-hosted arm64 runner (`ubuntu-24.04-arm`, free for public repositories). |
| `lint` | Actions are SHA-pinned, `cargo fmt --check`, `cargo clippy -D warnings`, `cargo doc` with warnings as errors. |
| `audit` | `cargo deny`: security advisories, banned and yanked crates, allowed sources and licenses. |
| `fuzz targets build` | The `cargo-fuzz` crate in `fuzz/` still compiles. |
| `ci-success` | Aggregates the jobs above. Fails if any of them did not succeed. |

CI also runs every Wednesday on `main` (schedule), so a new RustSec advisory caught by `audit`, or a new stable Rust that breaks the build, shows up as a failed run in weeks with no pull requests.

`.github/workflows/fuzz.yml` runs the coverage-guided fuzz targets on nightly Rust every Monday and on demand (`Actions` tab, "Run workflow"). It needs nightly, so it is not part of the required checks. A scheduled run publishes nothing; if it fails, the crashing inputs are uploaded as an artifact kept for 30 days. Treat a crash as a possible vulnerability and handle it under `SECURITY.md`, not as a public issue. A manual run takes `seconds` per target (1 to 19800, so up to 5.5 hours) and also publishes each target's log excerpt, final stats, corpus size and crashing inputs to a `fuzz-<run>-<target>` branch, archived in `assets/tests/` like the bench results.

`.github/workflows/package.yml` tests the deployment packaging (`docs/DEPLOYMENT.md`): the systemd unit on an Ubuntu runner and the container image on amd64 and arm64 runners, with the scripts in `packaging/test/`. It runs on pull requests that touch the packaging, the source or the lock file, on pushes to `main` and on demand. On a push to `main` it pushes the tested images to `ghcr.io/amalrn98/pathguard`, tagged `main` and `sha-<commit>`; a release adds the version tag (`docs/RELEASE.md`). It is not a required check. Base images in the `Dockerfile` are pinned by digest; Dependabot (ecosystem `docker`) proposes updates.

`.github/workflows/release.yml` builds and publishes releases (`docs/RELEASE.md`). It is dispatched by hand on `main` with the version; each target is built twice on separate runners in a digest-pinned Rust image and must come out identical. With `publish=true` it creates the tag and the GitHub release and tags the tested image. Pull requests that touch it run the build and comparison only.

`.github/workflows/proverif.yml` runs the ProVerif model of the handshake (`formal/`, `docs/FORMAL.md`) on pushes to `main` and pull requests that touch `formal/` or the workflow, and on demand. It installs ProVerif 2.05 with opam (about 4 minutes) and fails if any query result differs from `formal/expected.txt`. It is not a required check.

### Supported Rust versions

* **stable**: always tested.
* **1.97**: the minimum (raised from 1.88 on 2026-12-04 for `libcrux-ml-kem`), declared as `rust-version` in `Cargo.toml`. Raising it is a deliberate change: update `Cargo.toml`, the matrix in `ci.yml`, and this file together.

## Actions are pinned to commit SHAs

Every third-party action is referenced by its full 40-character commit SHA, with the release in a trailing comment. Mutable tags (`@v7`) and branches (`@master`) can be moved by whoever controls the action repository, so they are not used. `scripts/check-pinned-actions.sh` runs in the `lint` job and fails the build if an unpinned reference appears. `scripts/check-docs.sh` runs in the same job: every relative Markdown link must resolve, and the documentation must not contain em dashes or internal working notes (archived evidence under `assets/tests/` and `assets/research-runs/` is excluded). `scripts/check-builder-image.sh` also runs there: the container build and the release builds must use the same digest-pinned Rust image, so a version bump cannot update one and miss the other.

Toolchain selection uses the `toolchain:` input of `dtolnay/rust-toolchain` instead of a branch name.

**Updating.** Dependabot (`.github/dependabot.yml`, ecosystem `github-actions`) opens a monthly grouped pull request that bumps the SHA and its version comment together. To review one: open the compare link in the PR, read the diff between the two SHAs, and check the release notes. Do the same by hand when updating manually:

```bash
gh api repos/OWNER/REPO/git/ref/tags/vX.Y.Z --jq .object.sha     # lightweight tag
gh api repos/OWNER/REPO/git/tags/<sha-from-above> --jq .object.sha  # annotated tag: dereference to the commit
```

The SHAs currently in use were resolved from the official release tags of each action repository and recorded in the workflow comments. They have not had an independent source review, which is a reasonable thing for a maintainer to do once.

## Branch protection

Status: **`main` is protected since 2026-12-03** (issue #19): pull request required (0 approvals, single maintainer), required check `ci-success` with branches up to date, rules enforced for admins, force pushes and deletions blocked. There is no emergency bypass; an admin would have to edit the rule. The settings below were the recommendation that led to this.

Recommended settings for `main` (Settings, Branches, Add rule, or a ruleset):

* Require a pull request before merging, with at least one approving review (this repository has a CODEOWNERS file).
* Require status checks to pass before merging, and require branches to be up to date. Required checks: `ci-success`. If you prefer them individually: `test (stable)`, `test (1.97)`, `lint`, `audit`, `fuzz targets build`.
* Dismiss stale approvals when new commits are pushed.
* Block force pushes and branch deletion.
* Optionally require signed commits and linear history.

The same with the GitHub CLI (review before running, because it changes repository settings and will block direct pushes to `main`):

```bash
gh api -X PUT repos/amalrn98/PathGuard/branches/main/protection --input - <<'JSON'
{
  "required_status_checks": { "strict": true, "contexts": ["ci-success"] },
  "enforce_admins": false,
  "required_pull_request_reviews": { "required_approving_review_count": 1, "dismiss_stale_reviews": true, "require_code_owner_reviews": true },
  "restrictions": null,
  "allow_force_pushes": false,
  "allow_deletions": false
}
JSON
```

Note that with required reviews, a sole maintainer cannot approve their own pull requests. Either add a second reviewer, or set the required approvals to 0 and keep the required status checks, which is still a real gain.

**This was not applied automatically.** Repository settings were deliberately left unchanged because changing them was not requested explicitly and would alter how the maintainer can push.

## Verifying a commit

Every push triggers CI. To check a specific commit:

```bash
gh run list --commit <sha>            # runs for exactly that commit
gh api repos/amalrn98/PathGuard/commits/<sha>/check-runs --jq '.check_runs[] | [.name,.conclusion] | @tsv'
```
