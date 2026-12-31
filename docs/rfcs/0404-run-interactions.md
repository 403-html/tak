# RFC 0404. Trade history depth for probability resolution

Does the effect of a run pair change with the current
forecast? DM02 learns a single signed correction per group
and four-run pattern. It cannot give opposite signs to
different forecasts in the same cell.

Use the last two completed run classes and 16 bins of the
DB96 probability of zero (Pair), or three and four bins
(Triple). Keep the 256 cells per group and the DM02 prior.
Use the last two classes alone (Short) and replace the
probability bin of Pair by the group counter modulo 16
(Rotate) as controls. Use DP04, DT04, DS04 and DR04.
Keep DM02 as the reference. No public method changes.

Use RFC 0402 complete panels and resource limits. Select
the smaller of Pair and Triple only if it beats all controls
in development total and DM02 in at least two windows.
Require smaller totals than DM02 on endpoints and Calgary,
exact restoration and at most 10% median decoder time
growth per panel before full validation. Stop on failure.

## Selection

Triple saved 92 development bytes, 50 across endpoints and
126 across Calgary. Advance only Triple to repeated decoding.
See the [report](../../research/experiments/2026-12-31-interactions.md).

The largest median decode time increase was 3.8%. All
repeat outputs matched. Advance to RFC 0407.
