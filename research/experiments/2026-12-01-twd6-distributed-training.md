# Distribute the TWD6 training sample

[RFC 0088](../../docs/rfcs/0088-twd6-distributed-training.md) spreads
the fixed training block budget across the source. Both arms use
the same direct decoder and complete TWD6 accounting.

| Input | Prefix complete bytes | Distributed complete bytes | Savings |
|---|---:|---:|---:|
| enwik9-124999680-16MiB | 4,483,127 | 4,481,697 | 1,430 |
| enwik9-624951296-16MiB | 4,286,747 | 4,281,240 | 5,507 |
| Silesia Dickens | 2,676,587 | 2,676,431 | 156 |
| Silesia Samba | 4,386,814 | 4,352,638 | 34,176 |

Every decode restores exactly. The 0.079% pooled improvement
misses the 0.10% gate. Samba saves 0.779% under the same budget.
The full enwik9 reference is 230,058,862 bytes, 14,384,666
bytes above xz -9.

## Reproduction

Use 16 MiB windows at the specified byte offsets and unmodified
Silesia Dickens and Samba. Run the
[RFC 0087 pipeline](2026-12-01-twd6-adaptive-palette.md). Both
arms use `word_dictionary.py prepare --adaptive-palette`.
Add `--distributed-training` for the candidate. Measure
preparation, inner encode, assembly and direct decode with
comparison using `measure.py --cpu-time`. The trials are
single-run screens.

Source `7fc32a2` plus RFC 0088. Linux 6.18.57, Intel Xeon Platinum
8573C (x86-64), three visible logical CPUs, two-CPU quota,
10,207,480 KiB visible RAM, and an 8 GiB cgroup limit.
Rust 1.85.0, Python 3.12.14, one codec thread, pinned to CPU 1.

- [Raw trials](../../benchmarks/reports/raw/2026-12-01-twd6-distributed-training.tsv)
