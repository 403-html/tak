# RFC 0123. Test outcome history in the mixture weights

RFC 0122 showed that recent rare outcomes help select the fine calibration row. Freeze that row choice and both emissions. Test whether the same history carries additional information about which emission will perform better across visits to a mixture lane.

Within each decision family and confidence bin, select one weight by recent history, one pooled slot, round-robin visits to four slots, or history delayed by 16 family decisions. Rotation counts visits to the weight group, independent of front byte. All arms allocate 416 weights. Cross every selector with both the RFC 0119 two-state posterior update and the smoothed classical update. Use the same events, emissions and selector inputs in each pair. The existing TCH9 profile is the recent/posterior cell.

Use the 29 RFC 0122 cases, keeping its four panels separate. Reserve /usr/bin/grep, the GIMP Paper/bricks.pgm raster and the CC0 license text for an additional frozen check. Report every cell. Require a candidate to beat TCH9 on Calgary, the enwik9 windows, both earlier mixed panels and the new panel before proposing artifact validation. Evaluate offline and assign no stream ID.

## Decision

Keep TCH9. Pooling the rank-two switching weights reduced loss on Calgary and the enwik9 windows, but increased it on all six files in the two three-file transfer panels. The recent-history chain beat its feature-matched smoothed control on every panel. Neither rotating nor delaying the history improved a panel total. The all-panel gate failed. Retain the current rank and stream format.

[Report, measurements and per-block selection bounds](../../research/experiments/2026-12-04-mixture-history.md)
