# RFC 0235. Small block sorting in one process

The native MIX12 path trades speed for size. TBR1 previously
beat xz -9 on Calgary size. Can it also beat xz -9 on encode
time, without Python startup or an external suffix library?

Test the unchanged TBR1 payload through the 1 MiB native frame.
Use stable counting sort on doubled suffix prefixes. Avoid
unbounded comparisons on repeated input. Invert with a packed
four-byte row link and reject incomplete cycles. First screen
all 18 Calgary and 11 Canterbury files separately. Compare against
xz -9 -T1 by total complete bytes and total encode time on each
corpus. Require exact restoration, at most 1.25 times xz size
on each member, and a decimal GB address limit. Report decode
time and both peak memory values separately. If needed, test
alternate existing rank models and a content-only raster gate.
Confirm finalists with one warm-up and five rotated rounds.
Reserve two 1 MiB enwik9 windows at offsets 0 and 998951424
and /usr/bin/ls and /usr/bin/sort for transfer. No full enwik9
claim or change to the public stream.

## Decision

Keep NSORT as the control. It missed Canterbury size and the
per-file guard on obj2, sum and kennedy.xls. All 29 artifacts
matched the libsais reference byte for byte. The native sorter
uses four linear arrays and at most 20 doubling passes. Each
pass orders suffixes by the previous rank pair with missing
rank zero. See [measurements](../../research/experiments/2026-12-17-columns.md).
