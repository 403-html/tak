# History in the rank-two switching weights

TCH9 uses recent rare outcomes twice. They select a row for calibrating the probability and a lane for the weight that mixes the calibrated and original predictions. RFC 0122 measured the first use. This experiment fixes both emitted probabilities and varies only where the weight is stored. The classical control smooths the same posterior update using the same feature inputs. Each profile updates its own weights after observing the bit.

## Predictive loss

Cells are excess causal log loss relative to TCH9, divided by eight. Positive values favor TCH9. Each column sums separate inputs with state reset. The enwik9 column contains three 16 MiB windows. The final panel contains three additional files from previously seen data types.

| Update and weight selector | Calgary | enwik9 windows | Mixed (5) | RFC 0122 transfer (3) | Additional transfer (3) |
|---|---:|---:|---:|---:|---:|
| chain / recent | +0.0 | +0.0 | +0.0 | +0.0 | +0.0 |
| chain / pooled | -38.1 | -128.6 | -4.6 | +45.9 | +4.4 |
| chain / rotation | +275.1 | +2,458.1 | +291.7 | +621.8 | +53.7 |
| chain / delayed | +189.3 | +1,683.3 | +168.0 | +420.8 | +38.7 |
| smooth / recent | +396.1 | +2,982.7 | +346.3 | +671.8 | +88.0 |
| smooth / pooled | +339.5 | +3,335.7 | +344.4 | +738.7 | +76.4 |
| smooth / rotation | +514.8 | +3,666.8 | +464.8 | +898.2 | +136.8 |
| smooth / delayed | +421.9 | +3,305.6 | +396.9 | +764.8 | +93.3 |

| Additional file | Pooled chain | Rotated chain | Delayed chain | Recent smoothed |
|---|---:|---:|---:|---:|
| CC0-1.0 | +1.7 | +4.9 | +4.3 | +5.8 |
| bricks.pgm | +0.2 | +5.7 | +5.1 | +30.1 |
| grep | +2.4 | +43.0 | +29.4 | +52.1 |

## Headroom for choosing one partition per block

For each input compare the pooled and recent rank-two joint probabilities. A selector with hindsight can save at most max(0, L_recent − L_pooled) bits for that input. An equal-prior probabilistic mixture of these two whole-block models has ideal loss min(L_recent,L_pooled) + 1 − log2(1 + 2^(−abs(L_recent−L_pooled))), with losses in bits. This is a retrospective calculation using the two prequential scores. It models one fixed expert identity per block and excludes finite-precision and framing costs.

| Panel | Inputs favoring pooling | Hindsight saving ceiling | Ideal mixture saving vs TCH9 (byte-equivalents) |
|---|---:|---:|---:|
| calgary | 13/18 | 62.54 | +60.33 |
| enwik9 | 3/3 | 128.63 | +128.26 |
| mixed | 4/5 | 8.26 | +7.64 |
| fresh | 0/3 | 0.00 | -0.37 |
| new | 0/3 | 0.00 | -0.33 |

## Resource measurements

| Update and selector | Summed scorer wall s | Summed user / system s | Highest peak KiB |
|---|---:|---:|---:|
| chain / recent | 17.218 | 12.574 / 0.329 | 94,840 |
| chain / pooled | 22.000 | 12.786 / 0.361 | 94,844 |
| chain / rotation | 19.243 | 12.516 / 0.311 | 94,840 |
| chain / delayed | 22.659 | 13.375 / 0.388 | 94,820 |
| smooth / recent | 40.130 | 22.736 / 0.583 | 94,832 |
| smooth / pooled | 44.136 | 19.876 / 0.398 | 94,844 |
| smooth / rotation | 19.703 | 16.559 / 0.404 | 94,876 |
| smooth / delayed | 14.887 | 14.408 / 0.410 | 94,840 |

All variants allocate 416 unsigned 64-bit weights (3,328 bytes) and the existing 851,968-byte fine table. Pooling uses one of four allocated lanes per group. Rotation adds 104 byte counters and delayed history adds 16 bytes of registers. Sharing or splitting weight lanes changes the number and order of updates that each weight receives. A gain cannot distinguish every possible mechanism for that effect.

## Reproduction

Use the RFC 0123 offline scorer based on a2e0b5f. Build libsais as in RFC 0101. For each file and selector use:

```sh
rustc --edition 2024 --cfg disagreement_probe -C opt-level=3 -C strip=symbols benchmarks/runners/block_run_model.rs -o probe
taskset -c 0 python3 benchmarks/runners/disagreement_probe.py ./libsais.so ./probe --weight-history recent INPUT
```

Substitute pooled, rotation or delayed for recent. Add --smooth for the matched classical control (pinned to CPU 1 in this run). Reuse the RFC 0122 input manifest and offsets. Additional inputs are /usr/bin/grep, /usr/share/common-licenses/CC0-1.0 and /usr/share/gimp/3.0/gimpressionist/Paper/bricks.pgm. Each input passed a forward/inverse block-sort digest check. Baseline family event counts and loss matched the previously recorded scorer on all 29 shared cases. Each scorer ran single-threaded under a 1 GiB per-process virtual-address limit on Linux 6.18.57, x86-64 Xeon Platinum 8573C, a two-CPU quota, Rust 1.85.0, GCC 14.2.0 and Python 3.12.14. Concurrent single-run timings include scoring and exclude BWT preparation. None is a decoder throughput measurement.

[All per-family loss rows](../../benchmarks/reports/raw/2026-12-04-mixture-history-loss.tsv) · [Input hashes and resource rows](../../benchmarks/reports/raw/2026-12-04-mixture-history-resources.tsv) · [RFC 0122 data and inputs](2026-12-04-fine-history.md) · [Verified complete artifacts](2026-12-03-calibration-transfer.md)

## Decision

Retain recent outcomes in the weight selector. On the same enwik9 windows, pooling the fine calibration rows cost 5,304 byte-equivalents in RFC 0122, while pooling only the weights saved 129 here. The history matters more for estimating the candidate probability on these windows. Even perfect per-block selection between the two tested weight partitions could save only 62.54 byte-equivalents on Calgary. This modest ceiling and the transfer losses close the partition search. The experiment provides no evidence of a two-state representation limit. No full enwik9 artifact was produced by the offline variants.
