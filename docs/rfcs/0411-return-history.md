# RFC 0411. Predict immediate returns from recent rank decisions

RFC 0409 places more than half of the final correction's
net ideal saving in group zero. After startup, its zero bit
selects rank one, returning to the symbol before the front.
Can recent return decisions help distinguish alternation
from a cluster of equally short runs?

For group zero only, replace the oldest two bits of the
three-run class key with the last two group-zero outcomes
(Return), or the last two errors of the DB96 forecast
(Error). Retain the last two run classes and four probability
bins. Compare against removing those two bits (Pool) and
using the group counter modulo four (Cycle). Keep DT04 fixed
elsewhere. Use DR11, DE11, DP11 and DC11. No rank or public
format change. Start every history at zero.

Use the RFC 0410 panels, resource and time limits. Advance
the smaller of Return and Error only on strict development
wins over DT04, Pool and Cycle, two window wins over DT04
and 50 bytes saved over DT04 in total. Require transfer sums
to beat the same controls. Stop on failure.

## Decision

Reject. Return saved 34 development bytes. Pool alone saved 23.
Neither passed the 50-byte gate.
See the [report](../../research/experiments/2026-12-31-order.md).
