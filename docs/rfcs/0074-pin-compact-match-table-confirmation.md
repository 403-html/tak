# RFC 0074: Confirm compact match table timings on one CPU

- Status: Confirmation complete
- Date: 2026-11-30
- Scope: Benchmark confirmation
- Format change: None

The first RFC 0073 run shows different timing effects on the
two enwik9 streams. The wide-chain candidate and control
both have individual elapsed times at or above 3.15 s and
below 2.70 s. CPU time also varies. Pin the entire comparison
pipeline to the first allowed logical CPU to remove placement
and migration as sources of variance.

Use the same binaries, streams, output limits, and trial
count as RFC 0073. Apply its memory and timing thresholds
to the pinned run. Keep both sets of observations and report
them separately because their CPU affinity differs. If any
pinned stream fails the gate, reject the layout. If all pass,
verify full enwik9 and report the unpinned timing uncertainty.

## Result

Pin to logical CPU 0. Peak RSS falls by at least 8 MiB on
every stream. Median wall time falls by 3.424% to 14.107%.
Median CPU time falls by 3.592% to 13.902%. The wide-chain
enwik9 regression does not recur. Both affinity settings
remain relevant to assessing speed.

[Experiment report](../../research/experiments/2026-11-30-tk32-compact-match-table.md)
