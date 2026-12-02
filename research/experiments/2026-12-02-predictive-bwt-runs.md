# Remove long predicted repeats before block sorting

| Input | Control bytes | Candidate bytes |
|---|---:|---:|
| enwik9-124999680-64MiB | 15,518,418 | 15,540,851 |
| enwik9-624951296-64MiB | 14,950,314 | 14,998,457 |
| Calgary, independent files | 847,314 | 870,045 |

The pooled enwik9 windows save -70,576 bytes
(-0.232%). Selecting the smallest verified
file reduces Calgary to 845,396 bytes. The selected candidate
wins on 8 of 18 files.
Every candidate restores exactly and stays below 1 GiB peak
process RSS. Keep the earlier profile at the screen gate.

## Reproduction

Use the [RFC 0097 enwik9 windows](2026-12-02-twd9-dictionary-amortization.md)
and each of the 18 [RFC 0054 Calgary files](2026-11-30-raster-column-scan.md).
Use the experimental sources and commands in
[RFC 0102](../../docs/rfcs/0102-predictive-bwt-runs.md).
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

- [Raw screening results](../../benchmarks/reports/raw/2026-12-02-predictive-bwt-runs-screen.tsv)
- [Calgary selections](../../benchmarks/reports/raw/2026-12-02-predictive-bwt-runs-calgary-selection.tsv)

To replay the prototype, apply the
[experimental patch](2026-12-02-predictive-bwt-runs.patch) with
`git apply --unidiff-zero` to the initial RFC 0101 implementation
at `e79b35a`. Use the RFC 0101 build and verification commands.
