# RFC 0391. Validate the enlarged three-run history

Does the gain on the third sorted piece survive the other
seven pieces? Use the frozen RFC 0390 threebank encoder and
fused decoder with Dt90 and Rt90. Run the RFC 0389 full
procedure once on enwik9. Keep two workers, the same sorters,
a 1 GB stage limit and a one billion byte output cap.

Require a complete stream smaller than 161,154,235 bytes,
equal sorted hashes, exact byte restoration and at most
25% extra time against the recorded Dp78 times of 1,402.99
and 773.57 seconds. Report per-piece differences from Dd86
and Dp78, CPU, peak RSS and disk use. Reject on any failure.
This is a research stream. It has no stable codec identifier.
One run cannot demonstrate a speed advantage.

## Decision

Accept Dt90 as the experimental enwik9 size record. All
eight pieces shrank against Dp78. The full stream saved 675
bytes. Exact restoration, both digests and both time limits
passed. See the [measurements](../../research/experiments/2026-12-30-asymmetric.md#5-full-enwik9).
