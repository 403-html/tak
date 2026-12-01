# Combine TWD7 with distributed training

[RFC 0090](../../docs/rfcs/0090-twd7-distributed-palette.md)
combines the 96-slot dictionary and the distributed 8 MiB sample.

| Input | TWD6 prefix | TWD6 distributed | TWD7 prefix | Combined complete bytes |
|---|---:|---:|---:|---:|
| enwik9-124999680-16MiB | 4,483,127 | 4,481,697 | 4,479,651 | 4,480,050 |
| enwik9-624951296-16MiB | 4,286,747 | 4,281,240 | 4,283,929 | 4,281,961 |
| Silesia Dickens | 2,676,587 | 2,676,431 | 2,674,295 | 2,674,782 |
| Silesia Samba | 4,386,814 | 4,352,638 | 4,341,070 | 4,312,223 |

The combined arm improves the pooled enwik9 size by 7,863
bytes, 907 short of the gate. Samba saves 74,591 bytes
(1.700%) over its TWD6 prefix. All candidate streams restore
exactly. The full enwik9 reference is 230,058,862 bytes, or
14,384,666 above xz -9.

## Reproduction

Use the [RFC 0088 inputs and pipeline](2026-12-01-twd6-distributed-training.md).
Give `word_dictionary.py prepare` both `--adaptive-palette-96`
and `--distributed-training`. Use the same 8 MiB limit, encode
with the same wide-chain command, assemble the complete wrapper,
and verify with the direct decoder and byte comparison.

Source `8bb46f5`. Compiler, interpreter, hardware, process memory
limit, affinity and thread count match RFC 0088. These are one-run
screens, with per-stage wall time, CPU time and RSS in the raw rows.

- [Raw combined trials](../../benchmarks/reports/raw/2026-12-01-twd7-distributed-palette.tsv)
