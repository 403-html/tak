# RFC 0317. Share exposure between directions

RFC 0316 missed the development cutoff by 59 bytes. Its eight
separate rates give equal influence to each direction even when
only one has observations. Share the denominator across directions
for each source and horizon. Also try pooling both sources per
horizon. Keep the two horizons separate because the long window
contains the short one. This reduces sixteen divisions to eight
or four per rank decision. It may suppress useful rare sources.

Sum counts and exposures within each pool. Use one extra observation
per pool in the denominator. Keep one unit of prior per pool per
side after normalization. As a control for prior strength also
test the original eight rates with a single unit per side overall.
Use the same RFC 0314 gates against DH01. Advance only the smallest
passing method. Keep the RFC 0316 tables and transition updates.

## Decision

Reject. Fewer divisions did not improve size over mixed.
See the [report](../../research/experiments/2026-12-28-priors.md).
