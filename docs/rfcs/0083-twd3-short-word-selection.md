# RFC 0083: Select short-code words for their actual token cost

- Status: Retained for maximum-compression research selection
- Date: 2026-12-01
- Scope: Maximum-compression encoder research

RFC 0082 assigns one-byte codes to the words that score best
under a two-byte cost. Test a dictionary that ranks short-code
words by count times length minus one, and that lets words of
length three compete for those codes. The remaining entries
use the original two-byte score and minimum length of four.
Freeze both scores and the bytewise tie rule before measuring.

For experimental TWD3, allow lengths from 3 to 32 at indices
0 through 11. Keep lengths from 4 to 32 at all other indices.
The RFC 0082 artifacts remain valid. TWD2 retains its original
minimum length. All other fields, tokens, bounds, and checks
follow RFCs 0079 and 0082.

Use the same inputs and physical accounting as RFC 0082. Compare
against both frozen dictionary sizes and retain the prior selected
artifact on ties or regressions. Advance only if the two enwik9
windows save at least 0.25% against TWD2 and improve in aggregate
over RFC 0082's compact tokens. Require an improvement on at least
one Silesia file against the RFC 0079 selected size, exact restoration,
and peak process RSS below 1 GiB. If the screen passes, run the
full enwik9 encode and exact streaming comparison.

## Result

The candidate saves 25,898 bytes (0.578%) on the enwik9 windows
against TWD2 and improves by 17,907 bytes over RFC 0082.
Dickens saves 28,271 bytes. Reymont keeps the earlier plain
selection. All four candidate decodes restore exactly.
Advance to a full enwik9 encode.

## Full enwik9 verification

The candidate produces a 231,040,611-byte artifact and saves 1,153,263 complete bytes (0.497%)
against RFC 0079. All 1,000,000,000 bytes restore exactly.
Peak process RSS is below 1 GiB for each stage.
Retain the TWD3 candidate for maximum-compression research selection.

[Experiment report](../../research/experiments/2026-12-01-twd3-short-word-selection.md)
