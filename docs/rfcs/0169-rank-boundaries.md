# RFC 0169. Condition on the move-to-front split

## Problem

The residual tag gives the rank prefix but omits the number of bits
still undecided. The same prefix can split two recent symbols or two
groups of distant symbols. The existing final mixer cannot distinguish
those cases directly. Two adjacent ranks can also straddle a long gap
in last occurrence. The earlier group may then be much more likely.

## Test

Expose the split, remaining depth and adjacent candidates to the final
mixer using decoder-visible information only. Test extra count keys on
the RFC 0166 windows and linker/schema panel. Keep LMJ3 sorting and
model resets. Require 0.1% pooled savings on windows, byte-exact
restoration and at most 1.25 times baseline size per transfer input.
Use the same 1 GiB cap and charge the complete file. Reserve a binary
and XML panel before a full trial.

## Experimental decoding

RSJ3 follows RFC 0162 LMJ3 with the same size, length, primary index,
CRC, end and error rules. Use the RSJ1 model below for each independent
piece. RSJ1 is a runner option for an unframed payload. No new TAK-C
method is assigned. AUTO5 follows AUTO4 with one change. When the raster
detector declines and the file exceeds 200,000,000 bytes, select RSJ3.
No candidate search is needed.

Follow LMJ2 including its joint model and RFC 0157 correction. Determine
three additional integers a, b and d before every binary decision.
For a rank magnitude decision let d be the current level and m be
2^(d+1). For a rank residual let d be the number of lower bits after
the current bit. Let m be (2 prefix + 1) times 2^d, using the full
prefix including its leading one. Subtract one from m on the first
run only. Take a and b from the move-to-front order before the move at
zero-based indices min(255,m−1) and min(255,m) respectively. For both
types of length decision use a=f, b=o and d=g from RFC 0157 instead.

Let age(s) be floor(log2(1 + completed bytes since the last run of s))
and size(s) be floor(log2(1 + length of that run)). Use zero for
unseen end positions and lengths. Write x=age(a), y=age(b). Append
eight keys after the ten RFC 0157 keys, in this order.

~~~text
d, 32d+y, 32x+y, 32size(a)+size(b),
256d+a, 256d+b, 16d+g, 64d+(h mod 64)
~~~

Use 32 tag + i instead of 16 tag + i in the hash for all 18 keys.
The stride separates adjacent tags. Initialize the eight added weights
to zero. Apply the same dot product, update, clamp and collision rules
to all 20 features. The absolute sum is at most 20 × 262144 × 3072,
which fits i64. Old identifiers keep the original stride and weights.

## Decision

Retain RSJ3 for research. AUTO5 passed M2d with exact restoration
on both datasets. [Evidence](../../research/experiments/2026-12-13-rank-boundaries.md)
