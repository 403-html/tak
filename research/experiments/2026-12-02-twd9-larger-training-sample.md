# Sample more input for the 64-bank dictionary

The candidate uses 64 MiB training. The control uses 16 MiB training.
The complete artifacts include their dictionaries and wrapper metadata.

| Input | Control bytes | Candidate bytes | Size difference | Candidate encode MB/s | Encode peak process KiB | Candidate decode and compare MB/s | Decode peak process KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| enwik9-124999680-64MiB | 16,400,882 | 16,375,541 | -25,341 | 0.489 | 192,272 | 1.799 | 85,264 |
| enwik9-624951296-64MiB | 15,820,026 | 15,786,847 | -33,179 | 0.622 | 193,704 | 1.893 | 86,596 |
| silesia-four | 8,769,045 | 8,772,758 | +3,713 | 0.313 | 188,272 | 1.905 | 79,244 |

The candidate changes pooled enwik9 size by -58,520
bytes (-0.182%). All streams restore
exactly. Keep the control at the screen gate.

## Reproduction

Use the [RFC 0096 pipeline](2026-12-01-twd9-dictionary-capacity.md).
Take 67,108,864 bytes at each recorded enwik9 offset in the
table and concatenate the Silesia Dickens, Reymont, Samba
and XML files for the transfer input. The raw rows identify
each exact input by digest. Use `--banks 64 --training-mib 64` for the candidate and the wide-chain TK32 encoder in both arms.

Source `65d9386` plus the applicable experimental encoder patch.
Use Linux 6.18.57, Intel Xeon Platinum 8573C, a two-CPU quota,
8 GiB cgroup memory, Rust 1.85.0 and Python 3.12.14. Run one
codec thread for each command. Pin candidate runs to CPU 1.
The tests overlap on separate cores. Treat timings as
descriptive single-run screens.

[Raw screening rows](../../benchmarks/reports/raw/2026-12-02-twd9-larger-training-sample-screen.tsv)

Apply the [experimental encoder patch](2026-12-02-twd9-larger-training-sample.patch)
with `git apply --unidiff-zero` to reproduce the larger training budget.
