# RFC 0324. Validate the paired reads on the existing Df49 archive

RFC 0322 cut median entropy decode time on small sorted windows.
The change could instead lose time when the full pair table is hot.
After exact transfer run packed then four on the same full enwik9
Df49 file. Require its RFC 0321 digest and the same sorted digest.
Compare every restored byte. Use the same two entropy workers,
1 GB total codec budget, default inverse sorter and checksum pass.
Record time to finish entropy decoding and total time separately.

Treat the single pair as a screen. Keep packed as a candidate only
if it saves 5% or more of entropy time without increasing total time.
Do not update the record sizes or replace the published timing with
a single best observation. The input archive is fixed. No new method
or rank. Stop if checks fail.

## Decision

Keep packed as a research candidate. Time to complete entropy
decoding fell 8.8%. Full elapsed time fell 5.6%. Both restorations
and intermediate digests matched. See the [report](../../research/experiments/2026-12-28-paired.md).
