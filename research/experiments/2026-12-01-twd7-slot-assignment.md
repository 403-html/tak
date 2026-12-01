# Optimize the TWD7 dictionary slot assignment

[RFC 0092](../../docs/rfcs/0092-twd7-slot-assignment.md)
tests frequency-based promotion with fixed membership and joint
optimization of dictionary membership and code width. Both use the
same palette, TK32 encoder and decoder as RFC 0091.

| Input | RFC 0091 complete bytes | Frequency complete bytes | Joint complete bytes |
|---|---:|---:|---:|
| enwik9-124999680-16MiB | 4,478,609 | 4,478,540 | 4,477,733 |
| enwik9-624951296-16MiB | 4,281,689 | 4,281,417 | 4,279,710 |
| dickens | 2,674,001 | 2,673,020 | 2,672,288 |
| samba | 4,311,120 | 4,310,148 | 4,307,019 |

The frequency arm saves 341 bytes on the pooled enwik9
windows. The joint arm saves 2,855 bytes (0.033%).
The size gate requires 8,761 bytes. All eight streams restore exactly.
End both arms at the screen. The best verified full enwik9 result is
229,777,399 bytes, 14,103,203 above xz -9 and 32,777,399 above M2.

| Candidate | Encode s | Encode MB/s | Encode peak process KiB | Decode and compare s | Decode and compare MB/s | Decode peak process KiB |
|---|---:|---:|---:|---:|---:|---:|
| frequency | 117.393 | 0.557 | 173,160 | 19.888 | 3.286 | 64,800 |
| joint | 96.111 | 0.680 | 173,192 | 20.071 | 3.256 | 64,956 |

Each row sums wall time across four independent files and reports the
largest peak process RSS. Encode time includes preparation, one inner
encode and wrapper assembly per input. The figures exclude candidate
search. The comparison uses a previously recorded control. The raw
rows contain wall and CPU time per stage. These are single-run screens.
The Samba frequency encode overlapped local checks. Treat its wall
time as screening data only.

## Reproduction

Use the [RFC 0091 pipeline and inputs](2026-12-01-twd7-larger-training-budget.md).
Add `--slot-assignment frequency` or `--slot-assignment joint` to
the RFC 0091 preparation command. Use the same inner encoder, wrapper
assembly, direct decode and byte comparison. Use RAM-backed scratch.

Source `37bbf18` plus RFC 0092. Host, Rust and Python versions,
CPU affinity, memory cap and one codec thread match RFC 0088.

[Raw trials](../../benchmarks/reports/raw/2026-12-01-twd7-slot-assignment.tsv)
