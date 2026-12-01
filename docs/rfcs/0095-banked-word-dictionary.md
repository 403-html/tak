# RFC 0095: Bank two-byte word dictionary codes

- Status: Retained for maximum-compression research selection
- Date: 2026-12-01
- Scope: Maximum-compression research
- Format change: New research wrapper TWD9

The TWD7 dictionary can substitute 255 words. Test whether more
words can use two-byte codes and reduce the complete TK32
artifact enough to cover their dictionary and literal escapes.
Keep the distributed 16 MiB training rule, original word
boundaries, 96 one-byte codes, and the wide-chain TK32 encoder.
Use four or sixteen additional prefix bytes to support up to
1,024 or 4,096 two-byte entries. Select the least frequent
eligible bytes under the TWD7 rules. Rank the one-byte entries
as in TWD7. Rank remaining words of at least four letters by
count × (length − 2) − (length + 1). Keep positive scores and
break ties in bytewise order.

Screen the two frozen enwik9 windows and Silesia Dickens and
Samba against the exact RFC 0091 artifacts. Require at least
0.5% pooled enwik9 savings and a gain on one Silesia input.
Require exact restoration, charge all bytes, and keep peak
process RSS below 1 GiB. If both candidates pass, advance the
smaller pooled enwik9 artifact to full-corpus verification.

## Decoder

All integer fields are unsigned and little-endian. The wrapper
starts with ASCII TWD9 at offset 0, an eight-byte original size
at offset 4, and CRC-32/ISO-HDLC of the original bytes at offset
12. At offset 16 read a two-byte dictionary count, followed at
offset 18 by a one-byte bank count of 4 or 16. The dictionary
count cannot exceed 96 plus 256 times the bank count.

The dictionary starts at offset 19. Each entry has a one-byte
length and that many ASCII letters. The first 96 entries allow
3 through 32 letters. Other entries allow 4 through 32. Require
distinct words. Read 64 adaptive palette bytes after the last word,
then read the bank prefixes. Append the adaptive palette to the
TWD7 fixed 32 bytes. Require all adaptive palette bytes and bank
prefixes to be distinct and eligible under RFC 0087.
The remaining bytes through physical EOF hold one TK32 stream.

On a bare palette byte, emit the word at its palette index.
On a bank prefix, consume the next unsigned byte, and emit the
word at index 96 + 256 × bank index + next byte. On FF, consume
one byte. Values below 96 represent literal palette bytes.
Values from 96 through 95 plus the bank count represent literal
bank prefixes. FF represents literal FF. Reject other values.
Copy all other bytes. Reject unused word indices and incomplete
tokens. No token alignment or padding is required.

Apply the artifact and original output limits from RFC 0079.
The inner TK32 output limit is the lesser of twice the declared
original size or 2^32 − 1. Verify the inner stream, the original
output size and the CRC. The format is experimental and has no
TAK-C identifier.

## Screening result

Four banks save 155,216 bytes (1.772%) across the two
enwik9 windows. Sixteen banks save 310,953 bytes (3.550%).
Both candidates save bytes on Dickens and Samba. All eight
streams restore exactly and meet the memory limit.
Advance the sixteen-bank arm to full enwik9.

[Experiment report](../../research/experiments/2026-12-01-banked-word-dictionary.md)

## Full enwik9 result

The sixteen-bank artifact uses 218,903,962 bytes and restores
all 1,000,000,000 input bytes exactly. It saves 10,873,437
bytes (4.732%) against RFC 0091 and is 3,229,766 bytes above
xz -9. Both stages stay below 1 GiB peak process RSS.
