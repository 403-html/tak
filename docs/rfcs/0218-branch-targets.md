# RFC 0218. Repeated relative targets in executable data

## Hypothesis and gates

A call at two different positions can reach the same target. Literal
byte contexts miss that equality. Replace relative low 24 bits by
block-relative targets for E8 and E9 followed by four bytes ending in
00 or FF. Retain the high byte. Skip all five bytes on a match.
The condition is invariant under the change. Use MS12 on transformed
bytes. Restrict automatic selection to little-endian x86-64 ELF files
through 4 MiB. No filename or section map. Compare E8 alone too.

Screen Debian bash and tar against MIX12, xz -9 -T1 and ZPAQ method 5.
Require a reduction over MIX12 on both, then freeze the smaller total.
Reserve openssl, curl and make for transfer. Target a smaller aggregate
than both external compressors on development and transfer. Reject
any transfer file over 1.25 times MIX12. Check all Calgary and
Canterbury files for regressions. Use complete artifacts and exact cmp,
one worker under 1,000,000,000 bytes per process. Warm up and repeat
five times for a successful candidate. Keep enwik9 routing unchanged.

## Rejection

The invariant above is false. An earlier rejected marker can inspect
a high byte that a subsequent transform changes. The tar restore failed
CRC. Discard both variants under this rule. See RFC 0219.

A six-byte counterexample is `e8 e8 fa ff fe 00`. The first operand
ends in FE and fails the filter. Starting at the second E8 adds 6
to FEFFFA modulo 2^24. That changes FE to FF. The decoder now acts
on the first E8. The apparent Bash saving cannot qualify after this
failure. [Results](../../research/experiments/2026-12-17-targets.md).
