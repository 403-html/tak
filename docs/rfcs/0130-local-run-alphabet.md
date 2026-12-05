# RFC 0130. Mix the full local run alphabet with the rank predictor

A single remembered successor ignores alternative symbols. After block sorting, suffixes close in sort order can share a skewed predecessor alphabet. Two runs with identical recent byte pairs can have different predecessor frequencies in the previous 64 runs. Test a normalized distribution on this whole local alphabet.

Count the previous 64 run symbols, exclude the current front byte, and normalize the remaining counts. Before the first run or when no eligible count exists, use the base alone. Otherwise let S equal the local distribution's probability of the observed symbol divided by RLC1's rank probability. Use the same binary64 likelihood-ratio screen as RFC 0126. Cold predicts base alone and hot mixes 3/4 local with 1/4 base. Use the previous hot weight for this front byte, then update it with the same two-state transition as RFC 0126. Compare against identical emissions with smoothed and fixed weights. All features are available from decoded history.

Use every RFC 0128 panel and reserve /usr/bin/expand, DejaVuSansMono-BoldOblique.ttf and GIMP Paper/marble.pgm for another transfer check. The raster appeared in earlier project research. Require a pooled improvement over both base and matched smooth on all panels before an artifact trial. First measure predictive benefit. No stream ID.

## Decision

The local alphabet lowered predictive loss on every panel. The smoothed update beat the fast tensor switch on every panel. Reject that switch and test the stronger local update with both base models in RFC 0131.

[Report and raw data](../../research/experiments/2026-12-05-local-alphabet-probes.md)
