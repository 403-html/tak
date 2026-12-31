# RFC 0414. Divide the final four ranks by estimated mass

RFC 0409 attributed 45.37 MB of ideal cost to suffix decisions.
Does a weighted split reduce complete size or just rearrange
decisions already predicted by the mixer? Test the last four
ranks of each eligible interval. Retain all earlier splits.
Skip the initial run. Use at most three decisions in place
of two. No unbounded tree or new transmitted tree data.

Compare weights of one plus the symbol count over 256 runs
(Local), one plus the count over 65536 runs (Long, use the
name Wide for the build), and one plus the preceding symbol's
outgoing pair count over 32768 runs (Pair). Select the cut
minimizing absolute mass imbalance. Prefer the midpoint on
ties. For three symbols try the lower cut first. Use a
forced midpoint (Equal) to check exact DT04 compatibility
and compare against unmodified Triple. Private DL14, DW14,
DP14 and DE14. No public format change.

Use RFC 0408 complete panels, timing and accounting. Require
exact restoration below one decimal GB and identical Equal
artifacts after marker normalization. Advance only the
smallest arm saving at least 0.05% on development and winning
two windows. Require both transfer totals to shrink and
median decode time within 10% per panel before full scale.
Stop on any correctness failure. Record the number of cuts
and decision depth separately from file size.

## Decision

Reject all weighted cuts. Local added 771 bytes despite 65,360
fewer decisions. Equal reproduced the reference after marker
normalization.
See the [report](../../research/experiments/2026-12-31-quartets.md).
