# RFC 0252. Cache one tree per nibble

NMASS loses all fourteen sorted Calgary inputs to PPMd. Test direct
prediction with a bounded number of byte and word contexts. Load
four levels of counts per context together. Use a single replacement
slot per tree instead of the four-way search in RFC 0163. Keep the
NSLIM raster and column routes. Count the entire frame. Compare
against NMASS on Calgary. Target fewer than 730,326 bytes (lrzip
with ZPAQ) while measuring both directions against xz and PPMd.
Test whether shrinking the mixer and avoiding a sort can keep
the xz encode advantage. Reject any byte mismatch, process above
1 GB or member above 1.25 times xz size. Reserve Canterbury,
the RFC 0249 transfer panels and additional unseen files for
the frozen implementation. No public format change.

## Decision

The eight-context screen cleared the lrzip size target. It lost
the xz encode advantage. Keep NMASS as the faster profile. Continue
as a separate size and latency experiment. Canterbury became
development data after the first transfer failure. Preserve the
reserved system files for transfer. See the [experiment](../../research/experiments/2026-12-19-cache.md).
