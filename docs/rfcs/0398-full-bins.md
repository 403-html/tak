# RFC 0398. Validate decision calibration on full enwik9

Does Bins improve complete size when each independent piece
contains many more decisions than a pilot? Use the RFC 0396
native DB96 encoder and fused decoder, RB96 inner marker,
two workers and the RFC 0394 full procedure. Keep the 1 GB
stage limit. Report every piece, peak child RSS, wall times,
CPU and sampled disk usage. Count the complete physical stream.

Require fewer than 161,152,018 bytes, exact restoration, both
sorted digests and at most 25% extra time against the recorded
1,448.86 and 747.62 seconds. Reject on any failure. A single
run cannot establish a speed advantage. This comparison tests
Bins against DS93 only. No stable identifier.

## Decision

Accept DB96 as the experimental enwik9 size record. All eight
pieces shrank. The complete stream saved 80,973 bytes. Exact
restoration, sorted digests and time limits passed. See the
[report](../../research/experiments/2026-12-31-support.md#6-full-enwik9).
