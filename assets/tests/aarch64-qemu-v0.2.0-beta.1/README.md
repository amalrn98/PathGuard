# aarch64 release binary executed, v0.2.0-beta.1

The release workflow that built `v0.2.0-beta.1` checked the aarch64 binary with `file` only; it never executed it.
Since #88 each build job runs its binary's `version` on a native runner, so later releases are covered. This record
closes the gap for `v0.2.0-beta.1` itself.

Test bed: an x86_64 Linux container, the published aarch64 binary run under user-mode emulation (`qemu-aarch64`
8.2.2) with the Ubuntu aarch64 glibc 2.39 sysroot (`libc6-arm64-cross`, `libgcc-s1-arm64-cross`). Date 2026-12-05.
Emulation, not a native arm host: it shows the binary is a correct, working aarch64 program; it does not measure
aarch64 performance.

## Binary

Downloaded from the release (https://github.com/amalrn98/PathGuard/releases/tag/v0.2.0-beta.1) through the REST
assets API and checked against the release's `SHA256SUMS` (`checksums.txt`):

| File | sha256 | Check |
|---|---|---|
| `pathguard-0.2.0-beta.1-aarch64-unknown-linux-gnu` | `b4c03b669b59ecee9c6e5108abe1ff43a2a5395a9e23b439e42c85a1dc4c8bfd` | OK against `SHA256SUMS` |

`file`: ELF 64-bit, ARM aarch64, dynamically linked, stripped PIE. Needs `libc.so.6` and `libgcc_s.so.1`; the newest
glibc symbol version it uses is `GLIBC_2.34` (so Debian 12, Ubuntu 22.04 and later).

## Result: it runs and behaves like the x86_64 binary

Every process below (receiver, relays, sender, simulator) is the aarch64 binary.

| Check | Result |
|---|---|
| `version` | `pathguard 0.2.0-beta.1`, exit 0 |
| `keygen` (two hybrid identities) | exit 0 |
| Honest send over two paths (direct and a transparent relay), policy `balanced` | exit 0, payload in the receiver's inbox unchanged |
| Same, policy `paranoid` | exit 0, payload in the inbox unchanged |
| Send through a `tamper-payload` relay | exit 4 (unconfirmed); the receiver rejected the payload (`AuthFailed`) and nothing was delivered. This matches the WAN runs (`wan-README.md`: tamper-payload never reached the receiver, all unconfirmed) |
| `matrix` (every built-in scenario under three policies) | exit 0; output byte-for-byte identical to the x86_64 release binary's (`matrix-aarch64.txt`, `matrix-x86_64.txt`) |

The run was made twice with the same result; `run.txt` and the logs are from the second. A run in between failed
every send with exit 5 because of a harness bug: the script's `kill` stopped a shell wrapper, not the emulated
receiver, so the first run's receiver kept the port and correctly refused the new, unknown sender (`AuthFailed`).
The script was fixed to start background processes directly and to report leftover processes.

## Files

| File | What |
|---|---|
| `run.txt` | Transcript of the harness |
| `e2e.sh.txt` | The harness script (`.txt` so nothing picks it up as a script) |
| `checksums.txt` | `sha256sum -c` output for the aarch64 binary, and the hash of the x86_64 binary used for the matrix comparison |
| `recv.log`, `relay-t.log`, `relay-x.log` | Receiver and relay output |
| `send-balanced.log`, `send-paranoid.log`, `send-tamper.log` | Sender audit trails |
| `matrix-aarch64.txt`, `matrix-x86_64.txt` | Simulator matrix from each binary |

No key material: the identity files were throwaway and are not archived; logs show public identities only.
