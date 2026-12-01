# Larger training sample for the TWD7 dictionary

[RFC 0091](../../docs/rfcs/0091-twd7-larger-training-budget.md)
doubles only the distributed training budget. It keeps the same
96-slot palette and existing TWD7 decoder.

| Input | TWD6 prefix | Best of intervening arms | 16 MiB training complete bytes |
|---|---:|---:|---:|
| enwik9-124999680-16MiB | 4,483,127 | 4,479,651 | 4,478,609 |
| enwik9-624951296-16MiB | 4,286,747 | 4,281,240 | 4,281,689 |
| Silesia Dickens | 2,676,587 | 2,674,295 | 2,674,001 |
| Silesia Samba | 4,386,814 | 4,312,223 | 4,311,120 |

Pooled windows save 9,576 bytes (0.109%) versus the TWD6
prefix and 1,713 against the same combined profile with 8 MiB.
Dickens saves 294 bytes and Samba saves 1,103 against their
smallest earlier trials. All four candidate decodes restore
exactly. Advance to full enwik9.

## Reproduction

Use the [RFC 0088 inputs and pipeline](2026-12-01-twd6-distributed-training.md).
Give `word_dictionary.py prepare` the options
`--adaptive-palette-96 --distributed-training --training-mib 16`.
The original training options remain available. The measurements
time preparation, inner encode, assembly, and direct decode with
exact comparison. Include every header byte and use the smallest
complete file when comparing profiles.

Source `81e7e3e` plus RFC 0091. Host, Rust and Python versions,
CPU affinity, memory cap and one codec thread match RFC 0088.
The raw timings are single-run screens.

- [Raw window and transfer trials](../../benchmarks/reports/raw/2026-12-01-twd7-larger-training-budget-screen.tsv)
