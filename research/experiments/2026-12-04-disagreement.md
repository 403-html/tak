# Predictive value of disagreement between context orders

RFC 0120 tests whether the context-order predictor that won the preceding rank or length decision deserves more weight now. A causal replay scores each outcome before revealing it. All candidates share the three context-order predictions, the TCH9 frequency, lane features, previous winner and two previous modal errors. Each candidate mixes TCH9 with the current prediction of the previous winner. The candidates differ in how they update one scalar weight. The classical projected-gradient control and the smoothed Bayesian control each have exactly the same 384 lanes and parameter count as the rank-two filter.

## Offline loss

Each entry after the event count is the change in sequential log loss from TCH9, divided by eight. Positive values cost more. The unit is a byte-equivalent of ideal log loss. No candidate stream was encoded. The baseline uses the actual integer frequencies from the frozen RFC 0119 scorer.

| Group | Events | Equal weights | Pooled chain | Conditioned rank 2 | Smoothed classical | Gradient classical |
|---|---:|---:|---:|---:|---:|---:|
| calgary | 8,002,914 | +4,076.6 | +930.1 | +612.7 | +1,737.0 | +1,509.1 |
| enwik9 | 65,292,716 | +41,922.1 | +8,469.6 | +4,205.6 | +5,227.8 | +1,587.0 |
| silesia | 274,360,354 | +324,952.8 | +54,662.9 | +23,649.7 | +23,011.9 | +8,432.2 |
| transfer | 10,004,350 | +6,148.8 | +1,311.6 | +699.5 | +1,418.9 | +919.4 |

| Decision and spread | Events | Equal weights | Pooled chain | Conditioned rank 2 | Smoothed classical | Gradient classical |
|---|---:|---:|---:|---:|---:|---:|
| rank / low | 30,350,635 | +1,857.5 | +321.4 | +861.6 | +977.8 | +1,985.2 |
| rank / middle | 144,049,871 | +32,565.9 | +4,849.9 | +10,129.0 | +10,339.2 | +1,320.1 |
| rank / high | 106,039,328 | +286,982.9 | +47,276.3 | +11,018.1 | +11,524.7 | +3,949.4 |
| length / low | 11,880,503 | +798.0 | +157.8 | +304.8 | +470.7 | +1,224.6 |
| length / middle | 41,742,334 | +10,416.1 | +2,228.5 | +3,194.4 | +3,857.0 | +2,061.5 |
| length / high | 23,597,663 | +44,479.8 | +10,540.3 | +3,659.7 | +4,226.1 | +1,906.9 |

Low spread is at most 128/4096. High spread starts at 512/4096. Pooled means one shared state, without feature lanes. Each group sum weights events by occurrence. The five transfer files are a coauthorship graph edge list, two raw PGM images, a Linux executable and a TrueType font. These are byte-level tests of the existing block-sort pipeline.

| Transfer input | Events | Equal weights | Pooled chain | Conditioned rank 2 | Smoothed classical | Gradient classical |
|---|---:|---:|---:|---:|---:|---:|
| DejaVuSans.ttf | 4,070,252 | +2,111.6 | +487.0 | +285.5 | +507.8 | +293.9 |
| ca-GrQc.txt | 1,111,580 | +647.0 | +127.0 | +48.6 | +170.0 | +101.2 |
| canvas2.pgm | 432,514 | +175.4 | +62.3 | +33.1 | +77.8 | +68.6 |
| openssl | 4,214,574 | +3,066.7 | +599.1 | +315.6 | +612.7 | +408.6 |
| stone.pgm | 175,430 | +148.0 | +36.2 | +16.7 | +50.4 | +47.1 |

[All per-file losses by family and spread](../../benchmarks/reports/raw/2026-12-04-disagreement-loss.tsv)

## Compute and memory for the one-decision history

Run each full probe once. Its timing includes feature extraction, all six scores and the contraction replay. Exclude input preparation and the BWT round-trip check. Record the scorer subprocess peak RSS. Apply the 1 GiB address-space cap to both the preparation process and the scorer.

| Group | Inputs | Score wall s | User / system CPU s | Peak RSS KiB |
|---|---:|---:|---:|---:|
| calgary | 18 | 1.880 | 1.644 / 0.226 | 16,552 |
| enwik9 | 2 | 11.494 | 11.394 / 0.057 | 94,784 |
| silesia | 5 | 74.793 | 62.031 / 0.349 | 263,440 |
| transfer | 5 | 4.446 | 2.831 / 0.095 | 17,652 |

Each conditioned filter uses 384 unsigned 32-bit weights (1,536 bytes), plus shared feature state. The posterior update computes the weighted likelihood of the second emission once and reuses it in the denominator. The two-state contraction therefore needs only one tracked weight. The scorer separately stores up to 65,536 replay triples (768 KiB) and a 32 KiB log-loss table. Neither belongs in a decoder.

Replay the first 65,536 decisions per input, or all decisions on shorter files. Rotate three implementations over one warm-up and five measured rounds. For each round sum time and event counts across inputs. Report the median of those five aggregate ns/event values. Compare exact state checksums for every round. The timer measures the posterior kernel alone.

