# RFC 0331. Separate sparse binary evidence from the prior

RFC 0164 tried an equal prior before the current three experts
and rank histograms existed. Df49 still assigns 1/4 to zero on
empty binary keys. Test symmetric pseudo-counts per side of 1/2,
1/8 and 2. A symmetric prior represents an empty row by a zero
input. The other strengths test how strongly a singleton should
influence the mixer. Keep the RFC 0327 half histogram model.

For a zero count a, one count b and pseudo-count h, use the
existing stretch at floor(4096(a+h)/(a+b+2h)). Precompute
the table using integer ratios. No coding loop changes. Compare
against half and require the RFC 0325 gates versus packed.

## Decision

Reject. Equal half counts saved 523 bytes against packed.
See the [report](../../research/experiments/2026-12-29-history.md).
