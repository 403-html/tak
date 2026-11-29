# Cumulative TK32 encoder selection

## Stage 1

RFC 0050 reruns every fixed RFC 0038 width and then measures the
RFC 0046 parser on the ordinary and selected transforms. Every
RFC 0038 artifact reproduces its archived size and SHA-256.
All 142 streams restore byte for byte.

| Corpus and selection | Complete bytes | Search s | Search MB/s | Selected decode s | Decode MB/s | Peak encoder KiB | Peak selected decoder KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| Calgary RFC 0038 | 893,989 | 23.735 | 0.137 | 2.695 | 1.207 | 123,832 | 48,544 |
| Calgary stage 1 | 890,575 | 29.761 | 0.109 | 2.733 | 1.190 | 126,336 | 48,548 |
| Canterbury RFC 0038 | 584,448 | 13.758 | 0.167 | 1.586 | 1.449 | 167,504 | 69,284 |
| Canterbury stage 1 | 578,735 | 18.635 | 0.123 | 1.782 | 1.289 | 171,748 | 69,280 |

Calgary saves 3,414 bytes (0.382%), including 20 more bytes on
the shuffled geo stream. Canterbury saves 5,713 bytes (0.978%),
including 4,727 on the shuffled kennedy.xls stream. The measured
Calgary gap to xz -9 is now 4,715 bytes for this screen. The
retained enwik9 gap is 27,721,824 bytes to xz -9 and 46,396,020
bytes to 197 MB.

The search time sums all trial encodes, including process startup
and file I/O. It excludes trial decoding and driver overhead.
Decode time sums the winning trials only. Peak memory is the
maximum per-process measurement across those same operations.
These are single-run screening data.

## Reproduction

```console
cargo build --release -p tak-tensor --bin tak-lz-stream
python3 benchmarks/runners/tk32_selection.py target/release/tak-lz-stream DATASET
```

Use independent files. Exclude Canterbury ptt5 after confirming it
duplicates Calgary pic. The runner records all wrapper bytes,
artifact and input digests, wall time, and peak RSS. It restores
each trial and compares it with the original.

Source is `56518dd` plus stage 1. Linux 6.18.57, Intel Xeon Platinum
8573C, x86-64, three visible logical CPUs, 10,207,480 KiB visible RAM,
and an 8 GiB cgroup limit. Rust 1.85.0 release build and Python 3.12.14.
Each codec invocation uses one thread.

- [Stage 1 Calgary](../../benchmarks/reports/raw/2026-11-29-tk32-chain-selection-calgary.tsv)
- [Stage 1 Canterbury](../../benchmarks/reports/raw/2026-11-29-tk32-chain-selection-canterbury.tsv)
