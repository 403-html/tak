# RFC 0228. Keep sparse observations longer with fewer keys

RFC 0227 missed the tighter size target by 231 bytes with twelve
keys and 3,789 with ten. The 2^21 tree cap leaves roughly half of
method 5's peak unused. Double the cap to 2^22 on both arms.
Compare the same capacity on the ten-key arm with the sixth order
(order five) restored. Limit contiguous depth to six in that case.
Keep the smallest number of keys passing both size and RSS screens.
If none passes, reject this direction. Use the same fixed gates as
0225 and reserve 0227 transfer files until selection.

## Selection and private decoder

The ten-key arm missed method 5 on bible.txt. Both eleven and
twelve passed the size and RSS screen. Freeze eleven. BF11 calls
the [MC12 selector](0224-copy-evidence.md) with one substitution.
When MC12 would select MF12, select SF11 instead. All other streams
retain their original methods. No trial encoding or extra parameters.

SF11 is a private research method. Use the complete MS12 framing,
limits and rejection conditions in [0217](0217-record-identifiers.md)
with ASCII SF11 and the following predictor in place of row prediction.
There is no stride estimation. Use the calibrated FC12 arithmetic
coder, state transitions, hash, lookup, match expert, byte classes,
word updates and three interaction calibration rows. Use exactly
2^22 trees at most. Allocate the next power of two at or above
eight times the block size clamped to 2^15 through 2^22 trees.

Let h be the last four bytes, newest least significant, zero padded.
Let f be the last byte, b5 the fifth byte back or zero, W the
current word hash, P and O the preceding two completed word hashes.
Start M and A at zero. After newline or ASCII punctuation set M
to that byte and A to zero. Otherwise increment A. Use unsigned
32-bit wrapping arithmetic and rotate left within 32 bits.

Use these eleven keys in order, even after binary bytes.

```text
0, f, h & 65535, h & 16777215, h, h*317 + b5,
W, W XOR rotl(P,11), P XOR f, W XOR rotl(O,9),
(M << 16) | (min(A,255) << 8) | f
```

Only the first six contribute to contiguous depth. Use 25 mixer
features, one bias, two per key and the two match features. Keep
the FC12 error update, clamping, bit ordering and payload termination.
The compact_fields_vector test fixes a sample payload. Decoder
memory includes 104,857,600 tree bytes at the cap. No existing magic,
TAK-C field or public CLI behavior changes.

## Decision

Retain BF11 as an opt-in research profile. All five comparisons
passed on each Large Corpus member. Transfer stayed within the
1.25 cap, but several individual comparisons favored method 5.
Keep MC12 for smaller text artifacts.
[Costs and limitations](../../research/experiments/2026-12-17-field-budget.md).
