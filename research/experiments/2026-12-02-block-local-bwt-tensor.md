# Block-local adaptive tensor on BWT runs

## Reproduction

Build the sorter and tracer from
[RFC 0101](../../docs/rfcs/0101-adaptive-bwt-runs.md).
Use the tracer source at base commit
`aa552f6d8404482313e7e45e2cb8fa8157ef202c` and the scorer
from this experiment. Run the fixed configuration in
[RFC 0107](../../docs/rfcs/0107-block-local-bwt-tensor.md).
The driver records the SHA-256 digest of each input slice.

```console
rustc --edition 2024 -C opt-level=3 -C strip=symbols benchmarks/runners/bwt_adaptive_tensor.rs -o score
OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1 taskset -c 1 python3 benchmarks/runners/measure.py --cpu-time --timing pipeline.tsv --stdout /dev/null python3 benchmarks/runners/bwt_adaptive_tensor.py ./libsais.so ./block-run-model ./score ENWIK9 CALGARY SILESIA screen.tsv --scratch /dev/shm
```

The run used Debian 13.7, Linux 6.18.57, an Intel Xeon
Platinum 8573C, and one pinned logical CPU. The cgroup
allowed two CPUs and 8 GiB. Tools were GCC/G++ 14.2.0,
Rust 1.85.0, Python 3.12.14, and NumPy 2.3.5. The scorer
uses integer frequencies. Its measurement sums
floating-point base-two log losses, so low-order digits can
vary across math libraries.

There was one completed screening run. Earlier attempts
exposed a temporary filename collision and a blend that
rounded a rare outcome's frequency to zero. The final run
uses separate trace and scorer filenames and clamps mixed
frequencies to the valid interval. The scorer tests cover
the blend endpoints, malformed input, and deterministic
adaptation. Treat the results and timings as exploratory.

[Input digests, loss and scorer timings](../../benchmarks/reports/raw/2026-12-02-block-local-bwt-tensor.tsv)

## Results

The table gives summed first-rank-bit loss divided by
the number of uncompressed input bytes. Lower is better.

| Corpus | Input bytes | TBR4 | Short counts | Dense counts | Short tensor | Full tensor |
|---|---:|---:|---:|---:|---:|---:|
| enwik9 windows | 33,554,432 | 0.244837 | 0.243518 | **0.241258** | 0.243700 | 0.242981 |
| Calgary | 3,251,493 | 0.278786 | 0.276871 | **0.275228** | 0.277255 | 0.276355 |
| Silesia subset | 94,966,371 | 0.154145 | 0.152434 | **0.149790** | 0.152598 | 0.151703 |

The full tensor improved on unmodified TBR4 and the
short tensor on every input. Adding the older-byte
factor saved 0.000720, 0.000900, and 0.000895 bits per
input byte on enwik9, Calgary, and Silesia, respectively.
The full tensor saved at least 0.0005 against the short
count table on each pooled corpus. The dense table
still led by 0.001723, 0.001127, and 0.001913 bits per
input byte. The full tensor beat the dense table on
seven Calgary files. Both enwik9 windows and all three
Silesia files favored the dense table.

The complete diagnostic took 28.704 s at 305,948 KiB
peak process RSS. The scorer processes took 11.869 s
in total at up to 9,216 KiB peak process RSS. These
scorer times include evaluating all five predictors.
[Pipeline timing](../../benchmarks/reports/raw/2026-12-02-block-local-bwt-tensor-timing.tsv)

## Decision and limits

Stop this model at the predictive gate. Local learning
made the older-run signal transfer across the three
corpora. The dense count control used that signal
more effectively at the pooled corpus level. The
results apply to this diagonal-core factorization and
its fixed adaptation rule. This screen covered only
the first rank bit. All windows and files used a
single BWT block and a fresh model.

The accepted complete artifacts in
[RFC 0104](2026-12-02-bwt-larger-blocks.md) remain the
distance-to-goal references. TAK's enwik9 artifact is
196,977,201 bytes, 2,458,335 bytes below the tuned xz
result and 22,799 bytes below the decimal 197 MB M2
line. Reaching the strict M3 target of less than
130 MB requires saving another 66,977,202 bytes.
The selected Calgary artifact is 845,335 bytes,
40,381 bytes below stock xz -9 -T1.
