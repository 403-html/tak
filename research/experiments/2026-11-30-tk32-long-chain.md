# Longer match chains in TK32

[RFC 0077](../../docs/rfcs/0077-tk32-long-chain.md)
tests a 128-probe chain up to the existing 64 MiB
distance limit against the 64-probe, 8 MiB profile.

| Input | Arm | Complete bytes | Encode s | Encode MB/s | Encode peak KiB | Decode + compare s | Decode + compare MB/s | Decode peak KiB |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| calgary | control | 243,886 | 1.413 | 0.544 | 121,548 | 0.405 | 1.898 | 29,524 |
| calgary | candidate | 243,870 | 0.935 | 0.822 | 92,988 | 0.368 | 2.089 | 29,528 |
| window-a | control | 13,643,664 | 70.370 | 0.715 | 184,980 | 13.671 | 3.682 | 85,836 |
| window-a | candidate | 13,614,251 | 81.486 | 0.618 | 414,492 | 19.805 | 2.541 | 85,844 |
| window-b | control | 13,013,231 | 86.826 | 0.580 | 183,728 | 16.589 | 3.034 | 85,348 |
| window-b | candidate | 12,984,062 | 121.875 | 0.413 | 413,176 | 19.158 | 2.627 | 85,348 |
| silesia | control | 18,630,914 | 86.189 | 0.594 | 241,956 | 20.063 | 2.553 | 114,156 |
| silesia | candidate | 18,622,190 | 93.479 | 0.548 | 471,308 | 18.478 | 2.772 | 113,984 |

The two enwik9 windows save 58,582 complete bytes, about
0.220% of the control. The first window misses the 0.5%
gate. The independent Calgary book1 and Silesia mozilla
streams also save bytes. All eight decodes restore exactly.
Reject the wider search at the screen and retain RFC 0055.

## Reproduction

Use the release `tak-lz-stream` encoder and decoder at
`f06c3f8` for control. For the candidate, replace the
wide-chain profile's chain construction with a probe count
of 128 and a power-of-two window that covers the input
length from one byte up to the 64 MiB distance limit.
Use the same model, match selection, and stream syntax.
Measure one run per arm and file. The stored candidate
binary exposed this profile as `long-chain`.

```console
dd if=enwik9 of=window-a bs=1M iflag=skip_bytes skip=124999680 count=48
dd if=enwik9 of=window-b bs=1M iflag=skip_bytes skip=624951296 count=48
python3 benchmarks/runners/measure.py --timing encode.tsv --stdout /dev/null --cpu-time ENCODER encode-variable-order-wide-chain INPUT ARTIFACT
python3 benchmarks/runners/measure.py --timing decode.tsv --stdout /dev/null --cpu-time bash -o pipefail -c '"$1" decode-variable-order "$2" - --max-output "$3" | cmp -- "$4" -' tak CONTROL ARTIFACT INPUT_BYTES INPUT
```

The controls run first. The first enwik9 comparison uses
logical CPU 1. The remaining comparisons use CPU 0, with
some overlap. The mozilla candidate also overlaps word
substitution screening and preparation of the full TWD2
trial. Treat the single-run timings as screening data.

The host used Linux 6.18.57, an Intel Xeon Platinum 8573C
(x86-64), three visible logical CPUs, a two-CPU quota,
10,207,480 KiB visible RAM, and an 8 GiB cgroup limit.
The build used Rust 1.85.0 and timing used Python 3.12.14.
Each codec used one thread.

- [Raw screening results](../../benchmarks/reports/raw/2026-11-30-tk32-long-chain.tsv)
