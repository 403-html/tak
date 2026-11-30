# Batched TK32 stream checksum

[RFC 0060](../../docs/rfcs/0060-batched-stream-checksum.md) moves
stream checksum work from each byte append to each output flush
and uses a CRC-32 table. The checksum still covers the full
restored output in delivery order.

| Input and profile | Complete bytes | Control median s | Control MB/s | Control peak KiB | Candidate median s | Candidate MB/s | Candidate peak KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| reymont, 16 probes | 1,363,213 | 2.084 | 3.180 | 59,948 | 1.892 | 3.502 | 59,976 |
| reymont, 64 probes | 1,335,740 | 1.713 | 3.868 | 59,884 | 1.666 | 3.979 | 59,856 |
| enwik9 window, 16 probes | 2,376,688 | 2.640 | 3.178 | 50,268 | 2.714 | 3.091 | 50,284 |
| enwik9 window, 64 probes | 2,358,044 | 2.542 | 3.299 | 50,284 | 2.570 | 3.264 | 50,284 |

The sum of decode-and-compare medians drops 6.306% on held-out
reymont and rises 1.980% on enwik9. The 16-probe enwik9
stream slows by 2.826%. Both enwik9 gates fail. All 48
decodes restore exactly and the candidate encoders reproduce
the four frozen streams byte for byte. Reject the candidate.

## Reproduction

Start from `f4c4207`. In the streaming CRC implementation,
build one entry per unsigned byte by applying eight reflected
CRC-32 steps with polynomial `0xedb88320`. For each byte update
the state as `(crc >> 8) XOR table[(crc XOR byte) AND 255]`.
Retain initialization and final inversion. Remove the CRC
update from `StreamOutput::push` and apply the table update to
the entire buffer at the start of `StreamOutput::flush`.
Use the same update loop in the encoder checksum prepass.

Use the four frozen streams and streaming decode-and-compare
command from the [RFC 0057 experiment](2026-11-30-tk32-populated-group-mask.md).
Run one warm-up and five alternating paired measurements per
stream. Candidate first on repetitions 0, 2, and 4. Exclude
warm-ups from the medians and process peak RSS. All measurements
use Linux 6.18.57, Intel Xeon Platinum 8573C (x86-64), three
visible logical CPUs, two-CPU quota, 10,207,480 KiB visible
RAM, an 8 GiB cgroup limit, Rust 1.85.0, and one codec thread.

- [Raw paired decode trials](../../benchmarks/reports/raw/2026-11-30-batched-stream-checksum.tsv)
