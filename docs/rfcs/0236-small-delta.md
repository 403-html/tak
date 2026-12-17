# RFC 0236. Difference repeated columns before block sorting

RFC 0235 missed Canterbury size and three individual size guards.
A repeated short record can contain a counter or a value that
changes slowly across rows. Test subtracting the byte one stride
back modulo 256 before the existing TBR1 transform. Compare XOR
and a plain column permutation on kennedy.xls. First screen
reversible transforms with the known measured stride 13, charging
one additional byte. Require a smaller complete file than xz.
Use the automatically detected stride in any final experiment.

For the non-raster binaries screen TBR3 and the older fixed
context models against TBR1. If they fail the 1.25 guard, test a
direct FC12 fallback on files with at least one NUL in eight bytes
of the first 64 KiB. Preserve the RFC 0235 gates and transfer split.

## Decision

Reject subtraction as the common transform. It won the spreadsheet
screen but lost on the bitmap. Transposition improved both.
TCF9 kept obj2 within the size guard. Only the direct fallback
among these tested options brought sum within the guard.
See [screens](../../research/experiments/2026-12-17-columns.md).
