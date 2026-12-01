# Test 96 adaptive dictionary slots

[RFC 0089](../../docs/rfcs/0089-twd7-adaptive-palette-96.md)
expands TWD6's 64 one-byte slots to 96. Each physical TWD7
header includes its 64 additional palette bytes.

| Input | Frozen TWD6 prefix bytes | TWD7 bytes | Savings |
|---|---:|---:|---:|
| enwik9-124999680-16MiB | 4,483,127 | 4,479,651 | 3,476 |
| enwik9-624951296-16MiB | 4,286,747 | 4,283,929 | 2,818 |
| Silesia Dickens | 2,676,587 | 2,674,295 | 2,292 |
| Silesia Samba | 4,386,814 | 4,341,070 | 45,744 |

All four decodes pass exact comparison. Samba saves 1.043%.
The pooled 0.072% gain on enwik9 windows misses the full-file
gate. The retained full size is 230,058,862 bytes, 14,384,666
bytes above xz -9.

## Reproduction

Use the [RFC 0088 inputs and pipeline](2026-12-01-twd6-distributed-training.md).
Use `word_dictionary.py prepare --adaptive-palette-96` for
TWD7. The decoder uses the same direct TK32 path. Time all
four stages with `measure.py --cpu-time`. The control values
come from the prefix rows of RFC 0088.

Source `53dfa2d` plus RFC 0089. Hardware, Rust and Python
versions, memory limit, CPU affinity, and thread count
match RFC 0088. These are one-run screening measurements.

- [Raw trials](../../benchmarks/reports/raw/2026-12-01-twd7-adaptive-palette-96.tsv)
