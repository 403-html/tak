# Double the block-sorting window

| Input | TBR1 64 MiB bytes | TBR4 128 MiB bytes |
|---|---:|---:|
| enwik9-124999680-128MiB | 30,453,749 | 29,465,155 |
| enwik9-624951296-128MiB | 29,614,094 | 28,676,046 |
| Calgary, independent files | 869,058 | 869,058 |

The larger block saves 1,926,642 bytes (3.207%)
across the two 128 MiB windows. Every candidate restores exactly.
TBR4 and TBR1 produce the same sizes on each Calgary input.
The selected Calgary ensemble keeps the earlier choice on ties.

Extract 134,217,728 bytes from enwik9 at each offset in the
table. Use [RFC 0101](../../docs/rfcs/0101-adaptive-bwt-runs.md)
and [RFC 0104](../../docs/rfcs/0104-bwt-larger-blocks.md).
Measure one thread and one run per arm with `measure.py --cpu-time`,
including the byte comparison in the decode timing. Use the same
host and tool versions as RFC 0101. Pin the screening control
to CPU 1 and the candidate to CPU 2. Timing is descriptive.

[Raw screening rows](../../benchmarks/reports/raw/2026-12-02-bwt-larger-blocks-screen.tsv)

## Full enwik9 verification

| Complete bytes | Encode seconds | Encode MB/s | Encode peak process KiB | Decode and compare seconds | Decode and compare MB/s | Decode peak process KiB |
|---:|---:|---:|---:|---:|---:|---:|
| 196,977,201 | 182.063 | 5.493 | 715,036 | 120.521 | 8.297 | 694,740 |

All one billion bytes restore exactly. The complete file saves
5,627,892 bytes over TBR1. Its signed distances are
-16,393,699 bytes to stock `xz -9 -T1`,
-2,458,335 bytes to tuned xz, and -22,799
bytes to the nominal 197 MB M2 ceiling. The two full
candidate runs overlap on distinct cores. Timings are
descriptive single-run results.

[Raw full-corpus row](../../benchmarks/reports/raw/2026-12-02-bwt-larger-blocks-enwik9.tsv)

TBR4 alone totals 869,058 bytes on the 18 Calgary files,
16,658 bytes below stock xz -9 with one thread. The
[RFC 0103 per-file selection](2026-12-02-bwt-front-conditioned-ranks.md)
combines TBR1, TBR3, and RFC 0054 artifacts for 845,335 bytes.

The shared runner reproduced the full TBR4 artifact byte for
byte with SHA-256
`649f7690c95ab6d96b58f01059feef13cbbd246c2a469c69151b766a92186974`.
The replay also restored the original one billion bytes exactly.
All 54 individual Calgary artifacts across TBR1, TBR3, and TBR4
replayed with their recorded digests. The wrapper rejected the
tested invalid magic, truncation, trailing-byte, output-limit,
and checksum cases for each profile.
