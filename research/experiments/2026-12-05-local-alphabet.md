# Local run alphabets and rank-two calibration

Test whether a recent run's error at the same calibration site transfers to complete files. Then compare two directions of block sorting and a decoder-derived probability distribution over the previous 64 run symbols. The two local-alphabet profiles share data, features, local mixture updates, grammar and framing. ALC1 uses the two-state tensor posterior at the underlying calibration layer. ALS1 smooths that layer's posterior. Both share earlier TAK model components.

## Single-pass screening

Cells are complete artifact bytes. Calgary is the sum of 18 independent streams. Each enwik9 window is 16 MiB. Each Debian panel contains three separate files. The adaptive file selection is accounted separately.

| Method | Calgary | enwik9 windows | Debian A | Debian B | Debian C |
|---|---:|---:|---:|---:|---:|
| TCH9 | 834,273 | 8,481,090 | 349,636 | — | — |
| RLC1 | 834,156 | 8,480,223 | 349,608 | 242,673 | 29,586 |
| RLS1 | 834,538 | 8,483,065 | 349,818 | 242,838 | 29,642 |
| RRC1 | 837,804 | 8,547,256 | 352,457 | 244,492 | — |
| RRS1 | 838,241 | 8,550,083 | 352,626 | 244,632 | — |
| ALC1 | 821,702 | 8,295,778 | 347,572 | 241,524 | 29,125 |
| ALS1 | 822,043 | 8,297,482 | 347,769 | 241,686 | 29,176 |

The full-file experiment follows the frozen RFC 0131 gate. [Per-file sizes, timings, peak memory, digests and round trips](../../benchmarks/reports/raw/2026-12-05-local-alphabet-screen.tsv) · [Predictive screening and ablations](2026-12-05-local-alphabet-probes.md)
