# RFC 0367. Learn when to override the newest successor

RFC 0365 hard replacement can discard the newest prediction.
Instead keep the Dp78 chain unchanged and add one signed input
to each classical mixer. Compute both rank or singleton decisions
as in RFC 0365 strict. Encode a live left decision as +1, right
as −1 and absence as zero. Subtract newest from strict and
multiply by 256. Agreement contributes zero. This also covers
the case where one forecast remains live after the other fails.
Compare with the strict input alone at 256 and an all-zero
input. Carry the same strict source in all arms. No new rank.

Require zero to reproduce dense streams after marker normalization.
Use the RFC 0365 gates against dense and require the selected
method to beat strict on development. Advance only the smallest
qualifying nonzero arm. Require wins against the direct input
before crediting contrast. Keep 1 GB per process and the same
historical transfer panels. No new public format.

Decision. Reject. Zero reproduced all three control streams
after marker normalization. Direct saved 12 bytes and contrast
saved two. Neither passed development. See the [report](../../research/experiments/2026-12-29-successor.md).
