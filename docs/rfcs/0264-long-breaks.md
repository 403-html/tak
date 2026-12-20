# RFC 0264. Paired breaks in long paragraphs

In RFC 0263 the largest long-line window accounted for 49,533
sample bytes on War and Peace and 31,442 on world192.txt.
Require a majority of complete bytes before removing CR.
Keep all other NMEDIUM routes. Test complete files against
NMEDIUM and method 5 on War and Peace. Require a strict size
win and byte-identical Large Corpus artifacts. Check transfer
on Les Misérables. Its sampled widths and CRLF convention were
inspected before this test. Reserve a third new book without
inspection. Require exact restoration, the same resource limits
and no growth against NMEDIUM on either transfer book.

## Research format

NPAIRED uses [NMEDIUM](0262-medium-cache.md) selection.
Consider only inputs that would select MW23. Use complete
LF-terminated lines of the first 65536 bytes. Count all bytes
including CR and LF. For each integer w from 73 through 120
sum the bytes in lines with w−9 through w bytes before LF.
Require some sum above half the bytes in complete lines.
Also require every LF in the whole file to follow CR.

If both conditions hold, delete one CR immediately before
each LF. Keep every other byte including any additional CR.
Encode the result with MW23. Use ASCII MP23 and store the
normalized byte length instead of marker 1. This is a new
private method. Keep the RFC 0262 header, little-endian lengths,
coded size bounds, MSB-first coder, original output size n,
CRC and all other rejection rules. The original size must be
above 1 MiB and at most 8 MiB and the caller limit.

Before allocation require ceil(n/2) through n−1 for the
normalized length m. Decode exactly m bytes by the MW23
payload procedure including separator restoration. Count LF
bytes. Reject unless this count equals n−m. Insert CR before
every LF and verify the checksum over all n restored bytes.
The two simultaneous byte arrays occupy at most 16 MiB.
No selector state or extra model parameters are required.

## Decision

Keep MP23 as a research option. Three complete novels crossed
the method 5 size threshold. The Large Corpus and mixed tar
artifacts were unchanged. The books share a repository and
line convention. Test other document sources before widening
the rule. See the [screens](../../research/experiments/2026-12-20-medium.md).
