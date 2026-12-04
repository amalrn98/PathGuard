# Vercel Sandbox usage ledger

Budget (owner, 2026-12-04): at most 80% of the monthly Hobby allowance, 90% ceiling (`docs/GEO.md`). Figures are what
Vercel reports for each stopped session (`duration`, `activeCpuDurationMs`, `networkTransfer`); memory is vCPUs x 2 GB x
duration, billed in 1-minute minimum increments.

Allowance per month: active CPU 5 h (80%: 4 h), memory 420 GB-h (80%: 336 GB-h), data transfer 20 GB (80%: 16 GB),
creations 5,000 (80%: 4,000).

| Date (UTC) | Sandbox | Region | Purpose | Duration | Active CPU | Memory (GB-h) | Transfer (in / out) |
|---|---|---|---|---|---|---|---|
| 2026-12-04 | pathguard-probe-fra1 | fra1 | capability probe | 33 s | 1.6 s | 0.03 | 12 kB / 7 kB |
| 2026-12-04 | geo1-recv-iad1 | iad1 | geo round 1, receiver | 20.0 min | 17.6 s | 0.67 | 49.5 MB / 4.9 MB |
| 2026-12-04 | geo1-canary-iad1 | iad1 | geo round 1, canary service | 20.0 min | 14.7 s | 0.67 | 45.1 MB / 1.1 MB |
| 2026-12-04 | geo1-send-fra1 | fra1 | geo round 1, sender | 20.0 min | 20.7 s | 0.67 | 44.8 MB / 2.0 MB |
| 2026-12-04 | geo1-send-sin1 | sin1 | geo round 1, sender | 20.0 min | 21.3 s | 0.67 | 45.0 MB / 2.1 MB |
| 2026-12-04 | geo1-send-gru1 | gru1 | geo round 1, sender | 20.0 min | 19.1 s | 0.67 | 45.1 MB / 2.1 MB |
| 2026-12-04 | geo1-send-syd1 | syd1 | geo round 1, sender | 20.0 min | 31.2 s | 0.67 | 44.9 MB / 2.1 MB |

**Month to date (cycle from 2026-12-04):** 7 creations (0.14%); active CPU 126.2 s (0.70% of 5 h); memory 4.03 GB-h (0.96%); transfer 0.29 GB (1.44%, in and out counted). Most of the inbound transfer is the repository checkout at sandbox creation (about 45 MB per sandbox).
