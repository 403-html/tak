# RFC 0078: Substitute frequent ASCII words before TK32

- Status: Rejected at the held-out size gate
- Date: 2026-11-30
- Scope: Research transform around TK32

Test whether replacing frequent ASCII words with two-byte
codes improves complete TK32 size. Keep case and all
delimiters. Select up to 255 words of length 4 to 32 by
descending count times (length minus two), then bytewise
lexical order. Reset word recognition at fixed 64 KiB
boundaries. Use one dictionary for the whole input. Compare
RFC 0055 with the same encoder applied to the transformed
bytes. Charge the dictionary, wrapper, and complete inner
TK32 artifact. Try the two existing 8 MiB enwik9 windows
and held-out Silesia reymont. Verify all outputs exactly.
Advance if the windows together save at least 0.5%,
reymont improves, and peak RSS stays below 1 GiB.

## Result

The enwik9 windows save 45,425 and 46,673 bytes with the
prototype dictionary header. Reymont adds 174 bytes. All
six trials restore exactly. The fixed transform fails
the held-out gate. RFC 0079 tests size-based selection
with fallback and a checksum-protected wrapper.

[Experiment report](../../research/experiments/2026-11-30-tk32-word-dictionary.md)
