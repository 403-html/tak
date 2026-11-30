# Delayed markup state and rank-two factorization

[RFC 0058](../../docs/rfcs/0058-delayed-markup-tensor.md) compares
classical counts with a rank-two nonnegative factorization of
ordered local byte classes, delayed markup state, and outcome
class. One model fits the first 1 MiB of enwik9. Every test uses
that same fit and resets input context at the boundary.

| Evaluation input | Exact-byte bigram bits | Three-lag bits | Delayed-state bits | Float tensor bits | Integer tensor bits with factors |
|---|---:|---:|---:|---:|---:|
| Three enwik9 windows | 3,088,066.069 | 3,316,474.711 | 3,261,273.512 | 3,743,651.875 | 3,742,999.266 |
| Silesia xml prefix | 1,780,436.089 | 1,515,365.861 | 1,488,865.110 | 1,783,146.627 | 1,793,491.771 |

The older bracket state reduces loss by 55,201.200 bits on
enwik9 and 26,500.751 bits on held-out Silesia compared with
the same three-lag estimate. The quantized tensor spends
654,933.197 and 304,626.661 more bits than the best respective
classical control. The tensor also loses before quantization.
Reject this factorization at the representation gate.

These are ideal probabilities of four byte classes. They omit
the bits to resolve a byte within its class and any artifact
framing. The integer column charges the 40 factor bytes once per
corpus. The classical columns give the fitted counts for free.
The experiment produced no new enwik9 stream. The best complete
result remains 237,012,080 bytes, 21,337,884 bytes above xz -9.

## Reproduction

Supply the first RFC 0038 enwik9 window for training and the
three other windows followed by the Silesia xml file. The runner
reads exactly the first 1,048,576 bytes from each path.

```console
OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 python3 benchmarks/runners/delayed_markup_tensor.py ENWIK9_FIRST ENWIK9_OTHER_1 ENWIK9_OTHER_2 ENWIK9_OTHER_3 SILESIA_XML
```

Use Python 3.12.14 and NumPy 2.3.5. Base commit `05470bb` plus
RFC 0058. Linux 6.18.57, Intel Xeon Platinum 8573C (x86-64),
three visible logical CPUs, two-CPU quota, 10,207,480 KiB
visible RAM and an 8 GiB cgroup limit. A single process completed
in 0.352 s with 67,436 KiB peak RSS. The fit took 0.026 s and
integer contraction took 0.000106 s for the full 192-context
lookup table. These are single-run diagnostic timings.

- [Raw diagnostic losses and input digests](../../benchmarks/reports/raw/2026-11-30-delayed-markup-tensor.tsv)
