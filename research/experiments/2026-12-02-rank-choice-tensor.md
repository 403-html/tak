# Tensor models for BWT rank choices and recurrent run lengths

Each experiment builds on the same TBR4 block transform. The reference
TBM9 already includes the RFC 0109 tensor for the first rank magnitude
bit. TCA1 uses the two candidate byte identities for the final rank bit.
TCT1 also predicts their relative preference from a learned rank-four
interaction. TCB2 counts every decoded symbol transition. TCF2
conditions its symbol scores on two fixed class partitions and the older
run byte. The class factors learn their frequencies online. This model
also has a classical class-based trigram interpretation.

TLA2 adds predictors for the first three length decisions, indexed by
the current byte, its remembered log length, the previous log length and
the preceding byte. TLT2 also learns rank-four interactions for those
decisions. Both use TCF2 for rank prediction. TLB0 disables all three
retained tensor components and keeps the additive and count predictors.
Every header identifies one fixed decoder. All adaptive state derives
from previously decoded symbols and resets per block.

## Reproduction and accounting

Use the [RFC 0101 build instructions](../../docs/rfcs/0101-adaptive-bwt-runs.md)
with base 81e721c and this change. Use GCC/G++ 14.2.0, Rust 1.85.0,
Python 3.12.14, Linux 6.18.57 and Intel Xeon Platinum 8573C.
Pin each process to one logical CPU. The cgroup allows two CPUs and
8 GiB. Several runs and local checks shared this allocation. Single-run
wall times are descriptive. Peak RSS is the largest process measurement.
Sizes count the complete artifact including headers. Decoder executable
size is outside the accounting for every method.

Use all 18 Calgary members independently and enwik9 slices of 16 MiB
at offsets 374931456 and 874971136. Use dickens, nci and mozilla for
the initial Silesia screen. Reserve x-ray and xml for checking transfer
outside the initial screen. These public files have prior project use.
Verify every restored file with cmp. For full enwik9 use the original
1,000,000,000 bytes as one input. Each command must use fresh output
paths. BYTES is the input size and PROFILE is the four-byte identifier.

```console
python3 benchmarks/runners/block_runs.py encode ./libsais.so ./block-run-model INPUT ARTIFACT PROFILE
python3 benchmarks/runners/block_runs.py decode ./libsais.so ./block-run-model ARTIFACT RESTORED BYTES
cmp INPUT RESTORED
```

Wrap encode and the combined decode-and-compare command separately with
measure.py --cpu-time. Use stat for physical sizes and sha256sum for
digests. Reuse RFC 0109 measurements for the matching TBM9 inputs.

## Complete artifact sizes

| Profile | Calgary | enwik9 windows | Three Silesia files | Two transfer files |
|---|---:|---:|---:|---:|
| TBM9 | 865,420 | 7,023,888 | 20,815,316 | 4,383,201 |
| TCA1 | 859,968 | 6,952,266 | 20,622,262 | 4,368,954 |
| TCT1 | 860,164 | 6,956,838 | 20,627,738 | — |
| TCB2 | 854,724 | 6,900,600 | 20,528,495 | 4,353,618 |
| TCF2 | 854,566 | 6,900,291 | 20,524,033 | 4,352,803 |
| TLA2 | 848,176 | 6,875,736 | 20,469,548 | 4,334,917 |
| TLT2 | 848,093 | 6,875,350 | 20,468,669 | 4,334,334 |
| TLB0 | 848,525 | 6,877,963 | 20,478,881 | 4,336,222 |

TCT1 lost to TCA1 on all three screen groups. TCF2 passed against TCB2, TCA1 and TBM9. TLT2 passed against TLA2 and TCF2. All transfer and development outputs passed exact byte comparison. The raw rows include individual timings, CPU seconds and peak memory for every method.

[Raw screen and transfer measurements](../../benchmarks/reports/raw/2026-12-02-rank-choice-tensor-screen.tsv)

## Full enwik9

| Profile | Bytes | Encode s | Encode MB/s | Encode peak KiB | Decode and compare s | Decode MB/s | Decode peak KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| TBM9 | 195,474,552 | 119.510 | 8.367 | 714,832 | 134.658 | 7.426 | 694,624 |
| TCB2 | 191,410,416 | 218.256 | 4.582 | 713,844 | 88.955 | 11.242 | 694,024 |
| TCF2 | 191,410,112 | 307.066 | 3.257 | 713,844 | 95.017 | 10.524 | 694,020 |
| TLA2 | 190,830,123 | 137.863 | 7.254 | 713,708 | 105.233 | 9.503 | 693,936 |
| TLT2 | 190,823,588 | 159.381 | 6.274 | 713,704 | 119.230 | 8.387 | 693,940 |
| TLB0 | 190,882,723 | 132.007 | 7.575 | 713,720 | 94.033 | 10.635 | 693,948 |

The full model saved 4,650,964 bytes against TBM9. The cumulative ablation attributed 59,135 bytes to enabling the three tensor components together. The final length interaction saved 6,535 bytes on its immediate control. Before adding the length models, the class factors saved 304 bytes. These ablations have different baselines and their savings need not add. Tuned xz was 8,611,948 bytes larger. The strict M3 target needs another 60,823,589 bytes of savings.

[Raw full-corpus measurements](../../benchmarks/reports/raw/2026-12-02-rank-choice-tensor-enwik9.tsv)

## Calgary selection

Take the smallest verified file among the previous selection and the six new retained profiles or controls. Prefer the previous selection on ties. The result totals 831,548 bytes, 13,072 below the previous record and 54,168 below single-threaded xz -9. Trying the six additional choices took 23.433 s of total encode wall time summed across candidates. Encoding just the winners took 6.406 s and decoding them took 4.983 s. Peak RSS was 126,328 KiB for encoding and 48,672 KiB for decoding. Previous RFC 0054 times exclude byte comparison.

[Per-file choices and costs](../../benchmarks/reports/raw/2026-12-02-rank-choice-tensor-selection.tsv)

## Repeated xml timings

Pair zero warmed up both profiles. Five subsequent pairs alternated order on one pinned CPU. Wall times include process startup.

| Profile | Bytes | Median encode s | Median decode and compare s | Maximum encode / decode KiB |
|---|---:|---:|---:|---:|
| TLB0 | 402,809 | 0.337 | 0.237 | 36,692 / 37,336 |
| TLT2 | 402,446 | 0.395 | 0.306 | 36,708 / 37,336 |

[Raw paired runs](../../benchmarks/reports/raw/2026-12-02-rank-choice-tensor-xml-repetitions.tsv)
