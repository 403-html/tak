# Code runs in block-sorted data

| Input | Control bytes | Candidate bytes |
|---|---:|---:|
| enwik9-124999680-64MiB | 16,400,882 | 15,518,418 |
| enwik9-624951296-64MiB | 15,820,026 | 14,950,314 |
| Calgary, independent files | 873,045 | 869,058 |

The pooled enwik9 windows save 1,752,176 bytes
(5.438%). Selecting the smallest verified
file reduces Calgary to 847,314 bytes. The selected candidate
wins on 11 of 18 files.
Every candidate restores exactly and stays below 1 GiB peak
process RSS. Advance to full enwik9.

## Reproduction

Use the [RFC 0097 enwik9 windows](2026-12-02-twd9-dictionary-amortization.md)
and each of the 18 [RFC 0054 Calgary files](2026-11-30-raster-column-scan.md).
Use the experimental sources and commands in
[RFC 0101](../../docs/rfcs/0101-adaptive-bwt-runs.md).
Decode every input and compare its restored bytes with the original.
Measure encode and decode with comparison through `measure.py --cpu-time`.
Select the smallest verified Calgary artifact by complete file size.
Reuse the verified control timings for those prior artifacts.
The selection files record each winning digest. The raw candidate
rows contain wall and CPU time and peak process RSS.

Run one thread per command. Use Linux 6.18.57, Xeon Platinum
8573C, a two-CPU quota and an 8 GiB cgroup memory limit.
Use GCC/G++ 14.2.0 to build libsais, Rust 1.85.0, and Python 3.12.14.
The host ran independent screens on separate cores. Treat
timing as descriptive screening data.

- [Raw screening results](../../benchmarks/reports/raw/2026-12-02-adaptive-bwt-runs-screen.tsv)
- [Calgary selections](../../benchmarks/reports/raw/2026-12-02-adaptive-bwt-runs-calgary-selection.tsv)

## Full enwik9 verification

| Complete bytes | Encode seconds | Encode MB/s | Encode peak process KiB | Decode and compare seconds | Decode and compare MB/s | Decode peak process KiB |
|---:|---:|---:|---:|---:|---:|---:|
| 202,605,093 | 109.844 | 9.104 | 374,780 | 67.257 | 14.868 | 353,440 |

All one billion bytes restore exactly. The complete file saves
10,092,826 bytes from RFC 0097 and remains 3,169,557 bytes above
tuned xz. Entering the 2 MB band requires 201,435,536 bytes or fewer.
This single measured encode ran on CPU 1 and overlapped other
screens. Its timing is descriptive.

[Raw full-corpus row](../../benchmarks/reports/raw/2026-12-02-adaptive-bwt-runs-enwik9.tsv)

## Selected Calgary costs

The 847,314-byte selection is 38,402 bytes below stock
`xz -9 -T1`. Encode times for the selected streams sum to
4.393 s (0.740 MB/s) with 126,328 KiB peak process RSS.
Recorded decode times sum to 2.064 s (1.576 MB/s) with
48,672 KiB peak process RSS. The original RFC 0054 decoder times
exclude byte comparison. The new measurements include it.
These totals sum individual selected runs. The research search
also ran the alternatives and bears their encode costs.
