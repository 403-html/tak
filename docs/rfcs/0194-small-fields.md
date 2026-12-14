# RFC 0194. Do field histories work on small mixed inputs?

RFC 0189 improved two transfer files, but neither was small enough
for the existing direct profile. Test its model without changing
the allocation formula on 18 independent Calgary streams. Keep
AUTO9's regular prose and raster routes. Compare the remaining
16 complete streams with their matched AUTO9 records. Run SC89
on the other two files for diagnostic accounting only. Never
select an arm by measured size or filename. Require a 1% overall
reduction, a win against all seven local comparators on every file,
and unchanged decoder resource limits before considering integration.
If any gate fails, keep AUTO9. Reserve the system assembler and
/usr/share/common-licenses/BSD for transfer. No extension of the
large block limit in TAK.

## 2. Research format FLD1

Use RFC 0163 sections 1 through 4 with the following changes. Replace
the magic with ASCII FLD1. Keep the 1 MiB block limit, original size,
direct marker, length bounds, CRC-32, caller output limit, truncation
and trailing data rules. Reset all state at block boundaries.

1. Append fielda from RFC 0184 section 3 and the four stack keys from
   RFC 0185 section 3, in that order. Count only ASCII punctuation
   within a line. Include LF when shifting the delimiter history.
   Advance those histories after the byte. Use 28 trees and 59
   weights per row. Keep the match pair last. Depth depends on
   the same first nine keys as in RFC 0163.
2. Use the smallest power of two covering eight times the block
   length, clamped to 2^15 through 2^23. For a table of n entries
   take the upper 32 bits of the unsigned 64-bit product H × n
   where H is the final RFC 0163 lookup hash. Keep the tag and
   four-entry replacement rule. At most 200 MiB hold packed trees.
3. Apply RFC 0176 to the zero frequency before coding each bit.
   Use D = 14, R = 6 and W = 12. Allocate 58,368 rows of 32 signed
   32-bit entries (7,471,104 bytes). The highest used row is
   50,176 + 31 × 256 + 255. The inverse lookup index ranges from
   0 through 6,144. Keep the low five error bits. Update after
   decoding each bit. The underlying mixer uses its own original
   error, independent of calibration. All rows start as specified
   in RFC 0176. No parameter bits follow the block.

RFC 0195 specifies automatic dispatch. See the [experiment](../../research/experiments/2026-12-14-nested.md).

## 3. Decision

The 16 routed files each improved. The sum with the original book1
and pic artifacts is 664,628 bytes, down 6,781. This is a dispatch
screen from separately verified artifacts. Proceed to the combined
automatic policy under RFC 0195.
