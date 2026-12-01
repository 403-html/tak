# Increase the TWD9 dictionary capacity

[RFC 0096](../../docs/rfcs/0096-twd9-dictionary-capacity.md)
tests 32 and 64 two-byte code banks against the sixteen-bank
RFC 0095 control.

| Input | Banks | Control bytes | Candidate bytes | Encode MB/s | Encode peak process KiB | Decode and compare MB/s | Decode peak process KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| enwik9-124999680-16MiB | 32 | 4,310,083 | 4,290,760 | 0.694 | 153,500 | 1.671 | 50,748 |
| enwik9-124999680-16MiB | 64 | 4,310,083 | 4,325,454 | 0.620 | 159,516 | 1.470 | 53,532 |
| enwik9-624951296-16MiB | 32 | 4,139,262 | 4,126,118 | 0.660 | 153,552 | 1.821 | 50,960 |
| enwik9-624951296-16MiB | 64 | 4,139,262 | 4,166,164 | 0.697 | 159,860 | 1.838 | 53,952 |
| dickens | 32 | 2,568,224 | 2,565,893 | 0.666 | 140,084 | 1.741 | 41,360 |
| dickens | 64 | 2,568,224 | 2,608,393 | 0.719 | 147,760 | 1.625 | 45,468 |
| samba | 32 | 4,257,968 | 4,272,749 | 0.298 | 170,724 | 2.143 | 62,296 |
| samba | 64 | 4,257,968 | 4,309,016 | 0.291 | 172,624 | 2.093 | 63,252 |

The 32-bank arm changes pooled enwik9 size by -32,467
bytes (-0.384%). The 64-bank arm changes
it by +42,273 bytes (+0.500%).
All eight trials restore exactly.

## Reproduction

Use the [RFC 0095 pipeline](2026-12-01-banked-word-dictionary.md)
with `--banks 32` or `--banks 64`. Charge the complete wrapper
and compare every decoded byte with the original. Encode
time measures a single candidate including preparation and
assembly. The raw rows include timing and memory for each stage.

Use RFC 0096 source, one codec thread pinned to CPU 2, and
the host from RFC 0095. The RFC 0095 full run occupied CPU 1
during this single-run screen. The control was recorded separately.
Treat timing as descriptive.

[Raw screening rows](../../benchmarks/reports/raw/2026-12-01-twd9-dictionary-capacity-screen.tsv)
