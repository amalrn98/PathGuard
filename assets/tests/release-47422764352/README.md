# Release build check, run 47422764352

Test bed: **GitHub-hosted runners** (`ubuntu-latest` for x86_64, `ubuntu-24.04-arm` for aarch64), each build in
`rust:1.97.1-slim-bookworm` pinned by digest. Run: https://github.com/amalrn98/PathGuard/actions/runs/47422764352,
commit `54453c6`, 2026-12-04, event `pull_request`. Nothing was published (the publish job is skipped on pull
requests).

How this run came about: `release.yml` was committed to the packaging pull request (#77) **by mistake** in commit
`54453c6` and taken out again in `bfd0fa1`. The run is still a valid test of the build and comparison part of
the workflow as it was written then, so it is kept and labelled. Version in `Cargo.toml`: 0.1.0.

## Result: both builds of each target are identical

| Target | Build a (sha256) | Build b (sha256) |
|---|---|---|
| x86_64-unknown-linux-gnu | `a9a9d776c73fc0cfc32137539fb4b22a59b9ff9eac9f23c8e684d6fea81b3ed9` | identical |
| aarch64-unknown-linux-gnu | `ffd1881960c92202c5bf148da78f83c4399d47b287f50cfc3b651be1ced64a16` | identical |

Builds a and b of each target ran as separate jobs on separate runners. `file` reports a stripped, dynamically
linked PIE for x86-64 and for ARM aarch64. The x86_64 binary printed `pathguard 0.1.0`.

What this shows: two clean builds in the same pinned image, at the same path, give the same bytes. It does not show
independence from the image, the toolchain or crates.io (`docs/RELEASE.md` section 3).

A local check in the session container (Rust 1.97.0, not the release image) also gave two identical builds; not
archived, since it is a different toolchain.

## Files

Job logs fetched with `gh api repos/amalrn98/PathGuard/actions/jobs/<id>/logs` (verify 145356028592; builds
145355466933, 145355467040, 145355467804, 145355466872), ANSI colour codes removed. No key material. SHA-256:

```text
c4b3d71236f192c65941f404680cf0c81d00e5090ee0033d41d246e4b5d7b2cc  build-aarch64-a-job.log
37ba1d2f6b5861a3c8dc4e1861572c09d3708164b75d0a08e5905087e548bf51  build-aarch64-b-job.log
74238cac6400267568e51d5551d298d5f13064958ca0999976182c059460ee8a  build-x86_64-a-job.log
6c801f1a272f8bff428766ce1cbcb75085f969b147650e90995841781f8c5054  build-x86_64-b-job.log
1908e167968da098f2627e739b6b7347a4fd9f36abb49d2008141e8fab396789  verify-job.log
```
