# RFC 0332. Does geometry memory survive short histogram lifetimes?

A symbol bigram cannot track which expert succeeded when the
same rank and length geometry last occurred. RFC 0276 nearly
passed its old screen with two cached expert mixtures. RFC 0327
now discards conditional observations frequently. A stored expert
weight might restore lost information or duplicate that adaptation.

Use both levels of the RFC 0276 return rule without recurrence.
Compare the two-state posterior with the matched classical gradient.
Run each on packed and on the 128-count half model. Both see the
same expert predictions, geometry, stored state and outcomes.
Use the exact half carry and fixed gradient in the earlier report.
Do not increase rank. Compare to the no-cache packed and half rows.
Allow 32 groups of 16 pairs of u64 plus a last geometry per group.

Require RFC 0325 gates versus packed, and a win over half. Only
credit the posterior for a strict win over the matched gradient.
The cached state resets with each piece. No public format change.

## Decision

Advance gradient_short. It saved 1031 development bytes, 425 on
the endpoints and 377 on Calgary. The matched posterior lost
30 development bytes to the gradient. No evidence for higher rank.
See the [report](../../research/experiments/2026-12-29-history.md).
