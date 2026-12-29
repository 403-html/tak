# RFC 0351. Separate suffix coverage from conditional savings

RFC 0350 measured less benefit per run outside development. If
usable histories are scarce, the fraction of rank decisions with
a match should fall. Otherwise compare savings within each class.

Replay RFC 0343 plain with all three suffix inputs active or zero.
Both builds compute identical features before masking. For each
rank bit take the deepest bank with a successor in the remaining
rank interval. Group by depth 3, 4 or 5 and by one, two to three
or four to eight eligible observations in that bank. Separate
no match and all length bits. Use RFC 0304 counters. No lookahead.

Use the 23 RFC 0350 inputs in order and the same resource limits.
Require matching decision counts, identical encoder and decoder
tallies, exact recovery and the original compact and plain hashes.
Report ideal bit differences and complete physical sizes separately.
This diagnostic cannot select a model. Do not tune on transfer.

## Decision

Coverage and conditional benefit both fell. At depth five with
four or more observations the saving per bit decision dropped by
more than a factor of fourteen on the endpoints. Close as a
diagnostic.
See the [report](../../research/experiments/2026-12-29-support.md).
