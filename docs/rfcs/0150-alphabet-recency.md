# RFC 0150. Measure recency within the two alphabet windows

Two sorted histories can have the same last symbol, short and long histograms, and different ages of earlier occurrences. A rank drawn from an evolving local distribution may favor the more recent occurrence. Test a linear age weight before increasing state dimension. For each window of current length m, weight its observations 1 through m from oldest to newest. Normalize by total eligible weight after excluding the front byte. Keep the RFC 0142 short-window discount based on unweighted occurrence and distinct counts. Freeze four variants: uniform, short-only linear, long-only linear, and both linear. Run the RFC 0148 pooled four-cell model and matched projection for each, all initialized uniformly. Score the RLC1 rank probabilities used in RFC 0146.

Use all RFC 0146 panels. Advance a variant only if its joint predictor beats uniform on every pooled panel. Select the passing variant with the smallest total window loss. Warm no model on held-out data. Use the RFC 0149 two new files as an independent confirmation against uniform before artifact work. Preserve the complete grid and report ties or failures.

## Decision

| Panel | Short linear | Long linear | Both linear |
|---|---:|---:|---:|
| Calgary | -148.6 | -226.6 | -544.0 |
| Transfer | -106.6 | +323.2 | +116.1 |
| Reserved | +31.5 | +681.5 | +629.8 |
| enwik9 | -1,266.2 | -338.4 | -2,946.8 |
| New | -6.3 | +21.7 | +8.5 |

Ideal bytes relative to the uniform pooled joint control. All three variants increased loss on the reserved panel. Reject linear age weighting. Run --rank-probe recency. [All scores](../../benchmarks/reports/raw/2026-12-11-alphabet-recency.tsv)
