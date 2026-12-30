# RFC 0385. Which history needs more rows?

RFC 0384 found that admission helped the third sorted piece.
Does the small five-run histogram cause at least half the
5,333-byte loss to Dp78? Give extendedcopy 8,192 long rows
instead of 1,024. As an equal-cost control, leave the long
bank alone and increase both short banks from 1,536 to 5,120
rows each. Each adds 7,168 rows of 13 bytes. Keep the same
51,200 copy entries, admission, fallback, rank and coder.
The larger set index overlaps more exact tag bits. The tag
and index together still recover every key.

Use the RFC 0384 third piece, two concurrent single-worker
arms and 480 MB each. Require exact restoration. Compare with
the recorded extendedcopy payload of 19,995,009 bytes. Run
complete RFC 0382 panels only for a candidate saving at least
2,667 bytes with at most 10% more decode time. If both pass,
choose the smaller payload. Require smaller complete sums
than dense on all panels before full validation. Use private
Dl85 and Ds85 markers only for these builds. No wire change.
The piece is a diagnostic selected after observing a loss.

## Decision

Neither arm qualified. Long saved 2,657 bytes and short saved
1,288. Both restored the input exactly. See the
[report](../../research/experiments/2026-12-30-capacity.md).
