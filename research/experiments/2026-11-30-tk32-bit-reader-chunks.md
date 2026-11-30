# Chunked bit reads across the TK32 reservoir

[RFC 0065](../../docs/rfcs/0065-tk32-bit-reader-chunks.md) tests
refilling the bit reservoir in chunks during a read that
crosses its boundary.

| Input and profile | Complete bytes | Control median s | Control MB/s | Control peak KiB | Candidate median s | Candidate MB/s | Candidate peak KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| reymont, 16 probes | 1,363,213 | 2.071 | 3.200 | 59,884 | 1.680 | 3.944 | 60,012 |
| reymont, 64 probes | 1,335,740 | 1.633 | 4.057 | 60,012 | 1.680 | 3.945 | 60,012 |
| enwik9 window, 16 probes | 2,376,688 | 2.711 | 3.094 | 50,284 | 2.795 | 3.002 | 50,156 |
| enwik9 window, 64 probes | 2,358,044 | 2.460 | 3.410 | 50,292 | 2.436 | 3.444 | 50,148 |

The sum of decode-and-compare medians drops 9.286% on
reymont and rises 1.153% on enwik9. The 64-probe reymont
and 16-probe enwik9 streams exceed the 2% slowdown cap.
All 48 decodes restore exactly. Candidate encoders
reproduce all four frozen artifacts byte for byte.

## Reproduction

Use `dd2acc1` as control. In the slow path of
`StreamBitReader::bits`, accumulate each available high-bit
chunk from `current` in a single shift and OR. Refill until
the remaining request fits in the current reservoir. Consume
that final chunk with the original shifts and counter update.
Leave the existing fast path and refill procedure intact.

Use the four frozen [RFC 0061 streams](2026-11-30-direct-binary-range-split.md).
Run one warm-up and five paired timed decode-and-compare
repetitions per stream. Candidate first on repetitions 0,
2, and 4. Exclude warm-ups from medians and peak memory.
Linux 6.18.57, Intel Xeon Platinum 8573C (x86-64), three
visible logical CPUs, two-CPU quota, 10,207,480 KiB visible
RAM, 8 GiB cgroup limit, Rust 1.85.0, Python 3.12.14,
and one codec thread.

- [Raw paired trials](../../benchmarks/reports/raw/2026-11-30-tk32-bit-reader-chunks.tsv)
