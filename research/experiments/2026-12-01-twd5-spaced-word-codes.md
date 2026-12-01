# Spaced one-byte dictionary entries

[RFC 0085](../../docs/rfcs/0085-twd5-spaced-word-codes.md) uses
TWD4's 32 code bytes for words with a trailing ASCII space.

| Input | Prior TWD3 or selected bytes | TWD5 complete bytes |
|---|---:|---:|
| enwik9-124999680 | 2,298,772 | 2,305,097 |
| enwik9-624951296 | 2,155,703 | 2,161,878 |
| Silesia dickens | 2,692,506 | 2,702,312 |
| Silesia reymont | 1,335,740 | 1,339,423 |

The shorter transformed inputs produce larger complete artifacts.
Pooled enwik9 increases by 12,500 bytes versus TWD3 and by
20,592 versus TWD4. Every byte restores in all four trials.
The gate fails. The full enwik9 reference is 231,040,611 bytes,
15,366,415 bytes above xz -9.

## Reproduction

Use the [RFC 0084 inputs and pipeline](2026-12-01-twd4-expanded-palette.md).
Run the encoder with `word_dictionary.py prepare --spaced-words`.
Use the frozen outputs for the controls. Time preparation, inner
encoding, assembly, and direct decode with exact comparison using
`measure.py --cpu-time`. The trials are single-run screens.

Reproduce from the frozen RFC 0085 implementation at commit `557f452`. Linux 6.18.57, Intel Xeon Platinum
8573C (x86-64), three visible logical CPUs, two-CPU quota,
10,207,480 KiB visible RAM, and an 8 GiB cgroup limit.
Rust 1.85.0, Python 3.12.14, one codec thread, pinned to CPU 1.

- [Raw trials](../../benchmarks/reports/raw/2026-12-01-twd5-spaced-word-codes.tsv)
