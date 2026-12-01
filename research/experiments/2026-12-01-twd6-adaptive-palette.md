# Adaptive one-byte dictionary palette

[RFC 0087](../../docs/rfcs/0087-twd6-adaptive-palette.md) adds
32 low-frequency byte values to TWD4's 32 fixed one-byte slots.
The complete header includes every additional palette byte.

| Input | Prior TWD3 or selected bytes | TWD4 bytes | TWD6 bytes |
|---|---:|---:|---:|
| enwik9-124999680 | 2,298,772 | 2,295,562 | 2,292,245 |
| enwik9-624951296 | 2,155,703 | 2,150,821 | 2,147,969 |
| Silesia dickens | 2,692,506 | 2,683,243 | 2,676,587 |
| Silesia reymont | 1,335,740 | 1,338,911 | 1,343,065 |

All four streams restore exactly and meet the peak process
RSS limit. The pooled enwik9 windows save 14,261 bytes
(0.320%) against the retained TWD3 profile. Dickens saves
15,919 bytes. Reymont uses the previous plain selection.

## Reproduction

Use the [RFC 0084 inputs and pipeline](2026-12-01-twd4-expanded-palette.md).
Run `word_dictionary.py prepare --adaptive-palette` for the
candidate. The default total entry budget is 255. Include all
dictionary and palette bytes. Use `measure.py --cpu-time` to
time preparation, inner encoding, assembly and direct decode
with exact comparison. Report the full time for a selected encode
separately from any search that also creates other artifacts.

Source `b700df3` plus RFC 0087. Linux 6.18.57, Intel Xeon Platinum
8573C (x86-64), three visible logical CPUs, two-CPU quota,
10,207,480 KiB visible RAM, and an 8 GiB cgroup limit.
Rust 1.85.0, Python 3.12.14, one codec thread, pinned to CPU 1.
The raw timings are single-run measurements.

- [Raw window and transfer trials](../../benchmarks/reports/raw/2026-12-01-twd6-adaptive-palette-screen.tsv)
