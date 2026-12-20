# RFC 0267. Cross the Calgary max6 size at 16 MiB RSS

NRETAIN beats max6 on Calgary with 72,488 KiB peak RSS.
NMASS is fast but misses that size. Test whether a 16 MiB
resident budget can still beat 714,518 bytes. Keep NPROSE
routing and calibration. Limit prefix trees to 2^18, then
2^17 if needed. Require exact restoration, less than 16 MiB
peak RSS in both directions and smaller total than max6.
Check the first and last MiB of enwik9 against the previous
NMASS and PPMd controls with all headers. Keep the 1.25
times xz guard. These are endpoint tests only. No effect on
the billion-byte route or the public format.

## Decision

The 8 MiB tree array passed the Calgary and PPMd screens.
It lost to method 5 on both endpoints. Keep it as a control
for RFCs 0268 and 0269. No method assignment.
See the [measurements and configurations](../../research/experiments/2026-12-20-tiny.md).
