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

## Stage 2

Adding both literal-run parsers yields the following complete streams.
The final run reproduces all stage 1 sizes and digests. All 202 trials
restore byte for byte.

| Corpus and selection | Complete bytes | Search s | Search MB/s | Selected decode s | Decode MB/s | Peak encoder KiB | Peak selected decoder KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| Calgary RFC 0038 | 893,989 | 24.663 | 0.132 | 2.785 | 1.167 | 123,900 | 48,672 |
| Calgary stage 1 | 890,575 | 30.979 | 0.105 | 2.788 | 1.166 | 126,316 | 48,672 |
| Calgary stage 2 | 890,567 | 43.783 | 0.074 | 2.789 | 1.166 | 126,316 | 48,672 |
| Canterbury RFC 0038 | 584,448 | 14.674 | 0.157 | 1.801 | 1.276 | 167,508 | 69,152 |
| Canterbury stage 1 | 578,735 | 19.468 | 0.118 | 1.665 | 1.380 | 171,616 | 69,280 |
| Canterbury stage 2 | 559,926 | 28.867 | 0.080 | 1.557 | 1.475 | 171,616 | 38,540 |

Stage 2 saves eight further bytes on Calgary and 18,809 on Canterbury.
On Calgary, the literal-run approximation saves five bytes on obj1 and
the exact solver saves three on paper4. On Canterbury, the approximation
saves 18,806 bytes on kennedy.xls and the exact solver saves three on
xargs.1. The extra searches trade encode time for a gain concentrated
on one file. Peak RSS stays below 1 GiB across all runs.

The total Calgary saving is 3,422 bytes (0.383%) and the total
Canterbury saving is 24,522 bytes (4.196%). The Calgary gap to xz -9
falls from 8,129 to 4,707 bytes.

## enwik9 sample screen

| Encoder at width zero | Complete sample bytes |
|---|---:|
| RFC 0034 | 1,008,806 |
| RFC 0046 | 997,063 |
| RFC 0042 | 1,009,477 |
| RFC 0049 | 1,008,919 |

All 16 sample artifacts restore exactly. The four input hashes and
control artifact hashes match RFC 0038. The RFC 0046 chain saves
11,743 bytes (1.164%) across the four windows. The screen chooses
one profile for full-file validation. The sample result does not
measure the complete enwik9 file.

## Full enwik9 result

| Profile | Complete bytes | Encode s | Decode and compare s | Encode MB/s | Decode and compare MB/s | Peak encoder KiB | Peak decoder and compare KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| RFC 0034 recorded control | 243,396,020 | 1,315.451 | 413.071 | 0.760 | 2.421 | 256,844 | 113,952 |
| RFC 0050 sample-selected RFC 0046 | 240,235,687 | 1,269.997 | 338.269 | 0.787 | 2.956 | 261,816 | 113,864 |

The chain saves 3,160,333 bytes (1.298%) against the recorded control.
The measured gap is 24,561,491 bytes to xz -9, 4,906,748 to
Zstandard -19, and 43,235,687 to the nominal 197 MB M2 ceiling.
Every input byte matched in a streaming comparison. The two
profiles used separate single-run screens. Workspace checks
overlapped the start of this encode, so these times do not
establish comparative throughput.

[Recorded RFC 0034 control](2026-11-25-tk32-literal-repricing.md)

## Reproduction

```console
cargo build --release -p tak-tensor --bin tak-lz-stream
python3 benchmarks/runners/tk32_selection.py target/release/tak-lz-stream DATASET
```

Add `--literal-runs` for stage 2. For the enwik9 screen, add both
`--literal-runs` and `--identity-only` and pass the four RFC 0038
windows as the dataset. To reproduce a selected artifact, use the
`encoder` and `width` columns as the `--encoder` option and the
positional parameter in `byte_shuffle.py encode`.

Use independent files. Exclude Canterbury ptt5 after confirming it
duplicates Calgary pic. The runner records all wrapper bytes,
artifact and input digests, wall time, and peak RSS. It restores
each trial and compares it with the original.

Source is `56518dd` plus RFC 0050. Linux 6.18.57, Intel Xeon Platinum
8573C, x86-64, three visible logical CPUs, 10,207,480 KiB visible RAM,
and an 8 GiB cgroup limit. Rust 1.85.0 release build and Python 3.12.14.
Each codec invocation uses one thread.

- [Stage 1 Calgary](../../benchmarks/reports/raw/2026-11-29-tk32-chain-selection-calgary.tsv)
- [Stage 1 Canterbury](../../benchmarks/reports/raw/2026-11-29-tk32-chain-selection-canterbury.tsv)
- [Stage 2 Calgary](../../benchmarks/reports/raw/2026-11-29-tk32-cumulative-selection-calgary.tsv)
- [Stage 2 Canterbury](../../benchmarks/reports/raw/2026-11-29-tk32-cumulative-selection-canterbury.tsv)
- [enwik9 sample trials](../../benchmarks/reports/raw/2026-11-29-tk32-cumulative-selection-enwik9-samples.tsv)

- [Full enwik9 trial](../../benchmarks/reports/raw/2026-11-29-tk32-cumulative-selection-enwik9.tsv)

Run the selected full-file encode directly:

```console
target/release/tak-lz-stream encode-variable-order-match-chain enwik9 enwik9.tk32
bash -o pipefail -c 'target/release/tak-lz-stream decode-variable-order enwik9.tk32 - --max-output 1000000000 | cmp enwik9 -'
```

Measure both commands with `benchmarks/runners/measure.py`.
