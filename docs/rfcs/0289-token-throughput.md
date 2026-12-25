# RFC 0289. Batch dictionary processing

Can batched CRC calculation, buffered expansion and a small exact
word lookup reduce DH01 substitution and expansion time by at
least 15% each without changing a single intermediate byte?

Use the RFC 0288 release build at 1a37b95 as control. Time both
token stages on full enwik9 with a warm-up and five paired runs.
Alternate order. Require identical dictionary, substituted file
and restoration against the verified full artifact. Reject any
mismatch or process above the decimal GB limit. Check complete
artifacts on the three existing enwik9 windows, both endpoints
and 18 Calgary files. Count all metadata. Do not infer a full
codec speedup from component measurements. Keep the stream,
sample, entropy model and sort unchanged.

## Implementation and compatibility

Use slicing-by-eight CRC-32 with the same reflected polynomial
and initial and final complements. Keep the 64 KiB input buffer
across scans. Index words of length L at least two by
(257 L + 31 first + second) modulo 4096. Compare every candidate
in the bucket by length and bytes. Never substitute a prefix.
On expansion, buffer at most 65,583 bytes. Check the batch
length against the remaining output allowance before writing.
The final checks and single-level expansion rule still apply.
No new identifier or decoder metadata.

## Decision

Accept the implementation. Median stage times fell by 50.7%
and 53.1% with identical bytes. See the [measurements](../../research/experiments/2026-12-25-token-speed.md).
