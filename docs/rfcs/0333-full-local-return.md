# RFC 0333. Does the short history scale to full enwik9?

If RFC 0332 passes transfer, freeze its smallest qualifying arm
for a single full run. Conditioning on a whole piece can dilute
local patterns. Conversely, halving rows may discard valuable
long-range history in a large piece. No selection on enwik9.

Require a complete stream below 161320176 bytes, exact restoration
and the two RFC 0321 sorted digests. Keep the 1 GB codec budget
and the split protocol. Allow at most 25% extra wall time versus
the recorded 1253.54 and 649.57 seconds. Report scratch space
including the destination, both CPU totals and largest child RSS.
Keep the existing Df49 decoder. No public method assignment.

## Decision

The original decoder failed the time gate at 832.26 seconds.
The full archive saved 130725 bytes and restored exactly. Retain
the file for the RFC 0334 decoder test.
See the [report](../../research/experiments/2026-12-29-history.md).
