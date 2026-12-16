# RFC 0216. Use run support before trusting extrapolation

The row model still misses by 896 bytes. The single-step counter
model in RFC 0211 displaces real matches and RFC 0212 assigns
probability even after a broken run. Instead limit extrapolation
to a run of at least four equal nonzero differences. Keep 0215
vertical calibration and every existing match feature.
Compare a 3/4 byte prior on the extrapolation as in 0212 with
a direct context replacement that models the next byte conditioned
on the predicted value and observed support. The following bits
must still have positive probability on a miss. Keep the same gates.

## Decision

Reject for selection. Both variants improved on vertical but missed method
5. The remaining error concentrated after repeated markers. Test field
identity next.

[Measurements and protocol](../../research/experiments/2026-12-16-mixed.md).
