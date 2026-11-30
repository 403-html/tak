# Delayed markup state with exact byte contexts

[RFC 0059](../../docs/rfcs/0059-exact-byte-markup-control.md)
uses the RFC 0058 split and delayed bracket state to predict
all 256 byte values. Positive savings mean the delayed model
uses fewer ideal bits than its own matched classical control.

| Held-out input | Saved bits over bigram | Saved bits per input byte | Saved bits over recent model | Saved bits per input byte |
|---|---:|---:|---:|---:|
| Pooled enwik9 | 292,463.806 | 0.092972 | 33,338.333 | 0.010598 |
| Silesia xml | −1,826,898.691 | −1.742266 | −1,484,255.465 | −1.415496 |

One of the three held-out enwik9 windows also regresses against
the stronger control. The pooled enwik9 result passes its gate.
The independent corpus fails both gates. These are ideal losses
on all bytes. Model data and compressed stream framing are outside
the diagnostic. No tensor fit or codec change follows this result.

## Reproduction

Use the first 1 MiB RFC 0038 window as training, the other three
as independent enwik9 evaluation, and the first 1 MiB of the
Silesia xml file for transfer. Time one run with `measure.py`.

```console
OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 python3 benchmarks/runners/exact_byte_markup.py ENWIK9_FIRST ENWIK9_OTHER_1 ENWIK9_OTHER_2 ENWIK9_OTHER_3 SILESIA_XML
```

Base is `f4c4207` plus RFC 0059. Linux 6.18.57, Intel Xeon
Platinum 8573C (x86-64), three visible logical CPUs, two-CPU
quota, 10,207,480 KiB visible RAM, 8 GiB cgroup limit. Python
3.12.14, NumPy 2.3.5, one process. The screening run took
0.514 seconds with 88,692 KiB of peak process RSS.

- [Raw ideal losses and digests](../../benchmarks/reports/raw/2026-11-30-exact-byte-markup-control.tsv)
