# Traffic shape, GitHub Actions run 47406656326 (issue #23)

**Test bed: GitHub-hosted runner (4 vCPU, Intel Xeon Platinum 8573C), loopback.** Not a network: sizes are exact on any
test bed; latencies are CPU and loopback time.

* Workflow `traffic-shape.yml`, dispatched on `main` at commit `2b7611b` (PR #69 merged), input `reps` 50.
* Result branch `traffic-shape-47406656326` (tip `f4ed2349bba185103779ec1ebe462fd120d1d708`), copied here with
  `git archive`; all 5 files blob-identical to the branch (`git hash-object` against `git ls-tree`). No key files.
* Same harness as `../traffic-shape-container-1/`: policies `baseline` and `balanced`, padding off and on, nine payload
  sizes from 0 to 262144 bytes. 1,800 sends, all delivered.

Files: `environment.txt`, `progress.txt`, `trace.csv` (one row per message), `summary.csv` (one row per cell),
`analysis.md` (tables). Write-up: `docs/TRAFFIC_ANALYSIS.md`.

Findings:
* Every frame size equals the container run's: padding off exposes the exact payload length (ciphertext = data + 17);
  padding on exposes only the bucket. Other messages have fixed sizes (hello 6636, ack 6499, probe 141, probe reply 77,
  payload ack 61, close 53 frame bytes).
* Bandwidth per whole send: +0.0% to +1.9% up to 1 KiB; +68% to +70% at 4097 B; +134% to +137% at 20,000 B; +142% to
  +143% at 100,000 B; +0.0% at bucket sizes.
* Latency (median of 50 whole sends): padding 100,000 B to 262,144 B adds about 1 ms (baseline 3.66 to 4.62 ms,
  balanced 3.78 to 4.93 ms). In the other cells the difference is within about 0.8 ms either way, with no consistent
  sign. Loopback only: on a real link the extra bytes cost transfer time at the link's rate.
* Observer timing (`balanced`, median): hello at 0.80 ms, three probes at 2.62, 2.75 and 2.85 ms, payload at 3.09 ms,
  close at 3.41 ms.
