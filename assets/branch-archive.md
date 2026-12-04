# Branch archive

Record of every branch that existed on 2026-12-03, before the repository was consolidated onto `main` (PR #30), and of
every branch deleted since (section "Session 3 deletions" at the end).

- Code branches (`operational-prototype`, `operational-prototype-pending`, `research/endpoint-path-evidence`) were merged into
  `main`, so all their commits remain in `main`'s history.
- Result branches (`bench-results-*`, `rtt-study-*`, `independence-*`, `crosslayer-*`) each held one commit written by CI, because
  workflow artifacts could not be downloaded from the working sandbox. Their full contents were copied into `assets/` and checked
  file by file against the branch (same git blob hash for every file; no private key files were present). Their tip commit id
  and message are kept below. Archive tags were not created: pushing tags is not permitted from the session that did this work.

| Branch | Tip commit | Tip commit message | Contents now in |
|---|---|---|---|
| `bench-results-47100584069-clean` | `f4d12c9d5f3a863462da528605907adc780f01cc` | Bench results: run 47100584069, profile clean, commit c5b13433f8d7828b3823d1d4ca0239b39511bd0e | `assets/tests/test-2/polluted-run-47100584069/` (verified file by file) |
| `bench-results-47103485067-clean` | `deb3654d4bf194e823e26c70156478ac7beee7ed` | Bench results: run 47103485067, profile clean, commit 7f16148f159fa0f0bab830fc37c3582626c5728e | `assets/tests/test-2/run-47103485067/` (verified file by file) |
| `bench-results-47103485067-lossy` | `6fc0b1b179a00cfdb2ed98da3aa264323a70595d` | Bench results: run 47103485067, profile lossy, commit 7f16148f159fa0f0bab830fc37c3582626c5728e | `assets/tests/test-2/run-47103485067/` (verified file by file) |
| `bench-results-47103485067-wan` | `4615a9190b7bd3da2e439481356c4449e8696da8` | Bench results: run 47103485067, profile wan, commit 7f16148f159fa0f0bab830fc37c3582626c5728e | `assets/tests/test-2/run-47103485067/` (verified file by file) |
| `crosslayer-47124448792-j0.5` | `9fd2a757f58e6079081be92fb4beb1fc6fc85215` | Cross-layer study results: run 47124448792, jitter 0.5 ms, commit 05d0c59ed71ba3376759cf6efc27db30781bd0fb | `assets/research-runs/crosslayer-47124448792/` (verified file by file) |
| `crosslayer-47124448792-j2` | `2431f783ff8858c5c07031ca1cd44c08d5fd197d` | Cross-layer study results: run 47124448792, jitter 2 ms, commit 05d0c59ed71ba3376759cf6efc27db30781bd0fb | `assets/research-runs/crosslayer-47124448792/` (verified file by file) |
| `crosslayer-47125694776-j0.5` | `6d5e262e1687e6bc4c6ab18b2711ac5e16282cc6` | Cross-layer study results: run 47125694776, jitter 0.5 ms, commit c2f83b8fca1e18d097fdd37a94919308dd452008 | `assets/research-runs/crosslayer-47125694776/` (verified file by file) |
| `crosslayer-47125694776-j2` | `46bff50cfa4979dbd67a61622dfa2ec1427fbc8f` | Cross-layer study results: run 47125694776, jitter 2 ms, commit c2f83b8fca1e18d097fdd37a94919308dd452008 | `assets/research-runs/crosslayer-47125694776/` (verified file by file) |
| `independence-47112999732` | `c381ffec5b3b6d4d41bed1193cbe71f36c21f3f4` | Independence study results: run 47112999732, commit 26d5c68aef62cdd1874e8d956ebdde86ef9357aa | `assets/research-runs/independence-47112999732/` (verified file by file) |
| `independence-47116806993` | `98d09565d3c8382b8260631673dcda9017437cdd` | Independence study results: run 47116806993, commit 928cf21a07e84b24506155c9e3212f5ef87134a5 | `assets/research-runs/independence-47116806993/` (verified file by file) |
| `independence-47120282798` | `123aec3153312cf983287d5ae710354e423fe07a` | Independence study results: run 47120282798, commit 62df7922464a22592539d391bd5c18e7177f3b4d | `assets/research-runs/independence-47120282798/` (verified file by file) |
| `independence-47124448494` | `4e497f5e6dc6285910b4454f173227e019f44367` | Independence study results: run 47124448494, commit 05d0c59ed71ba3376759cf6efc27db30781bd0fb | `assets/research-runs/independence-47124448494/` (verified file by file) |
| `operational-prototype` | `7f3e2d4a4c21935fce3d5050b0ba6d8a37e5fb1e` | testing: archive network bench run 47103485067 (clean, wan, lossy) and polluted run 47100584069 as test-2; update evaluation, roadmap, changelog, testing index | merged into `main` by #30; PR #29 closed as superseded |
| `operational-prototype-pending` | `7f3e2d4a4c21935fce3d5050b0ba6d8a37e5fb1e` | testing: archive network bench run 47103485067 (clean, wan, lossy) and polluted run 47100584069 as test-2; update evaluation, roadmap, changelog, testing index | merged into `main` by #30 (same commit as `operational-prototype`) |
| `research/endpoint-path-evidence` | `3004359317ac484b752db3d2baafd5b699855131` | research: handoff records operational-track state after session 2 | merged into `main` by #30; every commit is in `main`'s history |
| `rtt-study-47110662166-j0.2` | `3980f0743da198ee0f8ceb1ca1d358321c8c6a2b` | RTT study results: run 47110662166, jitter 0.2 ms, commit 46fc9340c25e816a6da68e81e06313fa5de3f77b | `assets/research-runs/rtt-study-47110662166/` (verified file by file) |
| `rtt-study-47110662166-j1` | `f35f37180a6e5f4983a3466f12fee2415a81929b` | RTT study results: run 47110662166, jitter 1 ms, commit 46fc9340c25e816a6da68e81e06313fa5de3f77b | `assets/research-runs/rtt-study-47110662166/` (verified file by file) |
| `rtt-study-47110662166-j3` | `0a2173af6c82ca393873e2cb3592af85f79cc6ff` | RTT study results: run 47110662166, jitter 3 ms, commit 46fc9340c25e816a6da68e81e06313fa5de3f77b | `assets/research-runs/rtt-study-47110662166/` (verified file by file) |
| `rtt-study-47112999271-j0.2` | `99c4b6f47b0ba8a78c2d9c4225ed6b3cb0788f24` | RTT study results: run 47112999271, jitter 0.2 ms, commit 26d5c68aef62cdd1874e8d956ebdde86ef9357aa | `assets/research-runs/rtt-study-47112999271/` (verified file by file) |
| `rtt-study-47112999271-j1` | `39b9b7a93bf5faddf770ed2b92b4a5a6d32b421b` | RTT study results: run 47112999271, jitter 1 ms, commit 26d5c68aef62cdd1874e8d956ebdde86ef9357aa | `assets/research-runs/rtt-study-47112999271/` (verified file by file) |
| `rtt-study-47112999271-j3` | `ef2aa44fd50129cbde6db8df7a20e58e2f1eb532` | RTT study results: run 47112999271, jitter 3 ms, commit 26d5c68aef62cdd1874e8d956ebdde86ef9357aa | `assets/research-runs/rtt-study-47112999271/` (verified file by file) |
| `rtt-study-47116807023-j0.2` | `f13a05590ca7e405a4f8f897751bf151b4b2aa82` | RTT study results: run 47116807023, jitter 0.2 ms, commit 928cf21a07e84b24506155c9e3212f5ef87134a5 | `assets/research-runs/rtt-study-47116807023/` (verified file by file) |
| `rtt-study-47116807023-j1` | `1aa720dd39f47522e873cb54b4b4ab03a18b9adb` | RTT study results: run 47116807023, jitter 1 ms, commit 928cf21a07e84b24506155c9e3212f5ef87134a5 | `assets/research-runs/rtt-study-47116807023/` (verified file by file) |
| `rtt-study-47116807023-j3` | `b468f7e571b5fd778e9fcd738d32d3b62d70feb9` | RTT study results: run 47116807023, jitter 3 ms, commit 928cf21a07e84b24506155c9e3212f5ef87134a5 | `assets/research-runs/rtt-study-47116807023/` (verified file by file) |
| `rtt-study-47124448465-j0.2-normal` | `2a40abc1e354ccbf3c339ac869092feee3a3fa40` | RTT study results: run 47124448465, jitter and distribution 0.2-normal, commit 05d0c59ed71ba3376759cf6efc27db30781bd0fb | `assets/research-runs/rtt-study-47124448465/` (verified file by file) |
| `rtt-study-47124448465-j0.2-pareto` | `b5c4f7c955b90d269bbbe07d8a2f3658ff1c0363` | RTT study results: run 47124448465, jitter and distribution 0.2-pareto, commit 05d0c59ed71ba3376759cf6efc27db30781bd0fb | `assets/research-runs/rtt-study-47124448465/` (verified file by file) |
| `rtt-study-47124448465-j1-normal` | `6d7dd36ad8fdf79c77a649df0063a313c838d51e` | RTT study results: run 47124448465, jitter and distribution 1-normal, commit 05d0c59ed71ba3376759cf6efc27db30781bd0fb | `assets/research-runs/rtt-study-47124448465/` (verified file by file) |
| `rtt-study-47124448465-j1-pareto` | `8eda4c0e0ad60e41046d609efd8fdc3747535745` | RTT study results: run 47124448465, jitter and distribution 1-pareto, commit 05d0c59ed71ba3376759cf6efc27db30781bd0fb | `assets/research-runs/rtt-study-47124448465/` (verified file by file) |
| `rtt-study-47124448465-j3-normal` | `836731779ea0fdc68d67d696281d7a434b5df3ae` | RTT study results: run 47124448465, jitter and distribution 3-normal, commit 05d0c59ed71ba3376759cf6efc27db30781bd0fb | `assets/research-runs/rtt-study-47124448465/` (verified file by file) |
| `rtt-study-47124448465-j3-pareto` | `82fa0e4cf4069aa533802d94d997bfa4b58639ab` | RTT study results: run 47124448465, jitter and distribution 3-pareto, commit 05d0c59ed71ba3376759cf6efc27db30781bd0fb | `assets/research-runs/rtt-study-47124448465/` (verified file by file) |


## Session 3 deletions (2026-12-04)

All remaining branches except `main` were deleted by the owner on 2026-12-04, after the agent session checked each one:
a result branch only if every file in it is in `assets/` with the same git blob hash, inside the folder of the same run;
any other branch only if its tip commit is in `main`'s history. All 69 passed. Since then `main` is the only branch, and
workflows are started by hand on short branches off `main` (PR #38). The PR branches `fix/transport-split-noise` (#37) and
`chore/main-only` (#38) were deleted automatically on merge.

| Branch | Tip commit | Contents now in |
|---|---|---|
| `assets-test-3` | `b5f878f01a818a3c4e67640c281c7a5bf2ad05c4` | commits in `main` history (tip is an ancestor of `main`) |
| `bench-results-47100584069-clean` | `f4d12c9d5f3a863462da528605907adc780f01cc` | `assets/tests/test-2/` (verified file by file) |
| `bench-results-47103485067-clean` | `deb3654d4bf194e823e26c70156478ac7beee7ed` | `assets/tests/test-2/` (verified file by file) |
| `bench-results-47103485067-lossy` | `6fc0b1b179a00cfdb2ed98da3aa264323a70595d` | `assets/tests/test-2/` (verified file by file) |
| `bench-results-47103485067-wan` | `4615a9190b7bd3da2e439481356c4449e8696da8` | `assets/tests/test-2/` (verified file by file) |
| `bench-results-47131782284-clean` | `5b0d0e6ed88a0f39e7556a3bc72d06538179154a` | `assets/tests/test-3/` (verified file by file) |
| `bench-results-47131782284-lossy` | `4fa1568207eba00bc7bf7a74a11eff1e6901b4f4` | `assets/tests/test-3/` (verified file by file) |
| `bench-results-47131782284-wan` | `6fb6707ef0e9f07dfe0e70617a0db8a442394d63` | `assets/tests/test-3/` (verified file by file) |
| `bench-results-47136952750-clean` | `ffcf70d2b69b63f1fccacaeabd2258112efd8912` | `assets/tests/test-4/` (verified file by file) |
| `bench-results-47136952750-lossy` | `57e3bd5b6f1c1869b780d58711a90fb9c256470f` | `assets/tests/test-4/` (verified file by file) |
| `bench-results-47136952750-wan` | `34964b85047e436c59c5237e9bf35000711f4865` | `assets/tests/test-4/` (verified file by file) |
| `bench-results-47180138931-clean-multi` | `eccf1bd807ad59990611e2514167a67d519e4805` | `assets/tests/test-5/` (verified file by file) |
| `bench-results-47180138931-clean-multi-shared` | `8c22dfce867c4cb97a80d9a168361037ac51fa8c` | `assets/tests/test-5/` (verified file by file) |
| `bench-results-47180138931-clean-single` | `5d52cb74a85c3038e7e5b0afd33fa02238071b42` | `assets/tests/test-5/` (verified file by file) |
| `bench-results-47183850741-clean-single` | `180f01256bd2d557b5235d4613e587c7497dfb8c` | `assets/tests/test-5/` (verified file by file) |
| `bench-results-47183850741-wan-single` | `f9e813afe28c9b80beaaed4947d952de03e99ea2` | `assets/tests/test-5/` (verified file by file) |
| `bench-results-47186394300-clean-multi` | `9737b0341ee2d0fb4a953ae4ed16e888eb6115b3` | `assets/tests/test-5/` (verified file by file) |
| `bench-results-47186394300-clean-multi-shared` | `758cb7b16f7caec480c3e9eea9ac79d396226568` | `assets/tests/test-5/` (verified file by file) |
| `bench-results-47186394300-clean-single` | `1d6db345a677cb8edfab4ac260192d43c955318d` | `assets/tests/test-5/` (verified file by file) |
| `bench-results-47186394300-lossy-multi` | `165f76e4f630f4ef0b8c0ed5b1b9c9d9b2a9bc3b` | `assets/tests/test-5/` (verified file by file) |
| `bench-results-47186394300-lossy-multi-shared` | `51770f98fd8812243d2433b14c20b4098cf36d33` | `assets/tests/test-5/` (verified file by file) |
| `bench-results-47186394300-lossy-single` | `1d653f1f6f6f37cd56294f7c037e470025f09021` | `assets/tests/test-5/` (verified file by file) |
| `bench-results-47186394300-wan-multi` | `d1b920749756aa82e989d57e65ae8b2ffd5f7017` | `assets/tests/test-5/` (verified file by file) |
| `bench-results-47186394300-wan-multi-shared` | `d18001f32c673b5a3a363852a5e0004ea1980652` | `assets/tests/test-5/` (verified file by file) |
| `bench-results-47186394300-wan-single` | `f47e7449f6e6fb57ce49dc8d3f583b55c086cb1a` | `assets/tests/test-5/` (verified file by file) |
| `bench-results-47186479291-clean-single` | `82e00aeeb870d214ce9fe3ba80339779354bc2d1` | `assets/tests/test-5/` (verified file by file) |
| `bench-results-47186479291-lossy-single` | `a5515fd84cec7d2d7786be61f3f191e85ed57898` | `assets/tests/test-5/` (verified file by file) |
| `bench-results-47186479291-wan-single` | `a91bc53750fe3f16b907acd072c9faba5e14ddae` | `assets/tests/test-5/` (verified file by file) |
| `consolidate` | `dc5b307f22ad4ef4d535d52fc0e1504b9ca020e5` | commits in `main` history (tip is an ancestor of `main`) |
| `crosslayer-47124448792-j0.5` | `9fd2a757f58e6079081be92fb4beb1fc6fc85215` | `assets/research-runs/crosslayer-47124448792/` (verified file by file) |
| `crosslayer-47124448792-j2` | `2431f783ff8858c5c07031ca1cd44c08d5fd197d` | `assets/research-runs/crosslayer-47124448792/` (verified file by file) |
| `crosslayer-47125694776-j0.5` | `6d5e262e1687e6bc4c6ab18b2711ac5e16282cc6` | `assets/research-runs/crosslayer-47125694776/` (verified file by file) |
| `crosslayer-47125694776-j2` | `46bff50cfa4979dbd67a61622dfa2ec1427fbc8f` | `assets/research-runs/crosslayer-47125694776/` (verified file by file) |
| `crosslayer-47136952637-j0.5` | `5f8b23c2486f009bf31e7a9b9c2ccf06df51c4c9` | `assets/research-runs/crosslayer-47136952637/` (verified file by file) |
| `crosslayer-47136952637-j2` | `f010132abcba154346d70a6109268e66787b9bc7` | `assets/research-runs/crosslayer-47136952637/` (verified file by file) |
| `crosslayer-47180144274-j0.5` | `d3840d29f1ffa522d52e00ae1af87d55cdc68534` | `assets/research-runs/crosslayer-47180144274/` (verified file by file) |
| `crosslayer-47180144274-j2` | `ef63f8917eaad23376ec56158f88f80c79334c06` | `assets/research-runs/crosslayer-47180144274/` (verified file by file) |
| `deployment-checkpoint` | `b240273459b09725400b71e4620126273a2fe07e` | commits in `main` history (tip is an ancestor of `main`) |
| `dev` | `fd88f88355d9c1c423971f7e2afa31801de46652` | commits in `main` history (tip is an ancestor of `main`) |
| `fix/issues-18-27` | `19e70b4f2f23d7f3b9a5d61f2d7e428ba55a5ddf` | commits in `main` history (tip is an ancestor of `main`) |
| `handoff-session-2` | `d66ca8d7faeda1151efdeb038e42f62f7bd2df0d` | commits in `main` history (tip is an ancestor of `main`) |
| `independence-47112999732` | `c381ffec5b3b6d4d41bed1193cbe71f36c21f3f4` | `assets/research-runs/independence-47112999732/` (verified file by file) |
| `independence-47116806993` | `98d09565d3c8382b8260631673dcda9017437cdd` | `assets/research-runs/independence-47116806993/` (verified file by file) |
| `independence-47120282798` | `123aec3153312cf983287d5ae710354e423fe07a` | `assets/research-runs/independence-47120282798/` (verified file by file) |
| `independence-47124448494` | `4e497f5e6dc6285910b4454f173227e019f44367` | `assets/research-runs/independence-47124448494/` (verified file by file) |
| `operational-prototype` | `7f3e2d4a4c21935fce3d5050b0ba6d8a37e5fb1e` | commits in `main` history (tip is an ancestor of `main`) |
| `operational-prototype-pending` | `7f3e2d4a4c21935fce3d5050b0ba6d8a37e5fb1e` | commits in `main` history (tip is an ancestor of `main`) |
| `research/endpoint-path-evidence` | `3004359317ac484b752db3d2baafd5b699855131` | commits in `main` history (tip is an ancestor of `main`) |
| `rtt-study-47110662166-j0.2` | `3980f0743da198ee0f8ceb1ca1d358321c8c6a2b` | `assets/research-runs/rtt-study-47110662166/` (verified file by file) |
| `rtt-study-47110662166-j1` | `f35f37180a6e5f4983a3466f12fee2415a81929b` | `assets/research-runs/rtt-study-47110662166/` (verified file by file) |
| `rtt-study-47110662166-j3` | `0a2173af6c82ca393873e2cb3592af85f79cc6ff` | `assets/research-runs/rtt-study-47110662166/` (verified file by file) |
| `rtt-study-47112999271-j0.2` | `99c4b6f47b0ba8a78c2d9c4225ed6b3cb0788f24` | `assets/research-runs/rtt-study-47112999271/` (verified file by file) |
| `rtt-study-47112999271-j1` | `39b9b7a93bf5faddf770ed2b92b4a5a6d32b421b` | `assets/research-runs/rtt-study-47112999271/` (verified file by file) |
| `rtt-study-47112999271-j3` | `ef2aa44fd50129cbde6db8df7a20e58e2f1eb532` | `assets/research-runs/rtt-study-47112999271/` (verified file by file) |
| `rtt-study-47116807023-j0.2` | `f13a05590ca7e405a4f8f897751bf151b4b2aa82` | `assets/research-runs/rtt-study-47116807023/` (verified file by file) |
| `rtt-study-47116807023-j1` | `1aa720dd39f47522e873cb54b4b4ab03a18b9adb` | `assets/research-runs/rtt-study-47116807023/` (verified file by file) |
| `rtt-study-47116807023-j3` | `b468f7e571b5fd778e9fcd738d32d3b62d70feb9` | `assets/research-runs/rtt-study-47116807023/` (verified file by file) |
| `rtt-study-47124448465-j0.2-normal` | `2a40abc1e354ccbf3c339ac869092feee3a3fa40` | `assets/research-runs/rtt-study-47124448465/` (verified file by file) |
| `rtt-study-47124448465-j0.2-pareto` | `b5c4f7c955b90d269bbbe07d8a2f3658ff1c0363` | `assets/research-runs/rtt-study-47124448465/` (verified file by file) |
| `rtt-study-47124448465-j1-normal` | `6d7dd36ad8fdf79c77a649df0063a313c838d51e` | `assets/research-runs/rtt-study-47124448465/` (verified file by file) |
| `rtt-study-47124448465-j1-pareto` | `8eda4c0e0ad60e41046d609efd8fdc3747535745` | `assets/research-runs/rtt-study-47124448465/` (verified file by file) |
| `rtt-study-47124448465-j3-normal` | `836731779ea0fdc68d67d696281d7a434b5df3ae` | `assets/research-runs/rtt-study-47124448465/` (verified file by file) |
| `rtt-study-47124448465-j3-pareto` | `82fa0e4cf4069aa533802d94d997bfa4b58639ab` | `assets/research-runs/rtt-study-47124448465/` (verified file by file) |
| `rtt-study-47136952797-j0.2-normal` | `c95002209022692593781a976b38581f720201f1` | `assets/research-runs/rtt-study-47136952797/` (verified file by file) |
| `rtt-study-47136952797-j0.2-pareto` | `690d8f82ae2978b9a664c9728e6fe9027e935959` | `assets/research-runs/rtt-study-47136952797/` (verified file by file) |
| `rtt-study-47136952797-j1-normal` | `3c2320e3aa917f2df390ef241fc1cb0e0a003512` | `assets/research-runs/rtt-study-47136952797/` (verified file by file) |
| `rtt-study-47136952797-j1-pareto` | `40b98b145077c49237c2517a80b417fec9698a3c` | `assets/research-runs/rtt-study-47136952797/` (verified file by file) |
| `rtt-study-47136952797-j3-normal` | `4029c687622916a918ee8dd012335a6c6bdcf193` | `assets/research-runs/rtt-study-47136952797/` (verified file by file) |
| `rtt-study-47136952797-j3-pareto` | `3571baf8663adf5966512437aa638af650025b3c` | `assets/research-runs/rtt-study-47136952797/` (verified file by file) |

## Session 4 (2026-12-04)

| Branch | Tip commit | Check | Deleted |
|---|---|---|---|
| `feat/pq-version-negotiation` (PR #41) | `5c82614199135f20ebb70173862e32359f5e917f` | Tip is in `main`'s history (merge `5ec545c`) | Automatically on merge |
| `feat/pq-hybrid-kem` (PR #42) | `08d5d3f` (rebased tip; merge `c7de408`) | Tip is in `main`'s history | Automatically on merge |
| `feat/pq-hybrid-sig` (PR #43) | `f1c9f9f` is the merge; branch tip in `main`'s history | Tip is in `main`'s history | Automatically on merge |
| `handshake-cost-47277848506` | `7235a47f60262ea8a3fb9a05b27ea5cc38392c77` | Every file blob-identical to `assets/tests/handshake-cost-47277848506/` | Owner, 2026-12-04 |
| `chore/dos-budget-26` (PR #44) | `516e3e9` (merge `c2e0c34`) | Tip is in `main`'s history | Automatically on merge |
| `fix/handshake-fairness-26` (PR #45) | `72daa28` (merge `b3b16d3`) | Tip is in `main`'s history | Automatically on merge |
| `test/dos-load-26` (PR #46) | `2ff144e` (merge `3d14044`) | Tip is in `main`'s history | Automatically on merge |
| `dflood-47286893390-clean` | `246a4415694f9c0ef7d0886afc4db143594e9bfa` | Every file blob-identical to `assets/tests/dflood-47286893390/clean/` | Owner, 2026-12-04 |
| `dflood-47286893390-wan` | `81a782c8ee304e3da908dffdd36c915ef60ff2e7` | Every file blob-identical to `assets/tests/dflood-47286893390/wan/` | Owner, 2026-12-04 |
| `dflood-47288315141-clean` | `387c76c4d294e7c9bcf04579c4499add812b41fa` | Every file blob-identical to `assets/tests/dflood-47288315141/clean/` | Owner, 2026-12-04 |
| `dflood-47288315141-wan` | `a635187c0a2f529dce76dbc4eab0b9b0fb0afa77` | Every file blob-identical to `assets/tests/dflood-47288315141/wan/` | Owner, 2026-12-04 |
| `dflood-47288737813-clean` | `92a01d3be8f45840015818b9aed817747b4fa78b` | Every file blob-identical to `assets/tests/dflood-47288737813/clean/` | Owner, 2026-12-04 |
| `dflood-47288737813-wan` | `99b544969c278ac58598c646a588a14b8cca2097` | Every file blob-identical to `assets/tests/dflood-47288737813/wan/` | Owner, 2026-12-04 |
| `dflood-47290039294-clean` | `df04f8b79e7b7ab0d12a905f4050d7122d5d67c1` | Every file blob-identical to `assets/tests/dflood-47290039294/clean/` | Owner, 2026-12-04 |
| `dflood-47290039294-wan` | `5f2daced54428661509df67a28493bf3f3f53eee` | Every file blob-identical to `assets/tests/dflood-47290039294/wan/` | Owner, 2026-12-04 |
| `chore/dflood-run-26` (PR #47) | `9c5e3b7` (merge `4c81c6f`) | Tip is in `main`'s history | Automatically on merge |

After session 4 (2026-12-04) the owner deleted every branch except `main`; checked by listing the remote: only `refs/heads/main` remains.

## Session 5 (2026-12-04, issue #22)

Result branches of `wan-measure.yml`. Each was copied whole into `assets/tests/` and checked file by file (same git blob
hash for every file; no key files present). The PR branches of #50 to #53 were deleted by GitHub on merge; their tips are in
`main`'s history.

| Branch | Tip commit | Check | Contents now in |
|---|---|---|---|
| `wan-47313257032` | `7a18fc349d04277d8fd0e7dcde231f29ae95bb33` | 495 files blob-identical | `assets/tests/wan-47313257032/` |
| `wan-47318526389` | `7b2157c6a88276b0ef689b59ff5307ab3184a7b7` | 2,818 files blob-identical | `assets/tests/wan-47318526389/` |
| `wan-47318655055` | `7843f4d56609205880bde97764803904b637602f` | 433 files blob-identical | `assets/tests/wan-47318655055/` |
| `wan-47324211903` | `52da3c0d267c39bebd011bb37ef6b151c0a0deab` | 868 files blob-identical | `assets/tests/wan-47324211903/` |
| `feat/wan-harness-22` (PR #50), `fix/wan-tunnel-diag-22` (#51), `fix/wan-capture-void-22` (#52), `fix/wan-pinggy-pin-22` (#53) | merges `965a4c5`, `2ff233a`, `50bf0f0`, `8374e77` | Tips in `main`'s history | Automatically on merge |

## Session 6 (2026-12-04, issues #54, #22)

| Branch | Tip commit | Check | Contents now in |
|---|---|---|---|
| `wan-47333799602` | `e841566dd4bb948ce7fa629d541a777005a33747` | 904 files blob-identical; no key files | `assets/tests/wan-47333799602/` |
| `fix/canary-taint-54` (PR #57) | merge `7e5a51d` | Tip in `main`'s history | Deleted by the owner |
| `ci/long-fuzz` (PR #58), `test/geo-harness` (PR #59) | merges `c006af4`, `73f5fc4` | Tips in `main`'s history | Deleted by GitHub on merge (not listed by `git ls-remote` after the merges) |
| `geo-geo1` | `7ff958c02767482c1b560fe15256d3acc61eec37` | 345 files blob-identical; no key files | `assets/tests/geo-geo1/` |
| `evidence/wan-47333799602` (PR #60), `evidence/geo1` (PR #62) | merges `e4d6ed2`, `24fef59` | Tips in `main`'s history | `evidence/wan-47333799602` deleted by GitHub on merge; `evidence/geo1` deleted (not listed by `git ls-remote` after PR #61) |
| `formal/proverif-handshake` (PR #61) | merge `c9c2396` | Tip in `main`'s history | Deleted by GitHub on merge |
| `feat/canary-journal-25` (PR #63) | merge `acdd9a3` | Tip in `main`'s history | Deleted by GitHub on merge |
| `docs/session6-wrap` (PR #64) | merge `68cedff` | Tip in `main`'s history | Deleted by GitHub on merge |
| `fuzz-47335213266-canary_scan` | `71f9be327146959a3c1a5803b930395a77b43cf4` | 4 files blob-identical; no crash files | `assets/tests/fuzz-47335213266/canary_scan/` |
| `fuzz-47335213266-canary_service_request` | `b152c3c94357c8d67dd739948debee5d032034a3` | 4 files blob-identical; no crash files | `assets/tests/fuzz-47335213266/canary_service_request/` |
| `fuzz-47335213266-message_decode` | `8e8579d993f941f2ae406f6979728b416625ff8f` | 4 files blob-identical; no crash files | `assets/tests/fuzz-47335213266/message_decode/` |
| `fuzz-47335213266-policy_toml` | `6b2338e3bf9b4489376d04081942aa2f7d7e3ed0` | 4 files blob-identical; no crash files | `assets/tests/fuzz-47335213266/policy_toml/` |
| `fuzz-47335213266-receiver_handle` | `861ef177d69c48b1017d7b3db49001d64b37c720` | 4 files blob-identical; no crash files | `assets/tests/fuzz-47335213266/receiver_handle/` |
| `evidence/fuzz-47335213266` (PR #65), `docs/alpha-audit-session7` (PR #66) | merges `d8a3e4f`, `f5556b7` | Tips in `main`'s history | Deleted by GitHub on merge (only `main` listed by `git ls-remote` afterwards) |

## Session 7 (2026-12-04)

| Branch | Tip commit | Check | Contents now in |
|---|---|---|---|
| `docs/branch-archive-65-66` (PR #67) | merge `4a0a6c1` | Tip in `main`'s history | Deleted by GitHub on merge |
| `docs/stage2-decisions` (PR #68) | merge `1a2e8a5` | Tip in `main`'s history | Deleted by GitHub on merge |
| `feat/payload-padding-23` (PR #69) | merge `2b7611b` | Tip in `main`'s history | Deleted by GitHub on merge |
| `traffic-shape-47406656326` | `f4ed2349bba185103779ec1ebe462fd120d1d708` | 5 files blob-identical; no key files | `assets/tests/traffic-shape-47406656326/` |
| `evidence/traffic-shape-47406656326` (PR #70) | merge `b0d0b70` | Tip in `main`'s history | Deleted by GitHub on merge |
| `feat/wire-freeze` (PR #71) | merge `e8e66ab` | Tip in `main`'s history | Deleted by GitHub on merge |
| `feat/key-management` (PR #72) | merge `c4b0fdf` | Tip in `main`'s history | Deleted by GitHub on merge |
| `docs/operational-limits` (PR #73) | merge `3b63393` | Tip in `main`'s history | Deleted by GitHub on merge |
| `docs/session7-close` (PR #74) | merge `4b01c83` | Tip in `main`'s history | Deleted by GitHub on merge |
| `docs/session8-decisions` (PR #75) | merge `31e8c35` | Tip in `main`'s history | Deleted by GitHub on merge |
| `feat/recv-service` (PR #76) | merge `3962df0` | Tip in `main`'s history | Deleted by GitHub on merge |
| `feat/packaging` (PR #77) | merge `6b755bd` | Tip in `main`'s history | Deleted by GitHub on merge |
| `feat/release-process` (PR #81) | merge `08cebdf` | Tip in `main`'s history | Deleted by GitHub on merge |
