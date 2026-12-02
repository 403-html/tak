# Measure TWD9 dictionary costs on longer inputs

The candidate uses 64 banks. The control uses 32 banks.
The complete artifacts include their dictionaries and wrapper metadata.

| Input | Control bytes | Candidate bytes | Size difference | Candidate encode MB/s | Encode peak process KiB | Candidate decode and compare MB/s | Decode peak process KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| enwik9-124999680-64MiB | 16,531,274 | 16,400,882 | -130,392 | 0.713 | 193,164 | 1.679 | 85,956 |
| enwik9-624951296-64MiB | 15,940,237 | 15,820,026 | -120,211 | 0.668 | 193,676 | 1.748 | 86,816 |
| silesia-four | 8,775,250 | 8,769,045 | -6,205 | 0.345 | 188,384 | 1.817 | 79,384 |

The candidate changes pooled enwik9 size by -250,603
bytes (-0.772%). All streams restore
exactly. Advance the candidate to full enwik9.

## Reproduction

Use the [RFC 0096 pipeline](2026-12-01-twd9-dictionary-capacity.md).
Take 67,108,864 bytes at each recorded enwik9 offset in the
table and concatenate the Silesia Dickens, Reymont, Samba
and XML files for the transfer input. The raw rows identify
each exact input by digest. Use `--banks 32` and `--banks 64` with the wide-chain TK32 encoder.

Source `65d9386` plus the applicable experimental encoder patch.
Use Linux 6.18.57, Intel Xeon Platinum 8573C, a two-CPU quota,
8 GiB cgroup memory, Rust 1.85.0 and Python 3.12.14. Run one
codec thread for each command. Pin the first window and transfer input to CPU 1 and the second window to CPU 2.
The tests overlap on separate cores. Treat timings as
descriptive single-run screens.

[Raw screening rows](../../benchmarks/reports/raw/2026-12-02-twd9-dictionary-amortization-screen.tsv)

## Full enwik9 verification

| Complete bytes | Encode s | Encode MB/s | Encode peak process KiB | Decode and compare s | Decode and compare MB/s | Decode peak process KiB |
|---:|---:|---:|---:|---:|---:|---:|
| 212,697,919 | 1416.745 | 0.706 | 287,036 | 306.188 | 3.266 | 112,020 |

The complete candidate changes size by -2,855,168 bytes
relative to RFC 0096. All 1,000,000,000 restored bytes match.
Its signed distances are -672,981 bytes to stock
`xz -9 -T1`, +13,262,383 bytes to the tuned xz
result, and +15,697,919 bytes to the 197 MB M2 target.

Encode time covers one candidate, including preparation and
assembly. Decode time includes comparison with the source.
The prior TAK result was measured separately. The full encode ran
on CPU 2 and overlapped other screening runs and local checks.
Each direction has one run. Treat timing as descriptive.

[Raw full-corpus row](../../benchmarks/reports/raw/2026-12-02-twd9-dictionary-amortization-enwik9.tsv)
