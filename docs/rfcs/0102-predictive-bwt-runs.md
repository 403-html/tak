# RFC 0102: Remove long predicted repeats before block sorting

- Status: Rejected at the pooled enwik9 size gate
- Date: 2026-12-02
- Scope: Maximum-compression encoder research
- Format change: Experimental TBR2 wrapper

A run coder after block sorting can repeatedly encode parts of
identical long strings. Test an exact, bounded repeat predictor
before the TBR1 transform. Use the last source position keyed by
the eight bytes preceding the current token. Emit a short marker
and length for matches of at least 32 bytes. Choose the literal
marker by lowest block byte frequency and bytewise tie. Escape
literal marker bytes. Keep the original block if the transformed
block is at least as large. Reset prediction per block.

Keep the same block size, sorter and entropy model as RFC 0101.
Compare complete artifacts on the same two enwik9 windows and
all independent Calgary files. Require exact restoration below
1 GiB peak process RSS in both directions. Advance if pooled
enwik9 windows save at least 0.6% and the selected Calgary total
improves. Select by measured file size with the existing profile
as fallback. Use the same full enwik9 input for confirmation.

## Result

The predictor adds 70,576 bytes across the two enwik9 windows.
Per-file selection saves 1,918 bytes on Calgary. All artifacts
restore exactly. The candidate misses the enwik9 gate and
remains an archived experiment.

[Experiment report](../../research/experiments/2026-12-02-predictive-bwt-runs.md)
