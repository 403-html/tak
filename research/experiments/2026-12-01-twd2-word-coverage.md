# Rank TWD2 dictionary words by block coverage

[RFC 0081](../../docs/rfcs/0081-twd2-word-coverage.md) changes
only the encoder's dictionary score. Both arms emit TWD2.

| Input | Occurrence count bytes | Block coverage bytes | Coverage minus count |
|---|---:|---:|---:|
| enwik9-124999680 | 2,312,623 | 2,328,154 | +15,531 |
| enwik9-624951296 | 2,167,750 | 2,177,973 | +10,223 |
| Silesia dickens | 2,720,777 | 2,756,668 | +35,891 |
| Silesia reymont | 1,335,918 | 1,335,280 | −638 |

All eight artifacts restore exactly. Coverage adds 0.575%
on the pooled enwik9 windows. Its reymont artifact is 460
bytes smaller than the previously selected plain stream.
The enwik9 gate fails. The occurrence-count control on both
held-out files reproduces RFC 0079. The full enwik9 reference
is 232,193,874 bytes, 16,519,678 bytes above xz -9.

## Reproduction

Use the two 8 MiB enwik9 windows and the unchanged Silesia
files from RFCs 0078 and 0079. Use the same commands as
[RFC 0079](2026-11-30-tk32-word-dictionary.md), with the
RFC 0080 direct decoder. Add `--block-coverage` to
`word_dictionary.py prepare` for the candidate. Charge the
physical wrapper, including every dictionary byte. Use
`measure.py --cpu-time` to time preparation, inner encoding,
assembly, and decode with comparison. The raw rows report each
stage's wall time, process CPU time, and peak RSS. The trials
are single-run screens.

Source `01230a1` plus RFC 0081. Linux 6.18.57, Intel Xeon
Platinum 8573C (x86-64), three visible logical CPUs, two-CPU
quota, 10,207,480 KiB visible RAM, and an 8 GiB cgroup limit.
Rust 1.85.0, Python 3.12.14, one codec thread, pinned to CPU 1.

- [Raw trials](../../benchmarks/reports/raw/2026-12-01-twd2-word-coverage.tsv)
