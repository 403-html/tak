# Contiguous parser keys in TK32

[RFC 0076](../../docs/rfcs/0076-tk32-contiguous-parser-key.md)
reads the full eight-byte key from the streaming input ring
when the bytes are resident and contiguous. It uses the
existing byte lookups across wrap and for evicted bytes.
The same big-endian key reaches the same match table and
parser. The decoder uses the existing TK32 format.

## Two-pair screen

Treat these timings as preliminary screening data.

| Input | Complete bytes | Encode s, control / candidate | Encode MB/s, control / candidate | Encode peak KiB, control / candidate | Decode + compare s, control / candidate | Decode peak KiB, control / candidate |
|---|---:|---:|---:|---:|---:|---:|
| book1 | 243,886 | 1.258 / 1.068 | 0.611 / 0.720 | 121,700 / 121,568 | 0.406 / 0.453 | 29,548 / 29,676 |
| enwik9-124999680 | 2,358,044 | 14.871 / 14.285 | 0.564 / 0.587 | 138,164 / 138,168 | 3.134 / 3.240 | 41,964 / 41,952 |
| reymont | 1,335,740 | 18.921 / 17.290 | 0.350 / 0.383 | 158,088 / 158,148 | 2.010 / 1.930 | 51,756 / 51,756 |

The sum of median encode times falls by 6.866%. All three
inputs improve. All 18 decodes restore exactly and all nine
pairs of complete artifacts match. The screen meets the
gate and advances to the five-pair confirmation.

## Reproduction

Build `tak-lz-stream` in release mode at `8df559e` and
with RFC 0076. The frozen control binary was built
before PR 56 merged, from the same Rust sources and Cargo
inputs as `8df559e`. Use independent Calgary book1, the
8 MiB enwik9 window at byte 124,999,680, and held-out
Silesia reymont. No transform or profile search runs.

Pin the encoder and verification pipeline to logical CPU
0. Start with the candidate on even repetition numbers
and the control on odd ones. The screen uses one warm-up
and two measured pairs. Exclude the warm-up from the
medians and peak memory. Use separate empty output paths
for the two artifacts. Measure their physical sizes and
compare the complete pair after each trial. Record input,
artifact, and executable digests.

```console
taskset -c 0 python3 benchmarks/runners/measure.py --timing encode.tsv --stdout /dev/null --cpu-time ENCODER encode-variable-order-wide-chain INPUT ARTIFACT
taskset -c 0 python3 benchmarks/runners/measure.py --timing decode.tsv --stdout /dev/null bash -o pipefail -c \
  '"$1" decode-variable-order "$2" - --max-output "$3" | cmp -- "$4" -' \
  tak CONTROL ARTIFACT INPUT_BYTES INPUT
```

The host used Linux 6.18.57, an Intel Xeon Platinum 8573C
(x86-64), three visible logical CPUs, a two-CPU quota,
10,207,480 KiB visible RAM, and an 8 GiB cgroup limit.
The build used Rust 1.85.0 and the runner used Python
3.12.14. Each codec used one thread.

- [Raw screening trials](../../benchmarks/reports/raw/2026-11-30-tk32-contiguous-parser-key-screen.tsv)

## Five-pair confirmation

Continue the same paired procedure with repetitions 3
through 7 and the frozen binaries. The table summarizes
these five measured pairs per input. The screen timings
remain available separately.

| Input | Complete bytes | Encode s, control / candidate | Encode MB/s, control / candidate | Encode peak KiB, control / candidate | Decode + compare s, control / candidate | Decode peak KiB, control / candidate |
|---|---:|---:|---:|---:|---:|---:|
| book1 | 243,886 | 1.122 / 1.074 | 0.685 / 0.716 | 121,700 / 121,704 | 0.443 / 0.434 | 29,676 / 29,548 |
| enwik9-124999680 | 2,358,044 | 14.224 / 13.319 | 0.590 / 0.630 | 138,292 / 138,168 | 3.000 / 2.965 | 42,092 / 42,028 |
| reymont | 1,335,740 | 17.843 / 16.819 | 0.371 / 0.394 | 158,252 / 158,252 | 1.933 / 1.876 | 51,820 / 51,692 |

The sum of median encode times falls 5.956%. Median CPU
time falls 4.490% on book1, 6.429% on the enwik9 window,
and 5.818% on reymont. Every decode restores exactly and
all 15 pairs of complete streams match. The candidate
keeps the same search budget. Peak process RSS is at
most 158,252 KiB during encoding and 51,692 KiB when
decoding and comparing candidate output in confirmation.

Retain the key read. The whole enwik9 file was outside
this encoder timing run. Its best verified TAK artifact
is 237,012,080 bytes, 21,337,884 bytes above xz -9 and
40,012,080 bytes above the 197 MB M2 ceiling.

- [Raw confirmation trials](../../benchmarks/reports/raw/2026-11-30-tk32-contiguous-parser-key-confirmation.tsv)
