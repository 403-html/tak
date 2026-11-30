# Packed raster column scan

[RFC 0054](../../docs/rfcs/0054-raster-column-scan.md) tests a fixed
216-byte raster stride, two tile heights, and an optional row predictor.
Calgary pic is the development input. The libtiff rasters from RFC
0039 are independent held-out inputs. The 32-row scan wins on all three.

| Input | Retained TAK bytes | Column scan bytes | Bytes saved | Column scan encode s | Encode peak KiB | Decode s | Decode peak KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| Calgary pic | 50,367 | 34,966 | 15,401 | 1.134 | 103,540 | 0.151 | 38,048 |
| fax2d.bin | 32,039 | 28,641 | 3,398 | 0.384 | 105,040 | 0.116 | 38,564 |
| g3test.bin | 43,963 | 43,643 | 320 | 0.482 | 109,492 | 0.184 | 39,456 |

Pic saves 30.6%. The two held-out rasters save 3,718 bytes (4.89%)
together. The held-out aggregate is still 5,184 bytes above their
67,100-byte xz -9 total measured in RFC 0053. Both transfer gates
pass and all 66 trials restore byte for byte. Every RFC 0053
control reproduces its input and artifact digests.

The timings in the table cover the winning encode and inverse
decode, including file I/O and wrapper operations. The full
pic search takes 18.211 s versus 7.002 s for the control.
The held-out raster search takes 22.607 s versus 10.215 s.
All measurements use one run per trial.

## Reproduction

```console
cargo build --release -p tak-tensor --bin tak-lz-stream
LC_ALL=C python3 benchmarks/runners/tk32_selection.py target/release/tak-lz-stream DATASET --raster-only
LC_ALL=C python3 benchmarks/runners/tk32_selection.py target/release/tak-lz-stream DATASET --literal-runs --row-prediction --deep-chain
```

The targeted screen uses a directory containing only Calgary pic
and the two packed raster exports from the [RFC 0039 experiment](2026-11-25-row-xor.md)
in a separate directory. Use the raw TSV digests to verify the inputs.
Select the smallest complete stream per file across both runs.
The reported sizes include the 10-byte TRC1 header, including mode
and checksum. No external model or decoder executable is charged
in either method.

Codec source is `92390553eb609d57f95622ccf2536ac0a9f9f6a9`.
Linux 6.18.57, Intel Xeon Platinum 8573C, x86-64, three visible
logical CPUs, 10,207,480 KiB visible RAM, an 8 GiB cgroup limit,
and a two-CPU quota. Rust 1.85.0 and Python 3.12.14. One codec
thread. Process peak RSS is the maximum RSS of a measured process,
including child codec processes. It excludes the separate reference
comparison after decode.

- [Pic control](../../benchmarks/reports/raw/2026-11-30-raster-column-scan-pic-control.tsv)
- [Pic column scan trials](../../benchmarks/reports/raw/2026-11-30-raster-column-scan-pic-raster.tsv)
- [Held-out raster controls](../../benchmarks/reports/raw/2026-11-30-raster-column-scan-fax-control.tsv)
- [Held-out raster column scan trials](../../benchmarks/reports/raw/2026-11-30-raster-column-scan-fax-raster.tsv)
