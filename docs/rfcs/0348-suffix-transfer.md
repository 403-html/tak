# RFC 0348. Measure the transfer of unflagged suffixes

The combined predictor saves 601 development bytes. Is this
effect confined to the three windows? As in RFC 0313, freeze
the unflagged build without selecting on transfer results.
Measure compact Dg58, plain and its full-capacity packed
implementation on the first and last MiB of enwik9 and the
18 Calgary members. Require identical plain and packed streams
after replacing private markers, and byte-exact output throughout.
Use one worker, one pass, no search and 1 GB per process.

Report the two endpoint differences, Calgary aggregate and file
wins, largest file ratio, pooled decode time change and peak RSS.
Use the RFC 0335 thresholds. This diagnostic cannot waive the
development gate. Do not select any parameter on these panels.

## Decision

Close the diagnostic. Both endpoints shrank, by 25 bytes in total.
Calgary shrank by 39 bytes with one file growing by one byte.
Both implementations passed the pooled transfer time limit.
The development threshold still blocks promotion. See the
[report](../../research/experiments/2026-12-29-run-context.md).
