# Fresh-input validation of high-disagreement mixing

RFC 0121 freezes the RFC 0120 threshold and the 32-decision winner history. Use TCH9 whenever the three context orders span fewer than 512 frequency units. Otherwise use the gradient mixture or its rank-two comparator. Both alternatives see the same inputs. Each uses its original RFC 0120 lane updates. No parameters were fitted on these cases.

The table reports the change in causal log loss relative to TCH9, divided by eight. Negative values favor the candidate. Low- and middle-spread decisions contribute zero by construction. A byte-equivalent of predictive loss is an offline measurement. It does not include coder termination or framing.

| Case | High-spread decisions | Gradient excess | Rank-two excess | Score wall s | Peak RSS KiB |
|---|---:|---:|---:|---:|---:|
| enwik9-100000000 | 11,982,918 | -276.90 | +751.34 | 10.436 | 94,804 |
| enwik9-500000000 | 3,887,514 | -105.62 | +25.39 | 4.747 | 94,776 |
| enwik9-900000000 | 9,979,840 | -202.61 | +658.28 | 9.911 | 94,796 |
| mixed-DejaVuSerif.ttf | 508,081 | +50.75 | +1.59 | 0.900 | 16,676 |
| mixed-MPL-2.0 | 11,345 | -0.58 | -1.12 | 0.059 | 15,044 |
| mixed-ca-HepTh.txt | 437,627 | -4.07 | -15.32 | 0.801 | 15,424 |
| mixed-marble.pgm | 48,419 | +11.18 | -1.79 | 0.141 | 15,268 |
| mixed-tar | 553,960 | +80.00 | +28.24 | 0.854 | 16,804 |
| **enwik9 total** | **25,850,272** | **-585.13** | **+1,435.01** | 25.095 | 94,804 |
| **mixed total** | **1,559,432** | **+137.27** | **+11.60** | 2.755 | 16,804 |

## Decision

Close both candidates at the offline gate. The classical rule improved all three new enwik9 windows. Its 585.13 byte-equivalents of improvement replicated the direction seen in RFC 0120. Only the license text and graph improved on the mixed panel. The font and executable together cost 130.75 byte-equivalents. Rank two improved the graph, raster and license text, but increased total loss on both panels. This comparison gives no reason to increase tensor rank. The next independent question is whether TCH9’s accepted fine calibration table benefits from its two history bits when the table capacity and mixture rule are controlled.

## Reproduction and limits

Use the scorer from commit 1789c93. Compile with Rust 1.85.0 and run the following command separately for each input. For enwik9 add --bytes 16777216 and --offset with the decimal offset in the table. The windows are new to this probe and come from the same enwik9 corpus used in development. Each input starts with empty model state.

```sh
rustc --edition 2024 --cfg disagreement_probe -C opt-level=3 -C strip=symbols benchmarks/runners/block_run_model.rs -o probe
taskset -c 1 python3 benchmarks/runners/disagreement_probe.py ./libsais.so ./probe --winner-window 32 INPUT
```

Use Debian's /usr/share/common-licenses/MPL-2.0 (base-files 13.8+deb13u7), /usr/bin/tar (1.35+dfsg-3.1), DejaVuSerif.ttf (fonts-dejavu-core 2.37-8), and GIMP gimpressionist/Paper/marble.pgm (gimp-data 3.0.4-3+deb13u11). Decompress SNAP ca-HepTh.txt.gz with gzip before scoring. The graph is scored in its published edge-list serialization. The raster is scored in its published PGM representation.

Linux 6.18.57, x86-64 Xeon Platinum 8573C, two-CPU quota. The probe ran on one pinned logical CPU. Each process had a 1 GiB address-space limit. Every input passed the reversible block-sort digest check. Single-run scorer timings include all predictors and the existing replay microbenchmark. They exclude input preparation. Exact restoration, throughput and peak RAM for the accepted codec are in the full-artifact report. These offline candidates produced no compressed files.

[Coauthorship graph](https://snap.stanford.edu/data/ca-HepTh.html) · [Input hashes and resource rows](../../benchmarks/reports/raw/2026-12-04-frozen-disagreement-transfer-resources.tsv) · [All losses by decision and spread](../../benchmarks/reports/raw/2026-12-04-frozen-disagreement-transfer-loss.tsv) · [RFC 0120 discovery data](2026-12-04-disagreement.md) · [Full artifacts](2026-12-03-calibration-transfer.md)
