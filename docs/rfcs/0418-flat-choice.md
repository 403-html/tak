# RFC 0418. Remove page indirection from the compact choice table

RFC 0417 saved about 9% of development peak RSS but used
almost all the allowed decoder time margin. Does a single
contiguous row array retain the resident memory saving and
reduce the additional work of looking up a page?

Keep the same u32 directory and insertion order. Reserve
capacity for all 65,536 rows without initializing the unused
tail. Push one zero row when a pair first appears. Keep a
separate cold row and the RFC 0417 allocation rule for
ChoiceTensor. Charge the full capacity against the address
space limit even if the OS leaves unused pages uncommitted.

Repeat the RFC 0417 protocol against a fresh fused DT04
control. Use the same time and memory gates. No stream
changes. Compare savings and costs relative to the control
of each trial. Do not claim a speed win over Paged without
a direct paired comparison. No assumption of identical page
commitment on other operating systems.

## Decision

Reject. Calgary decoder time grew 5.17%, above the fixed 5%
limit.
See the [report](../../research/experiments/2026-12-31-quartets.md).
