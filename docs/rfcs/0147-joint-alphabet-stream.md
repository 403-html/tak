# RFC 0147. Preserve the two-site posterior in a complete stream

RFC 0146 demonstrated a non-product posterior after observing a rank. Test the value of retaining its dependence between visits to the same front byte. JAC1 keeps the joint table. JAP1 projects onto its marginals. Freeze ELS1 framing, run-length model, transform, range coder, histories and processing costs apart from the projection. Test exact artifacts on the RFC 0146 Calgary, transfer, reserved (ar, libsqlite3, ISO JSON) and enwik9 window panels. Require JAC1 to beat JAP1 and ELS1 on all four pooled panels before measuring both on full enwik9. Also disclose readelf/MPL and strip/mime/font results independently. Preserve the 1 GiB per-process limit.

## Integer operations

Use Q=65536 and ELS1 rank intervals and bit updates. Store four Q16 cell masses for each front byte in RFC 0146 order, initially Q/4 each. For an active rank allocate short mass floor(3*hot_short*n/(4*(n+d))) and long mass floor(3*hot_long/4), with the RFC 0143 eligible count and diversity. Subtract these masses from their corresponding cells and save the four residuals. After the rank distribute its final base mass across these residuals in proportion to their prior mass. For each cell take the difference of consecutive floored cumulative shares. Add the final short and long masses to the respective hot cells.

Transition pairs (0,1), (2,3), (0,2), (1,3) in that order. For pair (a,b) store floor((511a+b+256)/512) in the first cell and the remaining pair mass in the second. Let H and L be the resulting hot and long marginals, B the hot-long cell and T=floor((31*original_hot+H+16)/32). For JAP1 replace B with round(T*L/Q). For JAC1, if T>H add round((T−H)*cold_long/(Q−H)) to B. If T<H subtract round((H−T)*B/H). Set the new cells to (Q−T−L+B,L−B,T−B,B). Round by adding half the integer denominator, rounded down, before unsigned division. Inactive ranks follow ELS1. All products fit u64.

The RFC 0135 independent rank-path trace gives hexadecimal JAC1 784db05664fbe05b and JAP1 34534ad6c5b4124a.

## Decision

JAC1 passed the pooled screens and restored full enwik9 from 182,483,911 bytes. [Measurements and controls](../../research/experiments/2026-12-12-joint-stream.md)
