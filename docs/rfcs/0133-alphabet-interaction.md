# RFC 0133. Measure overlap between run history and the local alphabet

The rank-two base uses outcomes from earlier visits to a calibration site. The local alphabet uses the last 64 runs. Both represent dependencies beyond the adjacent byte pair. If they correct the same predictions, adding the alphabet should reduce the byte saving from the rank-two update. An aggregate record alone cannot distinguish overlap from a few unusually favorable files.

Use a paired difference of differences from RFC 0131's complete artifacts. For each input, subtract RLC1 size from RLS1 size to measure the tensor update with the alphabet disabled. Subtract ALC1 from ALS1 with the alphabet enabled. Compare the two differences. Keep Calgary, enwik9 windows, full enwik9, the three Debian panels and structured transfer separate. Do not pool windows with their parent file.

Also bound the remaining opportunity to choose between ALC1 and ALS1 once per file. Sum max(0, ALC1 bytes minus ALS1 bytes). Both streams already identify their profile. This is a hindsight ceiling for these two existing streams. If it cannot close the PPMd gap on either benchmark, close whole-file selection as a path to that checkpoint. Use the existing timings and byte comparisons. This analysis introduces no stream profile.

## Prospective counterexample check

All 34 archived comparisons favored ALC1 over ALS1. Freeze the four profiles and test four more files. Use the system ls executable, zone1970.tab, DejaVuSansMono.ttf and a deterministic 65,536-byte noise control. The control concatenates SHA-256 digests of consecutive little-endian 32-bit integers starting at zero. Retain every outcome, including ties. Require byte-exact restoration under a 1 GiB process limit. A single tie or loss refutes strict dominance on every tested input.

## Result

ALC1 was smaller than ALS1 on all 38 input cases. Even choosing the better of these two completed streams with hindsight saves **zero additional bytes** over always using ALC1 on these inputs. The three enwik9 windows also belong to the full file. File types and earlier development usage limit generalization.

| Panel | Cases | Tensor saving without alphabet, bytes | With alphabet, bytes | Change in saving |
|---|---:|---:|---:|---:|
| Calgary | 18 | 382 | 341 | −41 |
| enwik9 windows | 3 | 2,842 | 1,704 | −1,138 |
| Full enwik9 | 1 | 53,361 | 30,357 | −23,004 |
| Debian A | 3 | 210 | 197 | −13 |
| Debian B | 3 | 165 | 162 | −3 |
| Debian C | 3 | 56 | 51 | −5 |
| Structured transfer | 3 | 1,342 | 1,000 | −342 |
| Prospective | 4 | 183 | 180 | −3 |

On full enwik9, local counts reduced the marginal benefit of fast tensor inference by 43.1%. The remaining 30,357 bytes are a verified benefit from the calibration update with matched features. This interaction does not identify which individual bits improved.

On the prospective noise input ALC1 beat ALS1 by 24 bytes, but exceeded the 65,536-byte raw input by 1,126 bytes. The local alphabet cost 357 bytes against RLC1. Savings between two models alone are insufficient evidence of useful compression.

The four fresh input paths are /usr/bin/ls, /usr/share/zoneinfo/zone1970.tab, /usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf and the specified noise stream. Build the runner at 39f46be using Rust 1.85.0, edition 2024, opt-level=3 and strip=symbols. Use RFC 0131's block_runs.py encode and decode commands with each profile and compare restored bytes using cmp. This run used libsais 9dfb327003f4fd62a649ff31e5538e7f7b734cba, compiled with gcc -O3 -shared -fPIC, Linux 6.18.64 x86-64 on AMD EPYC 9V74, one pinned logical CPU and one repetition. All processes ran with a 1 GiB address-space limit. The raw rows report both operation times, CPU seconds and peak RSS. Historical timings come from a different host. Reproduce the paired byte comparison with python3 benchmarks/runners/alphabet_interaction.py.

Close whole-file switching between these profiles as a way to reach PPMd. The checkpoint still requires 5,502,807 fewer bytes on enwik9 and 27,179 on selected Calgary. Investigate alphabet probabilities inside the block.

[Per-input differences](../../benchmarks/reports/raw/2026-12-10-alphabet-interaction.tsv) · [Prospective artifact digests and resources](../../benchmarks/reports/raw/2026-12-10-alphabet-interaction-transfer.tsv) · [Historical sizes and resources](../../research/experiments/2026-12-05-local-alphabet.md)
