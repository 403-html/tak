# RFC 0146. Preserve the dependence between alphabet reliability and memory length

RFC 0138 projects the reliability and memory-length posterior to a product of its marginals. That projection cannot represent a specific dependency: a rank can be evidence for the 256-run history *conditional on* the alphabet being reliable, while revealing nothing about memory length in the cold state. For positive prior weights h,w, the posterior table from a product prior has nonzero determinant whenever the hot short and hot long emission likelihoods differ. A product (bond dimension one across these two sites) necessarily loses this association. Test whether retaining this particular second component helps future visits. Keep window sizes, observations, parameter initialization, transition rates and base identical.

Use four probabilities per front byte in order cold-short, cold-long, hot-short, hot-long, initially one quarter each. For the observed rank let S be the RFC 0142 short-only discounted likelihood ratio and L the undiscounted long ratio. Emissions are (1,1,(1+3S)/4,(1+3L)/4). Score their joint weighted sum before observing the symbol. Normalize each prior cell times its emission. Apply the RFC 0138 symmetric transition with flip probability 1/512 to each binary axis independently. Keep the transitioned long marginal. Move the hot marginal to its smoothed target (31 times the pre-observation hot marginal plus the transitioned hot marginal, divided by 32). Transfer only the required mass between rows, preserving the donor row's short/long proportions. This preserves both target marginals and leaves a normalized nonnegative table. Compare retaining this table with projecting to the product after every rank. The product control must replay the earlier smoothed, short-discounted scores within 0.01 bit on every file. Compare the earlier same-feature classical mixture separately.

Freeze Calgary, the enwik9 windows and both RFC 0140 transfer panels. Advance to physical streams only with lower pooled loss than product projection on all four. Count ranks with posterior determinant magnitude above 0.000001 before projection. A nonzero count alone cannot justify the additional state. Use log loss offline only.

## Decision

| Panel | Joint minus product, ideal bytes | Ranks above determinant threshold |
|---|---:|---:|
| Calgary | -169.2 | 1,218,215 |
| Transfer | -205.7 | 836,284 |
| Reserved | -122.0 | 956,010 |
| enwik9 | -1,319.0 | 13,713,137 |

Advance the joint update to integer-stream validation. Each projected control reproduced its RFC 0142 loss within 0.01 bit. The extra association improved prediction on every pooled panel. Its effect on full artifact size and decoder cost is unmeasured. Run the same probe with --rank-probe joint. [Case scores and resource measurements](../../benchmarks/reports/raw/2026-12-11-joint-alphabet.tsv)
