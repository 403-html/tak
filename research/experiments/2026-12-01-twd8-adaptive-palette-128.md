# Test 128 one-byte dictionary slots

[RFC 0093](../../docs/rfcs/0093-twd8-adaptive-palette-128.md)
tests 128 one-byte codes with the same distributed 16 MiB training
sample, word ranking, and TK32 settings as RFC 0091.

| Input | RFC 0091 bytes | TWD8 bytes | Difference | Encode s | Encode MB/s | Encode peak process KiB | Decode and compare s | Decode and compare MB/s | Decode peak process KiB |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| enwik9-124999680-16MiB | 4,478,609 | 4,479,934 | +1,325 | 18.430 | 0.910 | 146,272 | 5.305 | 3.163 | 49,100 |
| enwik9-624951296-16MiB | 4,281,689 | 4,282,144 | +455 | 18.548 | 0.905 | 146,456 | 5.189 | 3.233 | 48,796 |
| dickens | 2,674,001 | 2,671,144 | -2,857 | 11.115 | 0.917 | 132,084 | 3.608 | 2.825 | 38,688 |
| samba | 4,311,120 | 4,261,184 | -49,936 | 48.328 | 0.447 | 163,636 | 5.409 | 3.994 | 60,352 |

The 128-slot arm adds 1,780 complete bytes across the two
enwik9 windows. All four streams restore exactly and meet
the memory limit. End the arm at the pooled size gate.
The best verified full enwik9 artifact uses 229,777,399 bytes,
14,103,203 above xz -9 and 32,777,399 above M2.

## Reproduction

Use the [RFC 0091 pipeline and inputs](2026-12-01-twd7-larger-training-budget.md).
Replace `--adaptive-palette-96` with `--adaptive-palette-128`
in the preparation step. Encode one TK32 payload and assemble
one wrapper per input. The encode total includes preparation,
inner encoding, and assembly. It excludes candidate search.
Use direct decode and compare every restored byte. Use
RAM-backed scratch. The control was measured before the trial.

Source `d0ba2bc` plus RFC 0093. Host, Rust and Python versions,
CPU affinity, memory cap and one codec thread match RFC 0088.
The raw timings are single-run screens.

[Raw trials](../../benchmarks/reports/raw/2026-12-01-twd8-adaptive-palette-128.tsv)
