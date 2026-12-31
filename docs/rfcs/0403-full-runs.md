# RFC 0403. Validate run history on full enwik9

Will the RFC 0402 four-run correction retain its advantage
after each piece accumulates many more observations? Advance
only if the repeated decoder gate passes. Use native Middle
and its fused decoder, private DM02 and RM02 markers, and
the RFC 0398 procedure. Keep two workers and the 1 GB stage
limit. Count the complete physical stream. Compare every
piece to DB96. Measure wall time, CPU, peak child RSS and
sampled disk usage.

Require exact byte comparison and both sorted digests.
Require fewer than 161,071,045 bytes and at most 125% of
the prior 1,269.87 and 696.71 seconds respectively. Reject
on any failure. Record the separate 10 MB goal as reached
only at 151,071,045 bytes or less. One trial cannot establish
a speed improvement. No public format change.

## Decision

Accept DM02 as the experimental size record. It saved
41,500 bytes. Exact recovery, both digests and both time
limits passed. The 10 MB objective remains open. See the
[report](../../research/experiments/2026-12-31-structure.md#6-full-enwik9).
