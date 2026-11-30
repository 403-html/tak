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

## Full-corpus automatic selection

| Corpus and profile | Complete bytes | Encode search s | Search MB/s | Encode peak KiB | Selected decode s | Decode MB/s | Decode peak KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| Calgary RFC 0053 | 888,446 | 95.938 | 0.034 | 156,416 | 2.990 | 1.088 | 48,672 |
| Calgary RFC 0054 | 873,045 | 163.508 | 0.020 | 160,704 | 2.964 | 1.097 | 48,672 |
| Calgary xz -9, one thread | 885,716 | 1.771 | 1.836 | 61,056 | 0.081 | 40.260 | 9,088 |
| Canterbury RFC 0053 | 559,757 | 64.778 | 0.035 | 171,740 | 1.711 | 1.343 | 38,560 |
| Canterbury RFC 0054 | 559,757 | 101.397 | 0.023 | 171,740 | 1.711 | 1.343 | 38,560 |

The selector picks TRC1 for pic and retains the previous choice
on every other corpus file. It saves 15,401 bytes on Calgary and
ties the independent Canterbury control. The 18 selected Calgary
streams total 873,045 bytes, **12,671 bytes (1.431%) below xz -9
with one thread**. All 624 TAK trials and all 18 xz streams
restore exactly. Every RFC 0053 control reproduces both hashes.
The independent-file accounting excludes container overhead for
both methods. It charges every stream, including its wrapper.

The earlier 885,860-byte xz reference is eight bytes larger per file.
On pic, XZ Utils 5.8.1 writes a 20-byte block header with
`--threads=0` and a 12-byte header with `--threads=1`. The
LZMA2 payload has the same byte length in both. The comparison
above uses the smaller, freshly verified one-thread reference.
Against the older total, TAK is 12,815 bytes smaller.

Encode search time sums all trial encodes. Decode time sums the
selected streams. Both exclude the comparisons after decode.
The Calgary search takes 1.70 times the previous search time in
this screen.

## Selected-stream encode cost

| Corpus and profile | All trial encodes s | Selected encodes s | Other trial encodes s | Selected encode MB/s | Selected encode peak KiB |
|---|---:|---:|---:|---:|---:|
| Calgary RFC 0053 | 95.938 | 6.597 | 89.341 | 0.493 | 126,328 |
| Calgary RFC 0054 | 163.508 | 7.174 | 156.334 | 0.453 | 126,328 |
| Calgary xz -9, one thread | 1.771 | 1.771 | 0 | 1.836 | 61,056 |
| Canterbury RFC 0053 | 64.778 | 3.741 | 61.037 | 0.614 | 108,932 |
| Canterbury RFC 0054 | 101.397 | 3.741 | 97.657 | 0.614 | 108,932 |

Selected encode time sums the measured encodes of the winners,
using one encode per input. It includes wrapper work and file I/O.
For RFC 0054 use the rows with `selected=true`. For RFC 0053 filter
out modes 400 through 403 before choosing the first smallest
artifact per file. The other trial encodes account for 95.6%
of Calgary's RFC 0054 encode search time. A selector would have to
preserve the winning choices to recover this time at the same
compressed size. The selected totals are sums from one screening run.

The raster mode was selected only for packed raster inputs in
this experiment. The enwik9 comparison uses the verified RFC 0053
stream of 239,462,967 bytes. Its gap is 23,788,771 bytes to xz -9
and 42,462,967 bytes to the nominal 197 MB M2 ceiling. RFC 0054
has no enwik9 measurement.

## Selection and resource accounting

The selector evaluates the same list of encoders on each input.
It has no file-type test. It keeps the first smallest artifact by
complete byte count. This is an exhaustive research search. A
production classifier that skips unlikely trials remains unmeasured.

A TRC1 stream carries its mode and original checksum in the
10-byte header. RAM for the transform itself is bounded by one
64 KiB block and temporary scan buffers. The current Python wrapper
spools intermediate files to disk. For original extent N and inner
stream size S, it uses up to N + S temporary bytes for encode and
2N + S for decode, excluding the input and final output. The latter
allows original CRC verification before exposing any restored output.
For the selected pic artifact, this bounds temporary space to
548,172 bytes on encode and 1,061,388 bytes on decode.
These are bounds from the implementation. The timings include the
temporary file I/O and inverse transform.

A separate decoder check reproduced the winning pic SHA-256 and
rejected a truncated wrapper, an unsupported mode, an invalid
original checksum, and an output limit one byte below the input.
Rejection left the destination absent in all four cases.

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

Run the combined list on the 18 independent Calgary files and the
10 independent Canterbury files used for RFC 0053. Exclude the
byte-identical Canterbury ptt5 duplicate. For xz, use XZ Utils
5.8.1 and run the commands below on each Calgary file. Time
both commands with `benchmarks/runners/measure.py`. Write each
output to disk, then compare the decoded file byte for byte.

```console
LC_ALL=C python3 benchmarks/runners/tk32_selection.py target/release/tak-lz-stream DATASET --literal-runs --row-prediction --deep-chain --raster-columns
xz -9 --threads=1 --stdout -- INPUT > ARTIFACT
xz --decompress --stdout -- ARTIFACT > RESTORED
cmp INPUT RESTORED
```

To produce an artifact for each selected row, pass its `width`
as the positional transform parameter and its `encoder` as
`--encoder` to `byte_shuffle.py encode`. Decode with the input
size as the output limit. The Calgary winners were recreated as
18 separate physical files. All selected sizes and SHA-256 digests
matched and each regenerated output passed `cmp`.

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
- [Calgary automatic selection](../../benchmarks/reports/raw/2026-11-30-raster-column-scan-calgary-combined.tsv)
- [Matched Calgary xz reference](../../benchmarks/reports/raw/2026-11-30-raster-column-scan-calgary-xz.tsv)
- [Independent Canterbury automatic selection](../../benchmarks/reports/raw/2026-11-30-raster-column-scan-canterbury-combined.tsv)
