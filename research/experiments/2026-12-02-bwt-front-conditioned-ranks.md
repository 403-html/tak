# Condition run ranks on the front byte

| Input | Control bytes | Candidate bytes |
|---|---:|---:|
| enwik9-124999680-64MiB | 15,518,418 | 15,451,986 |
| enwik9-624951296-64MiB | 14,950,314 | 14,886,670 |
| Calgary, independent files | 847,314 | 867,100 |

The pooled enwik9 windows save 130,076 bytes
(0.427%). Selecting the smallest verified
file reduces Calgary to 845,335 bytes. The selected candidate
wins on 11 of 18 files.
Every candidate restores exactly and stays below 1 GiB peak
process RSS. Advance to full enwik9.

## Reproduction

Use the [RFC 0097 enwik9 windows](2026-12-02-twd9-dictionary-amortization.md)
and each of the 18 [RFC 0054 Calgary files](2026-11-30-raster-column-scan.md).
Use the experimental sources and commands in
[RFC 0103](../../docs/rfcs/0103-bwt-front-conditioned-ranks.md).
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

- [Raw screening results](../../benchmarks/reports/raw/2026-12-02-bwt-front-conditioned-ranks-screen.tsv)
- [Calgary selections](../../benchmarks/reports/raw/2026-12-02-bwt-front-conditioned-ranks-calgary-selection.tsv)

## Full enwik9 verification

| Complete bytes | Encode seconds | Encode MB/s | Encode peak process KiB | Decode and compare seconds | Decode and compare MB/s | Decode peak process KiB |
|---:|---:|---:|---:|---:|---:|---:|
| 201,712,477 | 183.726 | 5.443 | 374,620 | 133.174 | 7.509 | 353,376 |

All one billion bytes restore exactly. The complete file saves
892,616 bytes over TBR1. Its signed distances are
-11,658,423 bytes to stock `xz -9 -T1`,
+2,276,941 bytes to tuned xz, and +4,712,477
bytes to the nominal 197 MB M2 ceiling. The two full
candidate runs overlap on distinct cores. Timings are
descriptive single-run results.

[Raw full-corpus row](../../benchmarks/reports/raw/2026-12-02-bwt-front-conditioned-ranks-enwik9.tsv)

## Selected Calgary costs

The 845,335-byte selection is 40,381 bytes below stock
`xz -9 -T1`. Encode times for the selected streams sum to
3.756 s (0.866 MB/s) with 126,328 KiB peak process RSS.
Recorded decode times sum to 1.776 s (1.831 MB/s) with
48,672 KiB peak process RSS. The original RFC 0054 decoder times
exclude byte comparison. The new measurements include it.
These totals sum individual selected runs. The research search
also ran the alternatives and bears their encode costs.
