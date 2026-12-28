# RFC 0322. Fetch both orientations in one read

Df49 reads two distant rows per source and candidate. Store the
64 and 32768 window counts in both orientations in a separate
eight-byte record per ordered pair. Keep the original table for
the other features. Compare RFC 0319 four, RFC 0320 fast and fast
plus these mirrored reads. A row is four u16 counts. Even before
expiry the largest count is at most 32769. Charge 524288 extra
heap bytes per worker and the mirror updates.

Use the RFC 0305 three sorted enwik9 windows. Rotate order over
one warm-up and five measured rounds. Require identical payloads
and exact restoration. Require at least 5% lower median pooled
decode time than four and 2% lower than fast without a 3% encode
regression versus four. Use a decimal GB per process. If either
optimization beats four by 5% with acceptable encode time, check
the fastest qualifying build against complete Df49 streams on
the endpoints and Calgary. Require equal artifact hashes. Keep
the same research identifiers. Stop on any mismatch.

## Decision

Advance packed to RFC 0324. Median decode took 10.0% less time
than four and 4.0% less than fast. The transfer streams matched.
See the [report](../../research/experiments/2026-12-28-paired.md).
