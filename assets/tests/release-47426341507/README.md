# Release dry run on main, run 47426341507

Test bed: **GitHub-hosted runners**. Workflow `release.yml`, dispatched on `main` at merge commit `08cebdf`
(PR #81), 2026-12-04, with `version=0.1.0` and `publish=false`. Run:
https://github.com/amalrn98/PathGuard/actions/runs/47426341507. Nothing was published: the `publish` job was skipped
as designed.

## Result

| Job | Result |
|---|---|
| version and notes (`check-job.log`) | Passed: `0.1.0` matches `Cargo.toml`, notes taken from `CHANGELOG.md` |
| build x86_64 (a), (b); build aarch64 (a), (b) | Passed: each target built twice, on separate runners, in the pinned Rust image |
| reproducibility and sums (`verify-job.log`) | Passed: both builds of each target identical; the x86_64 binary runs `version`, the aarch64 binary is checked with `file` only; `SHA256SUMS` written |
| publish | Skipped (`publish=false`) |

```text
a9a9d776c73fc0cfc32137539fb4b22a59b9ff9eac9f23c8e684d6fea81b3ed9  pathguard-0.1.0-x86_64-unknown-linux-gnu
ffd1881960c92202c5bf148da78f83c4399d47b287f50cfc3b651be1ced64a16  pathguard-0.1.0-aarch64-unknown-linux-gnu
```

These are the same hashes as the pull-request run `assets/tests/release-47422764352/`, built from the same source
(PR #81 changed only workflows, scripts and documents) on other runners at another time. So the build was reproduced
across two workflow runs as well as within each run. It has not been reproduced outside GitHub-hosted runners.

## Files

Job logs fetched with `gh api repos/amalrn98/PathGuard/actions/jobs/<id>/logs`, ANSI colour codes removed. No key
material. SHA-256:

```text
132c789dc178339d6fa6d8200937b86f5f595aeabf545e4d4b25dfbb06b9b21e  build-aarch64-a-job.log
bd701ff903ba29402a47b53c934497742145064b25451c651029f61a3915d908  build-aarch64-b-job.log
12acda70d49bba3935067d9eaf162afeb3fa92d1bc754e7f8f9b34657a38dbd0  build-x86_64-a-job.log
509bbf184b6d9bf96be87a9c9b2b0a141ae20622a54fbbc5abc17733f33df9e5  build-x86_64-b-job.log
f9efd3c85105b12d9b833a64cadace637df0470eae8f87d954d808962a08bc82  check-job.log
e60944b1afa68575ac4356ef6d5e6f3ba01be213fe573b3db026036d0b4a02b5  verify-job.log
```
