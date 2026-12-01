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

## Full enwik9 verification

| Candidate | Complete bytes | Encode s | Encode MB/s | Encode peak process KiB | Decode and compare s | Decode and compare MB/s | Decode peak process KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| Adaptive TWD6 | 230,058,862 | 1230.642 | 0.813 | 278,200 | 293.656 | 3.405 | 107,812 |

The candidate saves 981,749 complete bytes (0.425%) versus the verified 231,040,611-byte
TWD3 wrapper. The complete header uses 1,994
bytes and the transformed input uses 870,343,848 bytes.
The decoder restores and compares all 1,000,000,000 bytes exactly.

The retained artifact is 14,384,666 bytes above xz -9,
5,270,077 bytes below Zstandard -19, and
33,058,862 bytes above the nominal M2 ceiling.

The encode total adds preparation (79.028 s),
inner encoding (1150.669 s) and wrapper assembly
(0.946 s). Reusing the verified TWD3 reference
lets this trial measure a single candidate. A search from scratch
also pays for any other candidates. The candidate uses RAM-backed
scratch for encoding and direct decoding of the physical wrapper.
Scratch capacity and peak process RSS are separate measurements.
Both directions use a single full run. The TWD3 reference
was measured separately.

- [Raw full enwik9 result](../../benchmarks/reports/raw/2026-12-01-twd6-adaptive-palette-enwik9.tsv)
