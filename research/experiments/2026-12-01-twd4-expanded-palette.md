# Expanded one-byte dictionary palette

[RFC 0084](../../docs/rfcs/0084-twd4-expanded-palette.md) expands
the palette from 12 to 32 slots under the same token-cost scoring.

| Input | Prior selected or control bytes | TWD4 complete bytes |
|---|---:|---:|
| enwik9-124999680 | 2,298,772 | 2,295,562 |
| enwik9-624951296 | 2,155,703 | 2,150,821 |
| Silesia dickens | 2,692,506 | 2,683,243 |
| Silesia reymont | 1,335,740 | 1,338,911 |

All four decodes pass exact comparison. TWD4 saves 8,092
bytes (0.182%) on pooled enwik9 windows and 9,263 bytes on
held-out Dickens. The pooled result misses the full-file gate.
The best verified enwik9 stream is 231,040,611 bytes, 15,366,415
above xz -9.

## Reproduction

Use the [RFC 0083 inputs and pipeline](2026-12-01-twd3-short-word-selection.md).
Use `word_dictionary.py prepare --expanded-palette` for the
candidate and retain every header byte. Time preparation, inner
encoding, assembly, and direct decode with comparison using
`measure.py --cpu-time`. The control data are frozen RFC 0083 rows
and the selected plain reymont size from RFC 0079.

Source `db73ae3` plus RFC 0084. Linux 6.18.57, Intel Xeon Platinum
8573C (x86-64), three visible logical CPUs, two-CPU quota,
10,207,480 KiB visible RAM, and an 8 GiB cgroup limit.
Rust 1.85.0, Python 3.12.14, one codec thread, pinned to CPU 1.
The raw timings are one-run screens.

- [Raw trials](../../benchmarks/reports/raw/2026-12-01-twd4-expanded-palette.tsv)
