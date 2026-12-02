# Compact two-run tensor correction

[RFC 0106](../../docs/rfcs/0106-bwt-tensor-residual-only.md)
reduces side information from 4,736 to 1,344 bytes and applies
the correction directly to the adaptive TBR4 predictor.

| Corpus | Input bytes | TBR4 bits/byte | Short classical | Dense residual | Tensor residual | Tensor with parameter charge |
|---|---:|---:|---:|---:|---:|---:|
| Fresh enwik9 windows | 33,554,432 | 0.274114 | 0.276714 | 0.271850 | 0.273806 | 0.274126 |
| Calgary, independent files | 3,251,493 | 0.278786 | 0.280077 | 0.276900 | 0.278620 | 0.281927 |
| Silesia Reymont, Samba and XML | 33,578,882 | 0.141221 | 0.149210 | 0.144021 | 0.142968 | 0.143288 |

Each result pays for the 1,344-byte tensor once per corpus.
Charging each independent file would cost more. The compact
tensor adds 403 bits to the enwik9 diagnostic, 10,210 on
Calgary, and 69,407 on Silesia after the charge. The uncharged
tensor also regresses on Silesia. These are first-bit
predictive measurements. The experiment leaves TBR4 selected.

RFC 0105's dense model found a two-run signal on both tested
corpora. The static corrections in this experiment failed
to transfer. A follow-up can test a block-local adaptive
tensor with the same two-run features and compare it with
a block-local classical control under matching resource limits.

## Reproduction

Build the sorter and runner from the
[RFC 0101 commands](../../docs/rfcs/0101-adaptive-bwt-runs.md).
Use Python 3.12.14 and NumPy 2.3.5.

```console
OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1 taskset -c 1 python3 benchmarks/runners/bwt_rank_tensor.py LIBSAIS RUNNER ENWIK9 CALGARY OUTPUT --residual-only SILESIA --parameters CORES
```

Source `390e18c` plus RFC 0106. Pin to CPU 1 on Linux
6.18.57 with an Intel Xeon Platinum 8573C, a two-CPU quota
and an 8 GiB cgroup memory limit. Use one thread. The single
screen took 13.982 s at 422,912 KiB peak process RSS for the
trace and diagnostic together. These are exploratory timings.

[Raw rows and input digests](../../benchmarks/reports/raw/2026-12-02-bwt-tensor-residual-only.tsv)
