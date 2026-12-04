# Vercel Sandbox usage ledger

Budget (owner, 2026-12-04): at most 80% of the monthly Hobby allowance, 90% ceiling (`docs/GEO.md`). Figures are what
Vercel reports for each stopped session (`duration`, `activeCpuDurationMs`, `networkTransfer`); memory is vCPUs x 2 GB x
duration, billed in 1-minute minimum increments.

Allowance per month: active CPU 5 h (80%: 4 h), memory 420 GB-h (80%: 336 GB-h), data transfer 20 GB (80%: 16 GB),
creations 5,000 (80%: 4,000).

| Date (UTC) | Sandbox | Region | Purpose | Duration | Active CPU | Memory (GB-h) | Transfer (in / out) |
|---|---|---|---|---|---|---|---|
| 2026-12-04 | pathguard-probe-fra1 | fra1 | capability probe | 33 s | 1.6 s | 0.03 | 12 kB / 7 kB |

**Month to date (cycle from 2026-12-04):** 1 creation; active CPU 1.6 s (0.01%); memory 0.03 GB-h (0.01%); transfer
19 kB.
