# RFC 0312. Carry older transition evidence through the whole rank

The additive last-bit arm in RFC 0310 saved bytes on every window.
Existing pair features use the front symbol only. Test the transition
histogram of the second, third or both move-to-front symbols before
every rank decision. These older symbols occur in the local alphabet
even when their latest visits were not adjacent to the front.

Append four features per older symbol. Use all four existing transition
horizons. Exclude the current front from each row total before the first
rank bit. Follow the same interval splits, sums and half-log odds as RFC
0171. Do not remove the older symbol itself. It is an eligible outcome
even when its own row assigns zero. The first run and length decisions
use zero features. Do not change any observation updates.

Apply RFC 0308 gates. Require the best passing arm to beat the RFC 0310
additive screen before transfer. Stop on any mismatch or budget breach.

## Decision

Reject. Second saved 32 bytes and third saved eight. Both together
cost 15 extra bytes. The last-bit additive control remains smaller.
See the [report](../../research/experiments/2026-12-28-density.md).
