# Branch archive

Record of every branch that existed on 2026-12-03, before the repository was consolidated onto `main`. Each branch's tip
commit is kept as a tag named `archive/<branch>`, so nothing is lost when the branch is deleted:
`git fetch origin tag archive/<branch>` restores it.

Result branches (`bench-results-*`, `rtt-study-*`, `independence-*`, `crosslayer-*`) were written by CI because workflow
artifacts could not be downloaded from the working sandbox. Their full contents were copied into `assets/` and checked file by
file against the branch (same git blob hash for every file; only private key files were left out, and none were present).

| Branch | Tip commit | Tag | Contents now in |
|---|---|---|---|
| `bench-results-47100584069-clean` | `f4d12c9d5f3a` | `archive/bench-results-47100584069-clean` | `assets/tests/test-2/polluted-run-47100584069/` |
| `bench-results-47103485067-clean` | `deb3654d4bf1` | `archive/bench-results-47103485067-clean` | `assets/tests/test-2/run-47103485067/` |
| `bench-results-47103485067-lossy` | `6fc0b1b179a0` | `archive/bench-results-47103485067-lossy` | `assets/tests/test-2/run-47103485067/` |
| `bench-results-47103485067-wan` | `4615a9190b7b` | `archive/bench-results-47103485067-wan` | `assets/tests/test-2/run-47103485067/` |
| `crosslayer-47124448792-j0.5` | `9fd2a757f58e` | `archive/crosslayer-47124448792-j0.5` | `assets/research-runs/crosslayer-47124448792/` |
| `crosslayer-47124448792-j2` | `2431f783ff88` | `archive/crosslayer-47124448792-j2` | `assets/research-runs/crosslayer-47124448792/` |
| `crosslayer-47125694776-j0.5` | `6d5e262e1687` | `archive/crosslayer-47125694776-j0.5` | `assets/research-runs/crosslayer-47125694776/` |
| `crosslayer-47125694776-j2` | `46bff50cfa49` | `archive/crosslayer-47125694776-j2` | `assets/research-runs/crosslayer-47125694776/` |
| `independence-47112999732` | `c381ffec5b3b` | `archive/independence-47112999732` | `assets/research-runs/independence-47112999732/` |
| `independence-47116806993` | `98d09565d3c8` | `archive/independence-47116806993` | `assets/research-runs/independence-47116806993/` |
| `independence-47120282798` | `123aec315331` | `archive/independence-47120282798` | `assets/research-runs/independence-47120282798/` |
| `independence-47124448494` | `4e497f5e6dc6` | `archive/independence-47124448494` | `assets/research-runs/independence-47124448494/` |
| `operational-prototype` | `7f3e2d4a4c21` | `archive/operational-prototype` | merged into `main`; PR #29 |
| `operational-prototype-pending` | `7f3e2d4a4c21` | `archive/operational-prototype-pending` | merged into `main` (same commit as `operational-prototype`) |
| `research/endpoint-path-evidence` | `3004359317ac` | `archive/research/endpoint-path-evidence` | merged into `main` |
| `rtt-study-47110662166-j0.2` | `3980f0743da1` | `archive/rtt-study-47110662166-j0.2` | `assets/research-runs/rtt-study-47110662166/` |
| `rtt-study-47110662166-j1` | `f35f37180a6e` | `archive/rtt-study-47110662166-j1` | `assets/research-runs/rtt-study-47110662166/` |
| `rtt-study-47110662166-j3` | `0a2173af6c82` | `archive/rtt-study-47110662166-j3` | `assets/research-runs/rtt-study-47110662166/` |
| `rtt-study-47112999271-j0.2` | `99c4b6f47b0b` | `archive/rtt-study-47112999271-j0.2` | `assets/research-runs/rtt-study-47112999271/` |
| `rtt-study-47112999271-j1` | `39b9b7a93bf5` | `archive/rtt-study-47112999271-j1` | `assets/research-runs/rtt-study-47112999271/` |
| `rtt-study-47112999271-j3` | `ef2aa44fd501` | `archive/rtt-study-47112999271-j3` | `assets/research-runs/rtt-study-47112999271/` |
| `rtt-study-47116807023-j0.2` | `f13a05590ca7` | `archive/rtt-study-47116807023-j0.2` | `assets/research-runs/rtt-study-47116807023/` |
| `rtt-study-47116807023-j1` | `1aa720dd39f4` | `archive/rtt-study-47116807023-j1` | `assets/research-runs/rtt-study-47116807023/` |
| `rtt-study-47116807023-j3` | `b468f7e571b5` | `archive/rtt-study-47116807023-j3` | `assets/research-runs/rtt-study-47116807023/` |
| `rtt-study-47124448465-j0.2-normal` | `2a40abc1e354` | `archive/rtt-study-47124448465-j0.2-normal` | `assets/research-runs/rtt-study-47124448465/` |
| `rtt-study-47124448465-j0.2-pareto` | `b5c4f7c955b9` | `archive/rtt-study-47124448465-j0.2-pareto` | `assets/research-runs/rtt-study-47124448465/` |
| `rtt-study-47124448465-j1-normal` | `6d7dd36ad8fd` | `archive/rtt-study-47124448465-j1-normal` | `assets/research-runs/rtt-study-47124448465/` |
| `rtt-study-47124448465-j1-pareto` | `8eda4c0e0ad6` | `archive/rtt-study-47124448465-j1-pareto` | `assets/research-runs/rtt-study-47124448465/` |
| `rtt-study-47124448465-j3-normal` | `836731779ea0` | `archive/rtt-study-47124448465-j3-normal` | `assets/research-runs/rtt-study-47124448465/` |
| `rtt-study-47124448465-j3-pareto` | `82fa0e4cf406` | `archive/rtt-study-47124448465-j3-pareto` | `assets/research-runs/rtt-study-47124448465/` |
