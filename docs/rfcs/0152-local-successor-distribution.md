# RFC 0152. Condition a local alphabet on its immediately preceding run symbol

A 256-run window can contain the same symbol counts but different successor distributions for the current front byte. This difference survives inside a block even when the global regime is identical. RFC 0126 stored a single successor of a two-byte key. Here estimate a distribution of successors of a single byte, limited to transitions ending within the last 256 completed runs. Keep the short-window predictor, the pooled four-cell regime and the base unchanged.

For a front with n stored transitions, d distinct successors and k transitions to the observed symbol, let P be its base rank probability and L the ordinary eligible long-window likelihood ratio. Set C=(k/P+d*L)/(n+d), or L for an empty row. Compare replacing L by C, replacing it by (C+L)/2, and retaining L. Score joint and projected posteriors for both changes. Update counts after scoring. All controls use exactly the same sorted input and base. Require a candidate to beat the unmodified pooled joint model on each RFC 0146 panel and on RFC 0149's newer gprof/XML panel. Select the passing candidate with the smallest pooled window loss. Preserve the full grid. Test a physical candidate on SQLite and the collaboration graph separately if it passes.

## Decision

| Panel | Conditional | Half conditional |
|---|---:|---:|
| Calgary | +2,823.9 | -309.8 |
| Transfer | -1,729.6 | -2,576.3 |
| Reserved | +2,968.7 | -266.1 |
| enwik9 | +44,648.9 | +396.8 |
| New | -68.6 | -180.9 |

Ideal bytes relative to the pooled joint baseline. Neither fixed interpolation passed all panels. Run --rank-probe successor-distribution. [All observations](../../benchmarks/reports/raw/2026-12-11-local-successor-distribution.tsv)
