# RFC 0423. Fixed work for dense rank lookups

RFC 0291 tested six words. RFC 0311's dense build now uses
16 words per page. Its variable loop may prevent independent
population counts from overlapping. Can a fixed reduction
win despite reading more digits?

Keep the dense page and the existing partial-word count.
Full masks out the counts at and beyond the target word.
Half always counts the prefix inside its eight-word half and
adds the first eight counts when in the second half. Compare
against unmodified dense. Leave six and 40 words alone.

Use the RFC 0311 inverse-split prefix, one warm-up, five
alternating measurements, plus one pass on each Calgary file.
Check every output with cmp. Cap each process at 960 MB.
Advance the fastest arm saving 5% median time on the prefix
without increasing Calgary time over 10% or changing page
bytes. Require another 5% on a larger disjoint sample before
retaining a research option. No format change or public API.

## Decision

Retain Full as an opt-in dense index build. Median inverse
time fell 9.3% on the prefix and 11.6% on the disjoint
64 MiB slice. Reject Half. No full decoder speed claim.
See the [report](../../research/experiments/2027-01-02-rank.md).
