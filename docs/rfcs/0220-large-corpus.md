# RFC 0220. Test the direct cutoff on the Canterbury Large Corpus

A switch from MS12 to LMJ2 at 4 MiB might discard useful context.
Test EX12 and forced MS12 against ZPAQ method 5 and xz -9 -T1
on all three members of the Canterbury Large Corpus separately.
Score the sum of complete files. Retain the current selector if
it wins, otherwise locate the largest deficit and require a new
candidate to improve the total and beat both external totals.
Require exact cmp and a decimal GB per process. Warm up and run
five measured repetitions before publishing a win. Freeze the
candidate before testing the first and last 6 MiB of enwik9 and
the system Python binary. Reject any transfer file over 1.25
times EX12. Check all Calgary and Canterbury standard files.

## Decision

Reject lifting MS12 alone. It increased the four-symbol file from
1,125,090 to 1,131,215 bytes. EX12 lost the complete total to method
5 by 6,001 bytes. Test text capacity and sparse alphabets separately.

[Measurements](../../research/experiments/2026-12-17-large.md).
