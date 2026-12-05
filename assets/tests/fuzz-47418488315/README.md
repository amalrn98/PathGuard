# Fuzz run 47418488315 (2026-12-04 to 2026-12-05): long fuzzing, six targets

Workflow `fuzz.yml`, dispatched with `seconds=19800` (5.5 hours per target), on commit
`4b01c8318983904f54f713479edffa2253f5c42c`. Test bed: GitHub-hosted `ubuntu-latest` runners (4 vCPU, AMD EPYC 7763),
`rustc 1.102.0-nightly (5989b83b1 2026-12-03)`, cargo-fuzz with libFuzzer, `-rss_limit_mb=1024`. Each target ran on its
own runner from about 20:26 to 01:56 UTC. Run: https://github.com/amalrn98/PathGuard/actions/runs/47418488315.

This is the first long run of `key_files` (identity, encrypted identity, revocation and allow-list files) and the first
long run of the other five targets since the wire-format freeze added the signed extension block and payload padding.

Each subdirectory is a copy of the run's `fuzz-47418488315-<target>` branch, made with `git archive`. Every file was
checked against the branch by blob hash (all match).

Files per target: `environment.txt` (commit, toolchain, CPU, start, end, exit code, corpus size), `final-stats.txt`
(libFuzzer `-print_final_stats`), `fuzz-log-excerpt.txt` (first 100 and last 400 log lines), `fuzz-findings.txt` (every
crash, leak, timeout, OOM or panic line; empty means none).

## Results

| Target | Exit | Executions | Exec/s | New units | Final coverage (cov / ft) | Corpus files | Peak RSS (MB) | Findings |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `message_decode` | 0 | 6,762,256,926 | 341,510 | 689 | 447 / 569 | 119 | 514 | none |
| `receiver_handle` | 0 | 2,996,992 | 151 | 415 | 2,149 / 2,738 | 138 | 402 | none |
| `policy_toml` | 0 | 71,458,242 | 3,608 | 122,580 | 1,776 / 4,554 | 6,089 | 837 | none |
| `canary_service_request` | 0 | 466,917,353 | 23,580 | 11,835 | 624 / 1,632 | 515 | 513 | none |
| `canary_scan` | 0 | 879,328,997 | 44,408 | 9,749 | 122 / 652 | 271 | 511 | none |
| `key_files` | 0 | 39,819,562 | 2,010 | 4,926 | 2,597 / 4,368 | 654 | 519 | none |

No target crashed, leaked, timed out or ran out of memory: all six exited 0 after the full 5.5 hours, every
`fuzz-findings.txt` is empty, no `crashes/` directory was published, and the log excerpts contain no sanitizer, panic,
timeout or out-of-memory line.

## Reading the numbers

- Compared with run 47335213266 (`assets/tests/fuzz-47335213266/`), `message_decode` and `receiver_handle` reach more
  coverage (447 against 357, and 2,149 against 2,075 edges): the extension block and padding added code to decode.
- `receiver_handle` stays slow (151 exec/s): each input builds a receiver and derives hybrid identity keys.
- `key_files` runs at 2,010 exec/s. It parses each input as an identity file (without a passphrase, so no Argon2id work
  runs; encrypted files stop after their parameters are range-checked), an allow-list and a revocation file; a revocation
  that parses must round-trip and be refused cleanly by a pin set. Why it is this slow was not profiled.
- `policy_toml` keeps adding units (122,580); the TOML parser has many small branches. A sign the target still
  explores, not of a fault.
- Corpora are not archived (only their file counts).

## Limits

No findings is evidence, not proof. Coverage-guided fuzzing explores the inputs its targets accept; it does not test
cryptographic correctness (vectors and the formal model do) or behaviour over a network.

## File hashes (SHA-256)

```text
dbd09c83a1b763b52bf268e5daa5a3fd48f896820178bddd3c9ea3c5839f44a0  ./canary_scan/environment.txt
c30e7248a0cb7c4a4844270f2298178131e5cef126adb8019410b3e46bcd9df9  ./canary_scan/final-stats.txt
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  ./canary_scan/fuzz-findings.txt
6e08a6c5a7080b8ce10b277b163a20eaca6d2500b4400e5682bc17724c8dd3e7  ./canary_scan/fuzz-log-excerpt.txt
76384c0f6c23ec12ae22f96fbe48dd70e510db19cfade68e8db6ade6b3ebb2d0  ./canary_service_request/environment.txt
7678890a64537779f119050f4cec50d5b7826091172850ea07a93a6687664fcf  ./canary_service_request/final-stats.txt
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  ./canary_service_request/fuzz-findings.txt
ebee0512c08b8e9657c686918ec6517f51fb1fd9ac6367f4e8be397d19ce8cfe  ./canary_service_request/fuzz-log-excerpt.txt
c46831cbc5b92d412a691a37c604e5c8cd7d27e724231e03cc12c181999d0964  ./key_files/environment.txt
562380a0b10928bb552269443d00da3586af87a6784354fde462d1d67ba1562a  ./key_files/final-stats.txt
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  ./key_files/fuzz-findings.txt
d8d49c26e72a842956d97f8d0ba2c4645229cd93071a7aff2f10cfaf5307f7ff  ./key_files/fuzz-log-excerpt.txt
a779200d721bd892a50217a03f82cd13d56cb9bf4a783847955e26deb60ffc27  ./message_decode/environment.txt
6c49939472c231130f3abc14fb3a1f5c67f2da6cc9b4f50c6b23cfa6a7a9d009  ./message_decode/final-stats.txt
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  ./message_decode/fuzz-findings.txt
133215047f472f2f39e22235f9e97f58e543a876a8303a139d6e0a159b82d0a4  ./message_decode/fuzz-log-excerpt.txt
54b86fc3b2915033f1d3656c4027da6c8f5eb310888f76e0715d83bfcd75310f  ./policy_toml/environment.txt
93f5e2f49ff299e26aa013061ab43e76d1643e4455839be3637afdafd643f05c  ./policy_toml/final-stats.txt
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  ./policy_toml/fuzz-findings.txt
f694d245e55c6bd4b00e95245d13fb08cc99f2001c5a958e87e26fe074417ddf  ./policy_toml/fuzz-log-excerpt.txt
58d0bb1aa1216224017d15d059f7022bc123a63e9642e3e993e1a3f65ee66708  ./receiver_handle/environment.txt
eaf7c9a0f29f0fb8cf9fd92cf170dc135e390b75a176c19ee7afb5f03bf0dd45  ./receiver_handle/final-stats.txt
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  ./receiver_handle/fuzz-findings.txt
e58258b7eb8162ada2420bdaa08deb088a8653cadbac32d409d064dfcdb4e357  ./receiver_handle/fuzz-log-excerpt.txt
```
