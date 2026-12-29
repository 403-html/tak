# RFC 0353. Verify the match beyond the five-symbol key

A five-symbol match can be an isolated coincidence or part of
a long repetition. RFC 0127 continued one source after success.
Instead score up to eight past successors of the current five
symbols from scratch. Use the existing ring. Store their zero-based
run indices in eight u32 values per five-symbol slot. This costs
2 MiB. Never read an expired index or a partially decoded run.

Compare backwards from five matching symbols through at most 32.
Choose the longest available match, newest on ties. Compare to
always picking the newest at the same fixed input magnitude 256.
Also test a strength of 128 times one plus floor(log2(length-4)).
For each rank bit put the positive magnitude on a left prediction,
negative on right and zero outside the interval. Use the same rule
for the first length bit if the predicted symbol matches. Zero
before any match. Add this input to RFC 0343 plain.

Apply RFC 0352 gates. Credit extension only for a win over newest
and plain. No new method or model parameters in the stream.

## Decision

Reject. Weighting by verified length saved 723 bytes, 89 more
than longest with a fixed input.
See the [report](../../research/experiments/2026-12-29-support.md).
