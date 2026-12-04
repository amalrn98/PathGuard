# First image publication to GHCR, run 47424054391

Test bed: **GitHub-hosted runners** (`ubuntu-latest`, `ubuntu-24.04-arm`). Workflow `package.yml` on the push of
merge commit `6b755bd` (PR #77) to `main`, 2026-12-04. Run: https://github.com/amalrn98/PathGuard/actions/runs/47424054391.
Publishing the image is an owner decision (session 8, "Standing decisions").

## What happened

1. **Attempt 1.** The systemd job and both image smoke tests passed. arm64 pushed
   `sha-6b755bd...-arm64` first; amd64, pushing about a second later, got `denied` from the registry
   (`image-amd64-attempt1-job.log`, end). The multi-architecture job was skipped. Most likely cause: the package did
   not exist yet and both jobs tried to create it at once; the first push created it. **Negative result, kept.**
2. **Attempt 2.** `rerun-failed-jobs` rebuilt, re-tested and pushed amd64 (`image-amd64-attempt2-job.log`), then
   the multi-architecture job joined both (`manifest-job.log`). Every job passed. The arm64 job was not rerun; its
   log is `image-arm64-job.log`.

Later pushes go to an existing package, so the race should not recur; if it does, rerun the failed job.

## Published

| Tag | Digest |
|---|---|
| `ghcr.io/amalrn98/pathguard:sha-6b755bd33cfa9127e8f744ee425909000b4e0ded` and `:main` (index) | `sha256:e6a81c366bb40fa51260e2a83cfa595c66277ca9fe13f6f7436905c0c7dda027` |
| linux/amd64 manifest | `sha256:77afd903fb3c0089c13aa25a5c24fae07337af7c1964909c97cd59f73adf6907` |
| linux/arm64 manifest | `sha256:d8386852f384138e220d9a56279562ac1f4c19d443f7457cf60a625f8ce54908` |

The package is public: an anonymous token from `ghcr.io/token` fetched the arm64 manifest (HTTP 200) from the
session container, 2026-12-04.

The amd64 runner's Docker pushed an OCI index with a build attestation; the arm64 runner's Docker pushed a classic
Docker manifest. The runners use different image stores, which probably also explains the different image sizes
reported in `assets/tests/packaging-47422001019/`. Not investigated further.

## Files

Job logs fetched with `gh api repos/amalrn98/PathGuard/actions/jobs/<id>/logs`, ANSI colour codes removed. The
registry token is masked by GitHub in the logs. SHA-256:

```text
df86a6e2bd5b5c69fcbd10c0fd77d5ac45c6fe8533f724375e8d77c4f01ef50e  image-amd64-attempt1-job.log
536bf9f701bfb95a54693151155a62769bbecd0a83da5e4b4113074be15b5af3  image-amd64-attempt2-job.log
e4a3b93083cfe983e7b32d745cad9e0d406b3c0993968fdd850fea75005b04c2  image-arm64-job.log
686e0767b9304a74917ffff4d0f7014be3d101e02199721c655afd31f4b9b45b  manifest-job.log
```
