# RFC 0257. Detect wrapped paragraphs inside mixed text

NCACHE misses the recorded max6 size on one Calgary member.
Technical documents can interleave short directives and wrapped
prose. Counting lines gives both equal weight. Count bytes in
the same ten-length window instead. Keep the existing line test
and require at least 64 complete lines in the sample. Keep the
raster routes first. Use the existing CW10 frame with no new
parameters. Check book2 first, then all affected development
members. Require a strict size win on every Calgary file against
the archived max6 sizes, no regression in either corpus total
versus NCACHE, the same resource and integrity checks and no
per-file loss to method 5 on Canterbury. Stop if book2 misses.
This tests selection independently of the RFC 0255 time gate.

At half of complete bytes, the largest window (31,475 bytes)
still cannot select book2. Screen a two-fifths threshold fixed
before coding. Treat the choice as development tuning.

## Decision

Reject the unrestricted rule. Folding saved 1,616 bytes on
book2 and 2,251 on Calgary overall. The two changed Canterbury
files grew by 59 bytes in total. See the [screen](../../research/experiments/2026-12-19-cache.md).
