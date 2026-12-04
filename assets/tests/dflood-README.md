# Distributed hello flood (issue #26)

`.github/workflows/dflood.yml` runs `testing/bench/dflood.sh` on GitHub Actions (clean and wan profiles). An attacker
namespace floods the receiver at 600 hellos/s from 200 source addresses (10.10.2.10-209) while honest senders send over a
separate link. Receiver defaults: global cap 2048 hellos per 10 s for pairs that are not known-good, 16 per
(identity, source group), transport per-IP limit 64 per 10 s. Three variants per profile:

* `allowlist-random`: allow-list receiver; flood hellos claim random identities.
* `allowlist-copied`: same receiver; flood hellos copy the returning sender's public keys, with bad signatures.
* `allowany-random`: `--allow-any` receiver; flood hellos claim random identities.

"Returning" sender: completed one handshake before the flood (warm-up). "First contact": allowed, never connected before.
Each folder holds both profiles; each file was copied from its `dflood-<run>-<profile>` branch and checked against its git
blob hash. Identity files were kept outside the output and deleted; no `*.key` file is archived.

| Run | Commit | Status | What it showed |
|---|---|---|---|
| [`dflood-47286893390`](dflood-47286893390/) | `3d14044` (`main` after #46) | **Negative: found a regression** | Clean profile: every sender got `Busy` from its 17th send in a window, in every variant, including `allowlist-random` where the flood used no budget (all flood hellos `rejected_unauthorized`). Cause: the per-pair cap of 16 also applied to known-good pairs. Fixed: known-good pairs now skip the per-pair budget. Also: the single first-contact identity became known-good after its first send, so the run did not measure first contact. |
| [`dflood-47288315141`](dflood-47288315141/) | branch `chore/dflood-run-26` | **Void for the returning sender (bench flaw)** | After the fix and with a fresh identity per first-contact send. Returning sender on clean got `Busy` from send 22 on: both honest classes shared one source address and sent 118 hellos in 1.1 s, over the transport's per-IP limit. First-contact figures are valid. |
| [`dflood-47288737813`](dflood-47288737813/) | branch `chore/dflood-run-26` | **Void for the returning sender (bench flaw)** | Honest sends paced 0.4 s apart. Returning sender still got 4 `Busy` on clean in two variants; its `admitted_known_good` equals its deliveries, so the receiver never refused it. The per-IP limit did, driven by the first-contact senders' retries from the same address. |
| [`dflood-47290039294`](dflood-47290039294/) | branch `chore/dflood-run-26` | **Valid** | Honest classes on separate source addresses (`send --bind`). Results below. |

## Results of run 47290039294

| Variant | Returning, clean | First contact, clean | Returning, wan | First contact, wan |
|---|---|---|---|---|
| allowlist-random | 30/30 | 30/30 | 30/30 | 30/30 |
| allowlist-copied | 30/30 | 10/30 | 30/30 | 25/30 |
| allowany-random | 30/30 | 11/30 | 30/30 | 26/30 |

Every failed honest send was `Busy`; none was a security failure. Receiver counters (from `receiver-*.log`):

* `allowlist-random`: every flood hello was `rejected_unauthorized` (18 000 on clean, 11 096 on wan) and none reached a
  signature check (`rejected_bad_signature: 0`). The flood used no budget, so nobody was locked out.
* `allowlist-copied` and `allowany-random`: signature checks were bounded by the global cap (6 541 and 6 228 on clean,
  9 465 and 10 216 on wan, over the whole run of several windows); the rest got `Busy`.

Reading:
1. A sender that has completed a handshake from an address is not locked out by a distributed flood of any of these kinds
   (180 of 180 returning sends delivered).
2. With an allow-list, a flood of strangers costs the receiver one hash per hello and locks out nobody, first contact
   included.
3. The residual is first contact while the flood exhausts the global cap with copied public keys or against an
   `--allow-any` receiver: 33 to 37% delivered on clean, 83 to 87% on wan. The wan profile's lower effective flood rate
   (about 12 000 hellos sent against about 18 900 on clean over the same stages) leaves more of each window open.
4. The flood rate here is far above the per-pair limit per address (600/s over 200 addresses), as intended. Not tested:
   floods larger than one runner can produce, IPv6 sources, and real WAN paths.
