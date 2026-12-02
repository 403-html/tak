# Two-run tensor train for the first BWT rank bit

[RFC 0105](../../docs/rfcs/0105-bwt-two-run-tensor-train.md)
tests whether the older of two BWT runs adds information
beyond the front byte and previous rank and length state.
The tensor train compresses the residual of a count table
with the longer context.

| Corpus | Input bytes | TBR4 bits/byte | Short classical | Dense classical | Tensor train | Tensor with parameter charge |
|---|---:|---:|---:|---:|---:|---:|
| enwik9 windows | 33,554,432 | 0.285311 | 0.287994 | 0.278213 | 0.283156 | 0.284285 |
| Calgary, independent files | 3,251,493 | 0.278786 | 0.280077 | 0.272617 | 0.275918 | 0.287571 |

These figures cover one binary decision per scored run.
They measure predicted log loss rather than artifact size.
Each tensor result pays 4,736 bytes once per corpus.
The tensor train saves 72,304 bits before that charge on
enwik9 and 9,327 on Calgary. After charging the model it
saves 34,416 bits on enwik9 and adds 28,561 on Calgary.
The dense classical comparison has the smallest raw loss.
The tensor fails the transfer gate before any format change.

## Reproduction

Build the [RFC 0101](../../docs/rfcs/0101-adaptive-bwt-runs.md)
sorter and Rust runner. Use Python 3.12.14 with NumPy 2.3.5.

```console
OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1 taskset -c 1 python3 benchmarks/runners/bwt_rank_tensor.py LIBSAIS RUNNER ENWIK9 CALGARY OUTPUT
```

Source `b79cb2b` plus RFC 0105. Linux 6.18.57 and Intel Xeon
Platinum 8573C. Use one thread with a two-CPU quota and an
8 GiB cgroup memory limit. The single screening run took
10.166 s at 423,208 KiB peak process RSS for the trace and
diagnostic together. These are exploratory timings.

[Raw rows and input digests](../../benchmarks/reports/raw/2026-12-02-bwt-two-run-tensor-train.tsv)
