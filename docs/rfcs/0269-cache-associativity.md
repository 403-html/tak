# RFC 0269. Reduce collision losses at fixed capacity

The 2^18 tree screen trails ZPAQ method 5 on both enwik9
endpoints. Test four and eight candidates per lookup instead
of two. Use the same root-cost replacement, keeping all other
settings fixed. A wider search can preserve high-use contexts
but may retain stale evidence. Require both endpoints below
method 5, Calgary below max6 and both directions under 16 MiB
RSS. Reject any byte mismatch. Use the existing inputs only.
If neither passes, test decay on replacement or compact counts.

## Experimental decoder

AN18, AW18 and AR18 follow TN17, TW17 and TR17 respectively
in [RFC 0268](0268-compact-trees.md), including limits,
framing and error handling. Use up to 262144 trees (8 MiB).
For each key let j be the masked hash. Probe j XOR i for
i from 0 through 7 in order. Use the first matching tag.
On a miss replace the first slot with the smallest sum of
the two root counts. Reset its private copy to zero counts
and install the new tag. Copy all ten trees before updates.
Write back in key order. Preserve the existing SP01 route.
No extra parameters or stable identifiers.

## Decision

Both wider searches beat method 5 on each endpoint. Advance
eight probes as NASSOC because it gave the smaller total there.
The four-probe pilot has no Calgary result. Neither result
qualifies as a complete enwik9 measurement.
See the [measurements and configurations](../../research/experiments/2026-12-20-tiny.md).
