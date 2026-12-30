# RFC 0394. Validate Split on full enwik9

Does the correction from RFC 0393 transfer to the distribution
of the full sorted column? Freeze DS93 and RS93. Use one
native encode and one fused decode under RFC 0391 conditions.
Keep two workers and the 1 GB stage limit. Compare every
restored byte and both sorted hashes. Require fewer than
161,153,560 complete bytes and at most 25% extra time against
the recorded Dt90 times of 1558.98 and 886.24 seconds.
Reject on any failure. Report the size change of every piece
and measured CPU, memory and disk usage. No stable format
change. The full trial tests only Split against Dt90.

## Decision

Accept DS93 as the experimental enwik9 size record. All eight
pieces shrank. The complete stream saved 1,542 bytes. Exact
restoration, sorted digests and time limits passed. See the
[report](../../research/experiments/2026-12-30-calibration.md#5-full-enwik9).
