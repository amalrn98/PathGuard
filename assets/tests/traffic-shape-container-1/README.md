# Traffic shape, container run 1 (issue #23)

**Test bed: Claude Code session container (cloud), loopback.** Not a network: sizes are exact on any test bed; the
latencies are CPU time on a shared container and only show that padding adds no cost above that test bed's noise.

* Produced by `examples/traffic_shape.rs` (50 repetitions) and `testing/traffic/analyze_shape.py`, from branch
  `feat/payload-padding-23` (PR for #23), built from the branch's working tree, which matches the PR's first commit except for two lint-only edits to the example (a redundant `clone` removed, one line reformatted); neither changes its output.
* Policies `baseline` (no probes) and `balanced` (three interception probes with canary tokens), each with padding off
  and on (default buckets), payload sizes 0, 100, 255, 1000, 4097, 20000, 65536, 100000 and 262144 bytes.
* 1,800 sends, all delivered.

Files: `environment.txt` (toolchain, CPU), `progress.txt` (one line per cell), `trace.csv` (one row per message:
tag, request and reply frame bytes, start time, round-trip time), `summary.csv` (one row per cell), `analysis.md`
(tables). Write-up: `docs/TRAFFIC_ANALYSIS.md`.

Findings: with padding off the payload ciphertext is the data length + 17, so the exact length is visible; with padding
on only five sizes appear (the buckets 256, 1024, 16384, 65536 and the 262144 maximum among the sizes sent). Every other
message has a fixed size (hello 6636, ack 6499, probe 141, probe reply 77, payload ack 61, close 53 frame bytes).
Bandwidth overhead per whole send: +0.0% to +1.9% up to 1 KiB, up to +143% for a payload just above a bucket. Median
send times differ by up to about 1.4 ms in either direction between padding off and on, with no consistent sign.
