# RFC 0369. Can paired histories work in half the space?

RFC 0368 recovered missed contexts but saved only 39 bytes.
Instead test a lower memory budget. Halve every bank to 32,768
entries by dropping another low address bit. Compare direct
and paired layouts at this capacity. Use 18 low product bits
for short tags and 28 low key bits at depth five. With 14
remaining set bits require the exhaustive RFC 0362 check over
4,095 positive differences. Four count bits still fit.

Use RFC 0368 panels, limits and complete streams. This is a
memory profile only. Require half the table allocation, at least
1 MiB lower development decoder peak RSS, no more than 0.02%
size growth and at most 10% more decode time on each pooled
panel against dense. Transfer only the smallest qualifying
development arm. Reject any restoration failure. No new size
record or public format. Keep the 1 GB limit.

Decision. Reject on the initial endpoint clock. Repeat under RFC 0370.
See the [report](../../research/experiments/2026-12-29-paired.md).
