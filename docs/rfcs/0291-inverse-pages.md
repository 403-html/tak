# RFC 0291. One cache line per short rank page

A short page in the global inverse sort stores 16 bytes of counts and
48 bytes of digits. An allocation can straddle two 64-byte cache lines
per page. Compare the parent implementation with 64-byte alignment
and with a fixed six-word prefix count. Preserve the 336-byte fallback
layout and existing index budget. No new stream data.

Screen the global path on the first 32 MiB of enwik9 with a warm-up
and five alternating repetitions. Also force it on the existing Calgary
files. Require exact restoration, no extra page bytes and a 5% median
time reduction on the prefix. Validate the fastest passing variant on
the complete DH01 inverse against a fresh parent run with identical
sorted bytes. Require at least 5% lower time there and exact expansion
under the decimal GB process limit. Treat a single full pair as a
screen. Reject any stream or checksum change.

## Decision

Reject. The fixed prefix count won the 32 MiB screen by 9.79%.
It cut full inverse time from 390.581 to 388.554 seconds,
below the 5% gate. All three alternative layouts or counting
policies restored the small inputs. Only the screen winner
ran at full scale. See the [report](../../research/experiments/2026-12-27-inverse.md).
