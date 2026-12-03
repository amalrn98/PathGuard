# TransportSplit analysis from raw gap samples

## Decision recorded by the sender

| profile | group | policy | paths | noted | 95% CI |
|---|---|---|---|---|---|
| clean | direct-flood | balanced | 42 | 0.0% | [0.0, 8.4] |
| clean | relay | balanced | 40 | 0.0% | [0.0, 8.8] |
| clean | relay | paranoid | 40 | 0.0% | [0.0, 8.8] |

## Recomputed on the split stage (first n of 16 samples per path)

Columns are profiles; each cell is false positives on the direct link / detection through the relay.

| n | z | floor ms |  |
|---|---|---|
| 3 | 3 | 1 |  |
| 3 | 3 | 2 |  |
| 3 | 3 | 5 |  |
| 3 | 4 | 1 |  |
| 3 | 4 | 2 |  |
| 3 | 4 | 5 |  |
| 3 | 5 | 1 |  |
| 3 | 5 | 2 |  |
| 3 | 5 | 5 |  |
| 6 | 3 | 1 |  |
| 6 | 3 | 2 |  |
| 6 | 3 | 5 |  |
| 6 | 4 | 1 |  |
| 6 | 4 | 2 |  |
| 6 | 4 | 5 |  |
| 6 | 5 | 1 |  |
| 6 | 5 | 2 |  |
| 6 | 5 | 5 |  |
| 8 | 3 | 1 |  |
| 8 | 3 | 2 |  |
| 8 | 3 | 5 |  |
| 8 | 4 | 1 |  |
| 8 | 4 | 2 |  |
| 8 | 4 | 5 |  |
| 8 | 5 | 1 |  |
| 8 | 5 | 2 |  |
| 8 | 5 | 5 |  |
| 10 | 3 | 1 |  |
| 10 | 3 | 2 |  |
| 10 | 3 | 5 |  |
| 10 | 4 | 1 |  |
| 10 | 4 | 2 |  |
| 10 | 4 | 5 |  |
| 10 | 5 | 1 |  |
| 10 | 5 | 2 |  |
| 10 | 5 | 5 |  |
| 12 | 3 | 1 |  |
| 12 | 3 | 2 |  |
| 12 | 3 | 5 |  |
| 12 | 4 | 1 |  |
| 12 | 4 | 2 |  |
| 12 | 4 | 5 |  |
| 12 | 5 | 1 |  |
| 12 | 5 | 2 |  |
| 12 | 5 | 5 |  |
| 16 | 3 | 1 |  |
| 16 | 3 | 2 |  |
| 16 | 3 | 5 |  |
| 16 | 4 | 1 |  |
| 16 | 4 | 2 |  |
| 16 | 4 | 5 |  |
| 16 | 5 | 1 |  |
| 16 | 5 | 2 |  |
| 16 | 5 | 5 |  |

## Gap samples

| profile | group | paths | median gap ms | median spread ms (1.4826 MAD) |
|---|---|---|---|---|
| clean | direct-flood | 42 | 0.05 | 0.00 |
| clean | relay | 80 | 0.24 | 0.04 |
