# Select short-code words for their actual token cost

[RFC 0083](../../docs/rfcs/0083-twd3-short-word-selection.md)
lets three-letter words compete for the twelve one-byte slots.
It scores the short and long slots with their actual token
lengths. The same seekable TK32 decoder reads the payload.

| Input | Frozen TWD2 bytes | Frozen RFC 0082 bytes | Cost-aware TWD3 bytes |
|---|---:|---:|---:|
| enwik9-124999680 | 2,312,623 | 2,308,877 | 2,298,772 |
| enwik9-624951296 | 2,167,750 | 2,163,505 | 2,155,703 |
| Silesia dickens | 2,720,777 | 2,715,556 | 2,692,506 |
| Silesia reymont | 1,335,918 | 1,336,673 | 1,336,620 |

The candidate saves 25,898 bytes (0.578%) on the pooled
enwik9 windows and 28,271 bytes (1.039%) on dickens versus
TWD2. Reymont keeps the 1,335,740-byte plain artifact from
RFC 0079. All four candidate decodes restore exactly and
meet the memory limit. The pooled result justifies one
full-file trial.

## Reproduction

Follow the measurement procedure and use the inputs in
[RFC 0082's report](2026-12-01-twd3-one-byte-word-codes.md).
Give `word_dictionary.py prepare` both `--short-codes` and
`--three-letter-words`. Time the same four stages. Select
the smallest complete physical file and prefer a previous
profile on ties. The frozen control sizes and hashes are
in RFC 0082's raw log.

Source `8c2f8fa` plus RFC 0083. Linux 6.18.57, Intel Xeon
Platinum 8573C (x86-64), three visible logical CPUs, two-CPU
quota, 10,207,480 KiB visible RAM, and an 8 GiB cgroup limit.
Rust 1.85.0, Python 3.12.14, one codec thread, pinned to CPU 1.
The screened wall time, process CPU time, and peak RSS are
single-run measurements.

- [Raw candidate trials](../../benchmarks/reports/raw/2026-12-01-twd3-short-word-selection-screen.tsv)
- [Raw control trials](../../benchmarks/reports/raw/2026-12-01-twd3-one-byte-word-codes.tsv)
