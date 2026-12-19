# RFC 0256. Skip unchanged bytes on short rows

MS12 dominates Canterbury time in RFC 0255. Test using the same
ten-tree cache with the RFC 0217 stride detector. Keep four
contiguous contexts and six row keys. Compare that with an
explicit flag for equality with the byte one row back. Update
history on all bytes. Use kennedy.xls as development data. Require
a smaller complete file than ZPAQ method 5, lower latency in both
directions than MS12 and exact recovery. Also check limiting
calibration to the folded path to reduce Calgary time. Retain the
RFC 0255 aggregate gates and use the same held-out split.

## Research decoder

Use the [RFC 0233 envelope](0233-native-small.md), limits and
rejections. Four new ASCII identifiers CN10, CL10, CW10 and CR10
use the direct marker 1. No stride follows it. The original size
is at most 1 MiB. Empty input has only the 12-byte header.
Otherwise decode the payload at byte 28 with the RFC 0163
arithmetic coder, MSB first. Reject over 30 implicit zero bits,
incorrect extents and CRC-32/ISO-HDLC mismatch after reconstruction.
These identifiers have no TAK-C assignment. Older readers reject
them. No existing method changes.

Both selectors use the RFC 0234 minimum-distance lag. Emit CR10
for a qualifying lag through 56, otherwise the existing [SP01](0248-slim.md)
with its two-byte stride for a qualifying longer lag. Without
a lag emit CW10 for regular lines. Use CN10 otherwise for
small-cache, CL10 otherwise for small-light. Selection uses
the input once before coding. Decoding only uses the identifier.

### Byte state

Use [RFC 0163](0163-prefix-experts.md) sections 2 and 3 for
zero initialization, histories, hash H, 32-bit wrapping arithmetic
and matches. Reduce the position table to 131072 entries and use
the low 17 hash bits. Define B(i) as the byte i positions back,
zero before the block. The ordinary text keys in order are

    f, pair, h AND 0xffffff, h, e(5), w, w XOR R(u,11),
    c, w XOR R(v,9), e(6)

If any of the last four classes is 6 or 7, use

    0, f, pair, h AND 0xffffff, h, B(2), h AND 0xff00ff,
    256 B(4)+B(8), 256 B(2)+B(4), 256 B(8)+B(16)

Only CR10 infers a lag L. Start at zero. At each positive
multiple of 4096 decoded bytes minimize the pair (D(L), L)
for L from 8 through 512. D counts differing bits between
the last 3584 bytes and those L positions earlier. Set L to
zero if D(L) exceeds 3584 or 4 D(L) is at least 3 D(1).
While L is positive override both key lists. Let A=B(L),
T=B(2L), J=65536 B(L+1)+256 A+B(L−1). For L through 56,
let I be the first nonzero byte in B(5) through B(L) or zero.
Set X=256 I+f and Y=256 I+A. For larger L set X=256 J+f
and Y=65536 A+pair. Use

    0, f, pair, h AND 0xffffff, X, Y, 256 (A XOR T)+f,
    A, 256 A+f, J

### Nibble lookup

Use the RFC 0163 prefix P, shifts s, hash x per key and node
index. Round eight times the byte length up to a power of two,
clamped to 16384 through 1048576 trees. Each has a tag and 15
count pairs. Use (x >> 16) OR 1 for the tag. Probe j = x modulo
tree count then j XOR 1. Choose the first tag match. On a miss
choose the lower root count sum, preferring j on ties, and start
a zero tree with the new tag. Copy all ten trees before changing
any slot. Work on these private copies for four bits. Write them
back in key order. The last write wins a collision.

### Frequencies

Read the ten current count pairs. Use section 4 of RFC 0163
for log odds, purity and match terms. Append odds then purity
for each key, then bias 256, the two match terms and zero.
Use the same four rows with depth restricted to the first
five keys. Use [RFC 0157](0157-run-mixing.md) to invert the
signed 64-bit dot product of the inputs with the sum of those
rows after flooring division by 65536 and clamping to ±3072.

CL10 uses the resulting zero frequency q directly. The other
three use [RFC 0205](0205-fractional-tree.md) interpolation,
including its error history and updates. Use the uncalibrated q to update all four mixer
rows. For each input add the product
of that input and (4096 times the zero indicator minus q)
divided toward zero by 4096 before position 16384, 8192 before
131072 thereafter and 16384 for the rest. Clamp each weight
to ±262144. Increment the observed count up to 255. Replace an
opposite count a above five by 5+floor((a−5)/8). Append each
bit to P and update match activity as in RFC 0163.

For CW10 reject LF in the primary output, then recover separators
with [RFC 0180](0180-wrap-prediction.md) in the same coder.
The tree array needs at most 32 MiB with a two-byte state index
per pair. Calibration adds 3 MiB. No model data is external.

This complete CN10 example decodes to ASCII `banana bandana`.

    43 4e 31 30 0e 00 00 00 00 00 00 00 0e 00 00 00
    01 00 00 00 0d 00 00 00 bf 9a 0d 87 62 68 f3 ce
    b2 3a ce ec 35 ad 49 2b 50

## Decision

Keep direct row contexts. The explicit flag cost 12,801 extra
bytes on kennedy.xls. Direct coding won both time comparisons
with MS12 in screening. Neither initial cache profile cleared
the complete speed gate. See the
[report](../../research/experiments/2026-12-19-cache.md).
