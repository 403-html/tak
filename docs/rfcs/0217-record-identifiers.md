# RFC 0217. Retain the identity before a repeated field marker

An offline diagnostic on RFC 0216 found 10,441 byte-equivalents
after one frequent two-byte prefix. The immediately preceding
four bytes can be nearly constant while an earlier field identifies
the column. In the development spreadsheet the fifth previous
byte was especially informative. Do not assign an offset based
on file name. Test restoring both standard fifth and sixth orders
on short-stride regions. As an alternative include a sparse
identifier from beyond the four-byte context by skipping zeros,
up to the current stride. Combine that identifier with the
last byte and with the byte one stride above. Keep the 0210
gates. Test both a full 0216 model and a minimal 0208 variant
with the same keys to ablate secondary mechanisms. Prefer the
smallest passing implementation. Freeze the selected model
before measuring transfer.

## Selection before transfer

Both full variants passed. Both minimal variants failed.
Remove 0214 through 0216 and test sparse identifiers with the
0213 stack without its cross row. Compare a still simpler
alternative using the 0208 keys and the exhaustive stride search
from 0209. Choose the simplest passing arm. If both fail retain
the smaller full arm. Use the existing automatic raster selector
for individual long strides but route short record matches to
the new method. Use the new method directly above 1 MiB through
4 MiB. Preserve FAST12 elsewhere.

## Private decoder delta

MS12 uses the FC12 direct envelope. All integers are unsigned
little-endian. Read ASCII MS12 and an eight-byte output size. Reject
sizes above the caller limit or a caller limit above 2^32 − 1. Until
the remaining size is zero, read four consecutive four-byte fields.

| Offset | Value |
|---:|---|
| 0 | n, the smaller of remaining size and 4,194,304 |
| 4 | direct marker 1 |
| 8 | payload length in 1 through 2n + 8 |
| 12 | CRC-32/ISO-HDLC over n restored bytes |

Read exactly that payload. Reset the FC12 model per block. Decode
n bytes with the existing FC12 bit order, arithmetic coder, padding,
match, mixer and calibration rules. Check the CRC before releasing
the block. Subtract n. Reject invalid fields, truncation, checksum
failure or trailing bytes. CRC does not authenticate data.

Start with lag L = 0. Before each positive multiple of 4096 bytes
within a block, let D(k) sum the popcounts of byte XOR byte k places
earlier over the last 3584 decoded bytes. Choose the smallest minimizer
L over 8 through 512. Set L to zero if D(L) > 3584 or 4D(L) ≥ 3D(1).
The maximum distance is 28672. Use unsigned 32-bit arithmetic.

At L = 0 keep FC12 unchanged. Otherwise only keys 0 through 3
count toward contiguous depth. Write B(i) for the byte i places
back. Define f = B(1), U = B(L), V = B(2L), R = B(L−1) and
T = B(L+1) || U || R. Here || concatenates bytes with the left
operand most significant. Replace keys 4 through 11 in order.

```text
T || f, U || B(2) || f, (U XOR V) || f, U || R || V,
U, U || f, T, U || V
```

For L ≤ 56 replace the first two entries above with I || f
and I || U. Use the first nonzero B(i) for increasing i from
5 through L as I. Use zero if none exists. No extra data,
member offsets or learned weights accompany this stream.

MIX12 is an encoder option. At most 1 MiB, use the existing
RFC 0160 raster test. For a qualifying lag through 56 choose
MS12. For a longer qualifying lag keep RBC1. Break ties toward
smaller lags. Otherwise keep FAST12. Above 1 MiB through 4 MiB
use MS12. Above 4 MiB keep FAST12. The decoder reads only the
method in the header. No existing magic or TAK-C version changes.

## Decision

Retain simple as an opt-in research profile. All file, sequence and
transfer gates passed. The spreadsheet accounts for the complete
Canterbury member improvement. Keep FAST12 as the faster control.
Neither the two-state product nor the more complex sparse arm is
selected. The [report](../../research/experiments/2026-12-16-mixed.md)
includes controls, checks, costs and limitations. The row transition
vector in prefix_mix/rows.rs exercises an unaligned stride and a miss.
