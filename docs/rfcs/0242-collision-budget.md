# RFC 0242. Test forgotten history against collision pressure

A count rule changes both the prediction and which context a
full set evicts. Separate the effects on small inputs by doubling
and quadrupling the nominal slot count for AUTO10. Repeat the
fourfold arm with the best fading rule of RFC 0241. Retain the
2^15 lower bound and increase the cap to 2^25 for this screen.
Reject any process above the decimal GB limit. Preserve the same
five files, transfer panels and gates. Require improvement over
the corresponding unchanged allocation.

## Decision

Four times the table saved 196 bytes on the original screen and 215
with fading. Reject the extra allocation. Its marginal gain is below
0.5% even on the five files. Do not spend over 800 MiB of tree
storage for a full trial.
[Results and limitations](../../research/experiments/2026-12-17-lags.md).
