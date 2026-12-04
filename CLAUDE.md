# Instructions for Claude Code on PathGuard

PathGuard is a Rust project at beta (since 2026-12-04, session 8; version 0.2.0-beta.1): a fail-closed, authenticated data transfer tool with a pinned receiver key,
a hybrid post-quantum handshake (protocol version 2) and decoy-based detection of active tampering. Owner: Amal Nair
(GitHub `amalrn98`). It is **not** an interception detector; keep every claim as narrow as the evidence.

## Start every session here

1. `docs/DEPLOYMENT_CHECKPOINT.md`: big picture, stage-1 checklist, progress estimate, workflows, standing decisions.
2. `docs/research/HANDOFF.md`, from "Start here" to the next `##` heading, then "Practical notes for the next session".
3. The open issue you work on, and its comments.
4. Evidence lives in `assets/` (`assets/README.md` is the index).

## Working agreement (owner)

- Decide implementation details yourself. Ask the owner only for strategic decisions (protocol behaviour, threat model,
  scope, anything that costs money or needs a signup).
- Zero cost: no payment cards, no paid services. Ask before any signup.
- Every change: a short branch off a freshly fetched `origin/main`, then a pull request opened as ready (not draft).
  `main` is protected (PR, `ci-success`, branch up to date).
- Before merging, post the details in the session: PR number and link, what changed, every check with its result,
  workflow runs and their status, anything left open. Then merge. The owner reviews afterwards and asks for changes.
- Branch hygiene after each merge: list remote branches; record every branch other than `main` that is not yet in
  `assets/branch-archive.md` (tip commit, where its contents went; for result branches a file-by-file blob-hash check
  against `assets/`), then delete it with `git push origin --delete <branch>`. Never delete unarchived or unmerged work.
  If deletion is refused, give the owner one `git push origin --delete ...` line.
- Test beds: GitHub Actions is the default and the fallback (workflows are `workflow_dispatch`; a new workflow file must be
  on `main` before it can be dispatched). Free local alternatives on your own machine are allowed and encouraged where they
  help (network namespaces with `tc netem`, local VMs or containers, two VMs with a real link). Label every result by what
  it is: namespace, local VM, or "via relay" for public tunnels. Never claim that a probe success proves a route is free of
  interception.
- Evidence: copy logs and results into `assets/` with a README, blob-hash checked. Keep negative and void runs, labelled.
  No private keys in the repository.
- No novelty claims without a documented prior-art comparison. Use Firecrawl alongside native web search for research.
- Keep `docs/DEPLOYMENT_CHECKPOINT.md` (with the progress estimate), `docs/research/HANDOFF.md` and `CHANGELOG.md` current
  as items finish. Update the handoff's "Start here" at the end of every session.
- Commit messages end with a `Co-Authored-By` line for Claude.

## Build and checks

```bash
cargo build --release --locked
cargo test --release --locked          # all must pass
cargo clippy --all-targets --locked -- -D warnings
cargo fmt --check
bash scripts/check-pinned-actions.sh   # every action pinned to a commit SHA
```

MSRV is 1.97 (tested by CI). Writing style for docs: plain, precise, no em dashes.
