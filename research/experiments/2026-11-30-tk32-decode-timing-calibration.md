# Paired TK32 timing calibration

RFCs 0062–0064 use repeated paired timing. Re-run the same
protocol with identical RFC 0061 decoder binaries to measure
variation in the procedure. Use the frozen 8 MiB enwik9 window
at byte 124999680 and its complete 2,358,044-byte maximum
profile artifact.

| Arm | Median s | Median MB/s | Measured range s | Peak process KiB |
|---|---:|---:|---:|---:|
| Control | 3.173 | 2.644 | 2.895–3.229 | 50,220 |
| Candidate | 3.124 | 2.685 | 2.648–3.341 | 50,220 |

The two medians differ by 1.52% relative to the control.
All 12 runs restore exactly, including the two warm-ups.
The binaries have the same SHA-256 digest. The measured
difference quantifies timing variation for this calibration.

## Reproduction

Use a Rust 1.85.0 release build at `58cd21a` in both arms.
The output records each binary's digest and all paired runs.
See the [benchmark method](../../benchmarks/methodology/phase-1.md)
for the run order and timing scope.

```console
benchmarks/runners/run-tk32-decode-pairs.sh DECODER DECODER WINDOW ARTIFACT
```

Linux 6.18.57, Intel Xeon Platinum 8573C (x86-64), three
visible logical CPUs, two-CPU quota, 10,207,480 KiB visible
RAM, 8 GiB cgroup limit, Python 3.12.14, and one codec thread.

- [Raw calibration trials](../../benchmarks/reports/raw/2026-11-30-tk32-decode-timing-calibration.tsv)
