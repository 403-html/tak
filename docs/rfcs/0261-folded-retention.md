# RFC 0261. Retain more distant prose phrases

Both word combinations in RFC 0260 failed. FW12 cleared the
size gate but uses twice as many contexts. Test whether CW10
loses useful histories to collisions. Compare doubling and
quadrupling the tree cap with the same keys and updates. Select
the smallest cap beating lrzip on plrabn12.txt. Use unchanged
NPROSE routing elsewhere. Require the RFC 0260 size and memory
gates. If neither works, test FW12 on regular lines only.
Keep CW10 for mixed-width documents. Never select by filename.

## Research format

NRETAIN follows [RFC 0259](0259-wide-paragraphs.md). Use the
existing methods except when CW10 is selected for more than
131072 input bytes. In that case write ASCII CW11. This is a
research identifier only. Older readers reject it.

Decode CW11 exactly as [CW10](0256-short-row-cache.md), with
one change. Clamp the rounded tree count to 16384 through
2097152. Use that count for the hash mask. The tree array
requires at most 64 MiB with 32-byte slots. No model is sent.
Keep the little-endian direct frame, marker 1, MSB-first coding,
1 MiB output limit, caller limit, separator restoration and
CRC check. Reject unknown identifiers, invalid lengths, excess
padding reads, trailing bytes and checksum errors as in RFC 0256.
Never retry a failed decode with the old cap.

## Decision

Keep CW11 for research. The smaller increase cleared the
file-size gate. All six affected development files improved.
A new Gutenberg text also crossed the lrzip threshold. The cost
is about 32 MiB more memory and higher aggregate decode time
than NPROSE. See the [experiment](../../research/experiments/2026-12-19-retention.md).