| Implementation | ns/event | Cache hit rate | Added storage |
|---|---:|---:|---:|
| Arithmetic | 5.551 | — | 0 |
| Transition table | 5.322 | — | 16,388 bytes |
| Direct-mapped contraction cache | 8.287 | 0.32% | 16,384 bytes |

[Individual replay timings](../../benchmarks/reports/raw/2026-12-04-disagreement-replay.tsv) · [Input hashes, resource measurements and offsets](../../benchmarks/reports/raw/2026-12-04-disagreement-resources.tsv)

## Reproduction and limits

Base codec c029620. Use Linux x86-64, Xeon Platinum 8573C, a two-CPU quota and one pinned logical CPU. Rust 1.85.0, GCC 14.2.0 and Python 3.12.14. Build libsais as in RFC 0101. With fresh output paths run:

```sh
rustc --edition 2024 --cfg disagreement_probe -C opt-level=3 -C strip=symbols benchmarks/runners/block_run_model.rs -o probe
taskset -c 1 python3 benchmarks/runners/disagreement_probe.py ./libsais.so ./probe INPUT
```

Use all 18 Calgary files separately. Use --offset 374931456 and 874971136 with --bytes 16777216 for enwik9. Use whole Silesia dickens, nci, mozilla, x-ray and xml files. For the transfer sample, decompress SNAP ca-GrQc.txt.gz with gzip. Use GIMP gimpressionist/Paper/stone.pgm and canvas2.pgm plus /usr/bin/openssl and DejaVuSans.ttf. Every input passed a forward and inverse BWT digest check. Output loss rows identify rank (0) or length (1) and the spread band (0–2). Replay modes 0–2 follow the implementation table above. Floating point is used only to accumulate diagnostic log loss. The normal executable retains the previous stream profiles. On Calgary the frozen baseline scored 833,757.5 ideal bytes. Its verified complete streams totaled 834,273 bytes, including 504 framing bytes. The remaining 11.5 bytes are consistent with arithmetic-coder termination and rounding across 18 files. Full enwik9 speed, archive size changes and whole-decoder speedups are unmeasured for this probe.

[SNAP coauthorship data](https://snap.stanford.edu/data/ca-GrQc.html) · [TAK's existing full-artifact measurements](2026-12-03-calibration-transfer.md)

## Longer winner history

Repeat the frozen probe with `--winner-window 32`. The second emission now comes from the predictor with the most wins among the last 32 observed decisions of this family. Each predictor has one binary win history per family (24 extra bytes total). The tensor and classical candidates share these histories. Every baseline loss and event count matched the original replay. Positive deltas again indicate a loss against TCH9.

| Group | Rank-two excess | Smoothed excess | Gradient excess | Score wall s | Peak RSS KiB |
|---|---:|---:|---:|---:|---:|
| calgary | +418.1 | +1,061.1 | +881.9 | 2.342 | 16,552 |
| enwik9 | +4,053.8 | +4,376.3 | +582.8 | 14.588 | 94,784 |
| silesia | +22,150.0 | +18,101.3 | +3,131.8 | 90.362 | 263,468 |
| transfer | +445.4 | +963.8 | +591.9 | 3.732 | 17,640 |

Using the previous 32 wins reduced the conditioned chain’s excess on both development groups. A causal policy can use TCH9 on low- and middle-spread events and the rank-two mixture only on high-spread events. Because each lane has separate state and history comes from TCH9, its excess equals the high-spread row sum exactly.

| High-spread events only | Rank-two excess | Gradient excess |
|---|---:|---:|
| calgary | +177.4 | +435.6 |
| enwik9 | +1,327.5 | -447.8 |
| silesia | +9,395.6 | -707.7 |
| transfer | +60.2 | +174.8 |

## Interpretation

The strongest favorable result was classical. Using the gradient mixture only at high spread saved 447.8 byte-equivalents on the enwik9 windows and 707.7 on Silesia. It added 435.6 on Calgary and 174.8 on transfer. This is a retrospective subgroup observation and needs fresh validation.

Conditioning the rank-two state reduced loss relative to the pooled chain on Calgary and the enwik9 windows. TCH9 still scored better than the conditioned model on both. The projected-gradient classical control also beat rank two on the enwik9 windows. The experiment establishes a limitation of this previous-winner emission and update combination. It provides no evidence that rank two lacks capacity. Keep the existing stream profile and close this candidate before any rank-four or rank-eight search. Neither winner horizon passed the joint Calgary and enwik9-window gate. Test a better causal emission before adding latent states.

Fan et al. describe a learned MPS joint distribution, sequential marginalization to obtain coding distributions, and Gray-code bit-plane decomposition. Their abstract reports lossless graph and image experiments and a separate learned lossy image experiment. Here the shared features are causal statistics of a byte stream, and the MPS is a two-state mixture on top of an existing coder. Their results motivate testing structured inputs and alternate representations. This comparison uses the paper's published abstract. It does not reproduce their model.

[Learned Universal Entropy Coding With Tensor Networks](https://doi.org/10.1109/TSP.2026.3733034)
