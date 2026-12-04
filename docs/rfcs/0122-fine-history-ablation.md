# RFC 0122. Isolate recent outcomes in the fine calibration table

TCH9 partitions its fine count table and its mixture weights using the last two rare-outcome indicators in the current decision family. Test whether the *fine table* benefits from recent ordering. Keep the weight lane keyed by the actual recent history in every variant. Each variant trains its weights on its own predictions with identical initialization and update rules.

Compare four causal fine-table selectors. Recent uses the existing history. Pooled always uses slot zero. Rotation visits slots 0 through 3 cyclically at each family/bin/front site. Delayed uses the same family's rare indicators delayed by 16 family decisions, starting with zeros. All variants allocate the same table and use the same emission estimator. Rotation controls nominal capacity and guarantees balanced visits. Delayed preserves natural imbalance approximately. Neither guarantees the same empirical count per slot as recent history.

Use all Calgary files, the three RFC 0121 enwik9 windows, and its five mixed files. Hold back GIMP burlap.pgm, /usr/bin/sed and the uncompressed SNAP ca-HepPh graph for a final frozen comparison. Record prequential loss and per-process resource use. If recent beats both four-slot controls and the pooled selector on all three original panels, test whether that direction holds on the fresh panel. Report the latter in either case. This is an attribution experiment on the existing rank-two profile. It assigns no method identifier.

## Decision

Retain recent history in the TCH9 fine table. It beat pooling and both four-slot controls on each pooled panel. On the additional inputs the graph drove the pooled advantage. Pooling edged recent history on the raster and executable individually. This result identifies useful context in the existing model without establishing a need for more tensor states.

[Experiment, timings and raw losses](../../research/experiments/2026-12-04-fine-history.md)
