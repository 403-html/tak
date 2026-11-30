# Compact exact-match table in TK32

[RFC 0073](../../docs/rfcs/0073-compact-exact-match-table.md)
reduces each match entry from 16 bytes on the benchmark
host to 8 bytes. The slot index and stored tag account for
all 64 product bits. Because multiplication by an odd
number is invertible modulo 2^64, a hit still identifies
the exact suffix. The occupancy bit distinguishes the empty
entry from an entry with a zero tag and zero continuation.

## Unpinned paired screen

| Input and probes | Complete bytes | Wall s, control / candidate | MB/s, control / candidate | CPU s, control / candidate | Peak KiB, control / candidate |
|---|---:|---:|---:|---:|---:|
| enwik9 window, 16 | 2,376,688 | 2.780 / 2.722 | 3.018 / 3.082 | 2.804 / 2.740 | 50,284 / 41,964 |
| enwik9 window, 64 | 2,358,044 | 2.664 / 3.153 | 3.148 / 2.660 | 2.697 / 3.148 | 50,284 / 41,964 |
| reymont, 16 | 1,363,213 | 1.811 / 1.804 | 3.659 / 3.674 | 1.818 / 1.802 | 59,868 / 51,692 |
| reymont, 64 | 1,335,740 | 1.819 / 1.665 | 3.643 / 3.980 | 1.814 / 1.671 | 60,012 / 51,812 |

Peak RSS fell by 7.98 to 8.13 MiB on the four streams.
The wide-chain enwik9 window took 18.353% more wall time
and 16.740% more CPU time. It exceeded the 2% cap. The other
three streams passed. All 48 decodes restored exactly and
candidate encodes reproduced all four physical streams.
Encoder throughput was not measured.

## Reproduction

Build the `tak-lz-stream` binary in release mode from
`c9560e8` and from the candidate in RFC 0073. The control
binary was built at `c3b68f3`, which has the same Rust
sources and Cargo inputs. Use the frozen TK32 files from
[RFC 0056](2026-11-30-tk32-search-profiles.md). The enwik9
input is 8 MiB starting at byte 124,999,680. The entire
reymont file is held out. The 16- and 64-probe streams use
`encode-variable-order-match-chain` and
`encode-variable-order-wide-chain`, respectively.

```console
cargo build --release -p tak-tensor --bin tak-lz-stream
benchmarks/runners/run-tk32-decode-pairs.sh CONTROL CANDIDATE INPUT ARTIFACT
```

For each stream, run one warm-up and five timed trials per
decoder. Alternate the order of the decoders. Report median
elapsed time, median summed user and system time, and the
highest measured process RSS. Exclude warm-ups from the
summary. Time streaming decode and byte comparison together.
Use the input length as the output limit. Encode each input
again with the candidate and compare the entire artifact.

The host used Linux 6.18.57, an Intel Xeon Platinum 8573C
(x86-64), three visible logical CPUs, a two-CPU quota,
10,207,480 KiB visible RAM, and an 8 GiB cgroup limit. The
build used Rust 1.85.0 and the runner used Python 3.12.14.
Each decode used one codec thread. The runner also records
CPU time spent in the comparison pipeline.

- [Raw paired trials](../../benchmarks/reports/raw/2026-11-30-tk32-compact-match-table-screen.tsv)

## Paired confirmation on one CPU

[RFC 0074](../../docs/rfcs/0074-pin-compact-match-table-confirmation.md)
uses the same binaries, inputs, and streams. Pin the entire
script and its children to logical CPU 0.

```console
taskset -c 0 benchmarks/runners/run-tk32-decode-pairs.sh CONTROL CANDIDATE INPUT ARTIFACT
```

| Input and probes | Complete bytes | Wall s, control / candidate | MB/s, control / candidate | CPU s, control / candidate | Peak KiB, control / candidate |
|---|---:|---:|---:|---:|---:|
| enwik9 window, 16 | 2,376,688 | 3.755 / 3.225 | 2.234 / 2.601 | 3.739 / 3.219 | 50,284 / 41,948 |
| enwik9 window, 64 | 2,358,044 | 3.426 / 3.217 | 2.448 / 2.608 | 3.414 / 3.205 | 50,284 / 42,092 |
| reymont, 16 | 1,363,213 | 2.243 / 2.143 | 2.954 / 3.093 | 2.236 / 2.135 | 60,012 / 51,756 |
| reymont, 64 | 1,335,740 | 2.093 / 2.022 | 3.166 / 3.278 | 2.087 / 2.012 | 60,012 / 51,820 |

Every stream meets the memory and timing thresholds.
Peak RSS falls by 8.00 to 8.14 MiB. Median wall time falls
by 3.424% to 14.107% and median CPU time by 3.592% to
13.902%. All 48 confirmation decodes and four candidate
re-encodes match exactly. Keep the results for each affinity
setting separate. The inconsistent wide-chain timings limit
the speed conclusion across settings.

The candidate rejects the wide-chain stream when it is
truncated to 8,192 bytes, when the output limit is one byte
below the declared length, and when bit 0 of the last byte
is flipped. The errors are invalid artifact, output limit,
and checksum mismatch, respectively.

- [Raw pinned trials](../../benchmarks/reports/raw/2026-11-30-tk32-compact-match-table-pinned.tsv)

## Full enwik9 verification

The input and 237,012,080-byte artifact match the RFC 0055
digests. This unpinned run restores and compares all
1,000,000,000 bytes with checksum validation and an output
limit of 1,000,000,000 bytes. It records 257.789 s elapsed
(3.879 MB/s), 257.632 s CPU time, and 105,832 KiB peak
process RSS. The full-file run is a single verification.
The repeated window screen measures comparative performance.

```console
python3 benchmarks/runners/measure.py --timing timing.tsv --stdout /dev/null --cpu-time \
  bash -o pipefail -c '"$1" decode-variable-order "$2" - --max-output 1000000000 | cmp -- "$3" -' \
  tak CANDIDATE enwik9.tk32 enwik9
```

Retain the compact layout for its memory saving and exact
restoration. The artifact is 21,337,884 bytes above xz -9
and 40,012,080 bytes above the 197 MB M2 ceiling.

- [Full frozen-stream result](../../benchmarks/reports/raw/2026-11-30-tk32-compact-match-table-enwik9.tsv)
