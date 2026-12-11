# What a 24 KiB sample can tell us about the alphabet model

RFC 0136 freezes the file list and sample rule. The selector recovered 2,445 bytes on the collaboration graph relative to MSC1. On the SQLite database, MSC1 won the sample but ALC1 won the full file by 3,844 bytes. The selector missed the structured-panel gate. Fixed MSC1 achieved the per-file minimum on every Calgary and transfer file. Even a perfect selector between these two profiles would save zero additional bytes there. One full enwik9 file gives the same outcome.

| Panel | Fixed ALC1 bytes | Fixed MSC1 bytes | Selected bytes | Per-file minimum total | Search s | Selected encode s | Decode + compare s | Encode / decode MB/s | Peak encode / decode KiB |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Calgary | 821,702 | 818,190 | 818,190 | 818,190 | 0.460 | 1.758 | 1.771 | 1.85 / 1.84 | 15,932 / 15,924 |
| Structured | 2,092,557 | 2,098,451 | 2,096,006 | 2,092,162 | 0.239 | 6.881 | 6.437 | 1.78 / 1.91 | 56,420 / 57,824 |
| Five-file transfer | 649,014 | 645,341 | 645,341 | 645,341 | 0.248 | 1.199 | 1.078 | 11.17 / 12.42 | 61,356 / 62,232 |
| enwik9 | 184,331,563 | 183,584,938 | 183,584,938 | 183,584,938 | 0.107 | 317.926 | 242.476 | 3.15 / 4.12 | 711,980 / 692,928 |

Use the RFC 0135 build at 9499ea3. Run `python3 benchmarks/runners/alphabet_selection.py INPUT LIBSAIS MODEL` pinned to one logical CPU under a 1 GiB process address limit. Search time includes both sample encodes and temporary file I/O, excluding launch of this Python driver. Selected encode timings exclude search. For transfer, encode and decode each full input with both profiles and the RFC 0135 commands. Compare each restored file with its source. For the other panels, match each input SHA-256 to the earlier byte-verified complete streams. Check the selected file digest against the corresponding raw row. Each selected file is an existing single stream with its normal identifier.

These single-run screening timings use Linux 6.18.64, AMD EPYC 9V74, a two-CPU quota, 8 GiB cgroup memory, Python 3.12 and Rust 1.85.0. CPU times and artifact hashes for the new full runs are in the transfer rows. Throughput uses original decimal MB. Peak RSS refers to one process. Calgary here compares two profiles. The broader TAK portfolio still achieves 806,304 bytes. Beating PPMd on both corpora requires another 24,174 Calgary bytes and 4,756,182 enwik9 bytes.

[Sample decisions and verified artifact hashes](../../benchmarks/reports/raw/2026-12-11-bounded-alphabet-selection.tsv) · [Full transfer measurements](../../benchmarks/reports/raw/2026-12-11-alphabet-transfer.tsv) · [Earlier full measurements](2026-12-10-alphabet-timescale-streams.md)
