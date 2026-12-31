# RFC 0407. Validate confidence and run history together

Does the RFC 0404 gain survive longer training on full
enwik9? Freeze Triple independently of RFCs 0405 and 0406.
Use native DT04 with inner RT04 and its fused decoder.
Repeat RFC 0403 with two workers, the same sorters and
the decimal 1 GB stage limit. Compare every payload and
the complete stream. Record CPU, wall time, peak child
RSS and sampled disk usage in both directions.

Require fewer than 161,029,545 bytes, both sorted digests
and exact restoration. Reject if either time exceeds 125%
of the earlier 1,496.41 and 835.09 seconds respectively.
One trial cannot establish a speed change. Keep DM02
readable. No public format change.

## Decision

Accept DT04 as the experimental size record. It saved
8,103 bytes. Both time limits, both digests and the full
byte comparison passed. See the
[report](../../research/experiments/2026-12-31-interactions.md#5-full-enwik9).
