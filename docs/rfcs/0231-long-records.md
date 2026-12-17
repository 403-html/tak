# RFC 0231. Recover long literals in records

All four compact 0230 screens missed the log size target. The
full-key control at the same memory budget passed. Timestamps,
paths and markup can repeat for more than six bytes. Test adding
orders nine and sixteen to lean16. Also compare dropping the two
oldest word keys, and replacing two field keys with field number
and column. Keep all seven or nine contiguous histories in depth
as applicable. Screen the log first. Evaluate each passing arm on
MIME XML and Unicode data. Prefer the smallest key count that
passes each size and memory gate. Resolve ties by summed decode
time. Otherwise retain the 0230 control if it passes.

For automatic selection require a UTF-8 prefix, at least 64 complete
lines and at least one ASCII punctuation byte per twelve bytes.
Require either a four-byte line prefix shared by at least 3/4 of
lines or at least four occurrences of the same delimiter on at
least 3/4 of lines (tab, comma, semicolon or vertical bar). In
other punctuated text with at most one distinct four-byte prefix
per five complete lines, test the same arm. Keep the two XML
windows as checks against the 1.25 cap, not selection inputs.
Keep BF11 outside the range 256 KiB through 4 MiB inclusive.
Require the original six wins from 0230 and unchanged Calgary,
standard Canterbury and Large Corpus outputs before adoption.

## Encoder

RL18 is an encoder option. Inspect the first 65,536 bytes in the
eligible range. Reject NUL or malformed UTF-8. Allow an incomplete
final character. Count ASCII punctuation over all sampled bytes.
Split on LF and drop the final fragment. For distinct prefixes take
up to four bytes per line. For the majority test require four bytes.
Apply the tests above in bytes. Defer to BF11 for a balanced
four-symbol input under RFC 0224 or any failed eligibility test.
Otherwise write RF18. No trial compression or per-file hints.

## Private decoder delta

Use the [SF11](0228-compact-capacity.md) direct envelope, checks,
4 MiB blocks, initial state, bit coder, match expert, class and
word updates and three calibration rows. Replace the magic with
ASCII RF18. Limit the power-of-two table to 2^21 trees
(52,428,800 tree bytes). Reset at each block. No stride detection.

Use RFC 0228 notation. Let p be h AND 65535. Set H4 to h.
For i from 5 through 16 set Hi to 317 times the previous H plus
the byte i positions back, substituting zero before the block.
Wrap all key arithmetic to 32 bits. Let C be the eight most recent
FC12 class nibbles, newest low, zero padded. Let L be the first
two bytes of this line in big-endian order, or the first byte
alone if only one is available. Start L and scope S at zero.
After each LF reset both and clear the stack. Push any ASCII
opening parenthesis, square bracket, brace or angle bracket up to
depth 31. Ignore deeper pushes. Pop on any corresponding closing
character regardless of type if nonempty. S is the top byte or zero.

Use these keys in order before observing the current byte.

```text
0, f, p, h AND 16777215, h, H5, H6, H9, H16,
C, W, W XOR rotl(P,11), P XOR f, W XOR rotl(O,9),
(M << 16) OR p,
W XOR rotl(M,21),
(M << 16) OR (min(A,255) << 8) OR f,
(L << 16) XOR W XOR rotl(S,11)
```

Use the first nine keys for contiguous depth. Use 39 mixer features
with one bias, two per key and two for matches. The record_vector
test fixes a two-line payload. No TAK-C identifier changes.

## Decision

Retain the RF18 model for research. RL18 passed all six size
and memory comparisons. Its two selection misses on the reserved
files motivate [RFC 0232](0232-delimited-records.md). The last
enwik9 window changed within the revised guard. The original
RFC 0229 byte identity condition would have failed there.
See the [costs and transfer checks](../../research/experiments/2026-12-17-records.md).
