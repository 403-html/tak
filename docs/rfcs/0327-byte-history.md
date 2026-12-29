# RFC 0327. Byte counters for short conditional histories

RFC 0326 improved every window at 256 observations but missed
the size gate. Test whether faster forgetting helps, or loses too
many rare symbols. Compare limits of 32, 64 and 128 using the
same floor halving rule. Store each cell in u8. A cell cannot
exceed its row total. The threshold is checked before insertion.
The counter allocation falls to 4456448 bytes per worker. The
number of contexts and all other features stay unchanged.

Keep RFC 0325 gates versus packed and require a strict size win
over the 256 control. Count the cost of scanning 256 cells anew
when a row reaches its limit. No file identifiers in the predictor.

## Decision

Keep 128 as a control. It saved 480 bytes and reduced peak RSS,
but missed the size threshold.
See the [report](../../research/experiments/2026-12-29-history.md).
