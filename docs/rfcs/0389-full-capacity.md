# RFC 0389. Validate deep on full enwik9

Deep recovered 3,947 bytes on the third sorted piece relative
to De98 and passed RFC 0388. Can it recover the complete
6,385-byte deficit and beat Dp78? Use the frozen native encoder
and fused decoder, Dd86 and Rd86 markers, two workers and the
RFC 0383 protocol. Count the complete physical stream. Require
strictly fewer than 161,154,235 bytes, identical sorted hashes,
byte-exact restoration, 1 GB stage limits and at most 25% more
time than the recorded 1,402.99 and 773.57 seconds.

Reject on any failure. Report sampled disk use, memory and
piece deltas. One full run cannot establish a speed advantage.
These research builds make no change to stable formats.

## Decision

Reject for size. Exact restoration and both timing gates passed.
Dd86 improved all eight pieces over De98 but exceeded Dp78 by
681 bytes. See the [report](../../research/experiments/2026-12-30-capacity.md).
