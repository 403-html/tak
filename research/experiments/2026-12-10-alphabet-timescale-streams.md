# Two memory lengths for predicting the next run symbol

MSC1 tracks the last 16 and 256 run symbols. At each visit to the same front byte its rank-two posterior changes the relative weight given to those histories. MSS1 has identical emissions, integer arithmetic, initial weights, history and base model. It smooths the updated weight over 32 visits. ALC1 is the previous 64-run record holder. Neither new profile increases tensor rank.

## Complete artifact screen

One complete stream per input. The windows are three separate 16 MiB slices. Panel totals include all framing. A lower total wins.

| Profile | Calgary (18) | enwik9 windows (3) | Transfer (4) | Reserved (3) | Structured (3) |
|---|---:|---:|---:|---:|---:|
| ALC1 | 821,702 | 8,295,778 | 342,281 | 235,313 | 2,092,557 |
| MSS1 | 818,921 | 8,271,271 | 341,218 | 234,267 | 2,103,036 |
| MSC1 | 818,190 | 8,262,022 | 340,604 | 234,192 | 2,098,451 |

| Profile | Summed encode s | MB/s | Summed decode + compare s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|
| ALC1 | 20.053 | 3.337 | 18.769 | 3.565 | 92,724 / 93,748 |
| MSS1 | 22.562 | 2.966 | 19.729 | 3.391 | 92,724 / 93,748 |
| MSC1 | 21.724 | 3.080 | 19.480 | 3.435 | 92,732 / 93,744 |

MSC1 passed all four preregistered panels. The extra structured panel exposed a limit. MSC1 saved 395 bytes against ALC1 on JSON but grew by 3,844 bytes on SQLite and 2,445 bytes on the collaboration graph. It still beat the matched smoothed update on each of those files. Profile choice matters for general-purpose use.

[All input digests, timings and restoration checks](../../benchmarks/reports/raw/2026-12-10-alphabet-timescale-streams-screen.tsv)
