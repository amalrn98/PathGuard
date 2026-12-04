# Fuzz run 47335213266 (2026-12-04): long fuzzing, stage 1

Workflow `fuzz.yml`, dispatched with `seconds=19800` (5.5 hours per target), on commit
`c006af48149bf3062a3ee6d767c3ea59d35ea5d4`. Test bed: GitHub-hosted `ubuntu-latest` runners (4 vCPU, AMD EPYC 7763),
`rustc 1.102.0-nightly (5989b83b1 2026-12-03)`, cargo-fuzz with libFuzzer, `-rss_limit_mb=1024`. Each target ran on its
own runner from about 12:33 to 18:04 UTC.

Each subdirectory is a copy of the run's `fuzz-47335213266-<target>` branch, made with `git archive`. Every file was
checked against the branch by blob hash (all match). The branches are recorded in `assets/branch-archive.md`.

Files per target: `environment.txt` (commit, toolchain, CPU, start, end, exit code, corpus size), `final-stats.txt`
(libFuzzer `-print_final_stats`), `fuzz-log-excerpt.txt` (first 100 and last 400 log lines), `fuzz-findings.txt` (every
crash, leak, timeout, OOM or panic line; empty means none).

## Results

| Target | Exit | Executions | Exec/s | New units | Final coverage (cov / ft) | Corpus files | Peak RSS (MB) | Findings |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `message_decode` | 0 | 4,145,514,686 | 209,358 | 381 | 357 / 416 | 90 | 521 | none |
| `receiver_handle` | 0 | 4,066,560 | 205 | 314 | 2,075 / 2,614 | 117 | 403 | none |
| `policy_toml` | 0 | 67,845,559 | 3,426 | 119,194 | not in excerpt (see below) | 6,114 | 735 | none |
| `canary_service_request` | 0 | 790,035,820 | 39,898 | 13,087 | 657 / 2,151 | 597 | 525 | none |
| `canary_scan` | 0 | 723,363,023 | 36,531 | 7,629 | 122 / 651 | 253 | 509 | none |

No target crashed, leaked, timed out or ran out of memory: all five exited 0 after the full 5.5 hours, every
`fuzz-findings.txt` is empty and no `crashes/` directory was published.

## Reading the numbers

- `receiver_handle` is slow (205 exec/s). The target builds a fresh receiver for every input, deriving its identity
  keys from a fixed seed, and then runs `Receiver::handle`; the per-input key derivation is the likely cost (not
  profiled). 4 million executions is still far more than the 60-second CI runs reach.
- `policy_toml` added 119,194 units and ended with 6,114 corpus files. The TOML parser has many small branches and
  libFuzzer keeps finding inputs that touch new feature combinations. That is a sign the target is still exploring, not
  of a fault. Its final `cov:` line is not in the excerpt because the last 400 lines are libFuzzer's recommended-dictionary
  listing; the executions and new-unit counts come from `final-stats.txt`.
- The corpora themselves are not archived (only their file counts). A later run starts from the seed corpus again.

## Limits

No findings in 5.5 hours per target is evidence, not proof, of robustness: fuzzing finds inputs that reach new code, and
bugs on paths it did not reach remain possible. Coverage counts are libFuzzer's edge and feature counters for the
instrumented build, not line coverage of the source.
