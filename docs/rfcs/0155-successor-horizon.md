# RFC 0155. Measure persistence of local successor counts beyond 256 runs

Some front bytes appear too rarely to estimate a successor distribution in 256 transitions. A longer history could recover evidence for these rare rows but retain stale counts across changes of neighborhood. Freeze a comparison between 256 and 4096 transitions. Keep the 16 and 256 rank windows fixed and evaluate the RFC 0153 pooled immediate and smoothed updates for each horizon. Compare both against a second control that retains the most recent 16 successors of each front, independently of elapsed runs, bounding the number of stored successors at 4096. Use the same conditional backoff and tensor dimensions. A successor outside the short histories still has a rank in the full move-to-front order.

Require a candidate to beat the 256-transition immediate update on all six RFC 0153 panels. Rank passing variants by enwik9 window loss. Use the structured PROJ, graph and ISO JSON panel as a separate transfer check. Require lower pooled loss there too. If neither candidate passes, retain the original limit. The comparison uses ideal losses only.

## Decision

| Panel | 4096 chain | 4096 smooth | Per-front chain | Per-front smooth |
|---|---:|---:|---:|---:|
| Calgary | -2,940.6 | -2,103.4 | -749.3 | -782.9 |
| Transfer | -3,295.1 | -2,960.7 | -1,403.9 | -1,394.8 |
| Reserved | -4,921.6 | -4,790.5 | -2,308.6 | -2,159.9 |
| New | -207.6 | -173.4 | -63.3 | -40.8 |
| enwik9 | -25,135.0 | -19,742.2 | -1,663.1 | -2,887.4 |
| Confirm | -1,805.3 | -1,674.7 | -750.6 | -653.0 |
| Structured | -33,472.4 | -31,451.2 | -34,698.9 | -33,170.0 |

These are ideal bytes relative to the 256-transition immediate update. Advance the 4096-transition chain. It had the lowest window loss. The per-front chain led on the structured panel. Run --rank-probe successor-gate, horizon and per-front. [Raw observations](../../benchmarks/reports/raw/2026-12-12-successor-horizon.tsv)
