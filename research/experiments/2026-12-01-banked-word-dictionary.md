# Bank two-byte word dictionary codes

[RFC 0095](../../docs/rfcs/0095-banked-word-dictionary.md)
compares TWD7 with TWD9. TWD9 retains 96 one-byte codes and uses
four or sixteen additional prefix bytes to encode more words with
two bytes.

| Input | Banks | Control bytes | Candidate bytes | Encode MB/s | Encode peak process KiB | Decode and compare MB/s | Decode peak process KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| enwik9-124999680-16MiB | 4 | 4,478,609 | 4,395,295 | 0.966 | 148,636 | 2.881 | 49,552 |
| enwik9-124999680-16MiB | 16 | 4,478,609 | 4,310,083 | 0.511 | 150,376 | 1.404 | 49,684 |
| enwik9-624951296-16MiB | 4 | 4,281,689 | 4,209,787 | 0.745 | 148,380 | 3.306 | 49,240 |
| enwik9-624951296-16MiB | 16 | 4,281,689 | 4,139,262 | 1.067 | 150,352 | 3.030 | 49,592 |
| dickens | 4 | 2,674,001 | 2,617,781 | 0.959 | 132,692 | 2.679 | 38,592 |
| dickens | 16 | 2,674,001 | 2,568,224 | 1.187 | 135,328 | 3.062 | 39,436 |
| samba | 4 | 4,311,120 | 4,269,515 | 0.465 | 171,572 | 3.807 | 63,436 |
| samba | 16 | 4,311,120 | 4,257,968 | 0.477 | 170,696 | 3.812 | 62,480 |

The four-bank arm saves 155,216 bytes (1.772%)
on pooled enwik9 windows. The sixteen-bank arm saves 310,953
bytes (3.550%). All eight trials restore exactly.
The screen uses complete physical artifacts. The control was measured
in RFC 0091. Timings are single-run screens.

## Reproduction

Use the [RFC 0091 input files and pipeline](2026-12-01-twd7-larger-training-budget.md).
Run `banked_dictionary.py prepare INPUT RAW HEADER --banks 4` or
`--banks 16`. Encode RAW with the existing wide-chain TK32 encoder
and concatenate HEADER with that stream to form ARTIFACT. Run
`banked_dictionary.py decode CODEC ARTIFACT --max-output BYTES`
and compare stdout with the original input. Use `pipefail`, one
codec thread, CPU 1, and RAM-backed scratch. Encode rates include
preparation, a single payload encode, and assembly. Search cost
includes those stages for each tested candidate. The raw rows
give wall time, CPU time, memory, sizes, digests and restoration status.

Source `d934e90` with RFC 0095. OS, CPU, quota, memory limit,
Rust and Python versions follow RFC 0088.

[Raw screening rows](../../benchmarks/reports/raw/2026-12-01-banked-word-dictionary-screen.tsv)

## Full enwik9 verification

| Banks | Complete bytes | Encode s | Encode MB/s | Encode peak process KiB | Decode and compare s | Decode and compare MB/s | Decode peak process KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| 16 | 218,903,962 | 1407.308 | 0.711 | 280,004 | 417.973 | 2.392 | 108,192 |

The candidate changes the complete size by -10,873,437 bytes
relative to RFC 0091. It restores all 1,000,000,000 bytes exactly.
Its signed distances are +3,229,766 bytes to xz -9,
-16,424,977 bytes to Zstandard -19, and +21,903,962
bytes to the nominal 197 MB M2 threshold. The 5 MB band above xz
ends at 220,674,196 bytes. The candidate is -1,770,234
bytes relative to that bound. The selected full encode includes no
other candidate. One run per direction.
The RFC 0096 screens and full trial overlapped on CPU 2.
Treat timing as descriptive.

[Raw full-corpus row](../../benchmarks/reports/raw/2026-12-01-banked-word-dictionary-enwik9.tsv)
