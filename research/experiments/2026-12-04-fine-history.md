# Contribution of recent errors to TCH9 calibration

The accepted TCH9 model uses the last two rare-outcome indicators to select one of four fine calibration rows per decision family, confidence bin and front byte. RFC 0122 varies only that row choice. The mixture still uses the real recent history to select its weight lane. All variants use the same weight update and learn their own weights causally.

## Offline loss

Each number is the control's log loss minus TCH9's log loss in byte-equivalents. Positive values favor the actual recent history. Pooled uses one row per site, rotation uses all four equally, and delayed uses the same history shifted by 16 visits. Each allocates the same number of fine rows. The comparison with rotation and delayed history tests whether nominal table capacity alone accounts for the benefit.

| Panel | Inputs | Pooled | Rotation | Delayed |
|---|---:|---:|---:|---:|
| calgary | 18 | +100.5 | +543.4 | +321.2 |
| enwik9 | 3 | +5,304.1 | +7,265.6 | +4,659.9 |
| mixed | 5 | +365.7 | +723.8 | +433.6 |
| fresh | 3 | +1,434.7 | +1,724.2 | +1,252.5 |

| Fresh input | Pooled | Rotation | Delayed |
|---|---:|---:|---:|
| burlap.pgm | -1.3 | -0.6 | -3.2 |
| ca-HepPh.txt | +1,437.1 | +1,683.5 | +1,232.7 |
| sed | -1.1 | +41.2 | +23.0 |

## Cost and reproducibility

| Selector | Summed score wall s | Summed user / system s | Highest scorer RSS KiB |
|---|---:|---:|---:|
| recent | 12.085 | 11.707 / 0.295 | 94,792 |
| pooled | 12.490 | 12.017 / 0.354 | 94,804 |
| rotation | 29.709 | 18.640 / 0.343 | 94,808 |
| delayed | 23.826 | 13.133 / 0.500 | 94,812 |

Single-sample timing includes scoring on the transformed block. Input preparation and its forward/inverse BWT hash check are separate. One logical CPU per probe, some concurrent jobs on a two-CPU quota. Linux 6.18.57, Xeon Platinum 8573C, Rust 1.85.0, GCC 14.2.0 and Python 3.12.14. Both preparation and scorer processes had a 1 GiB address-space limit. The fine table occupies 851,968 bytes in all variants. The rotation selector adds 26,624 bytes of counters for the experiment. Delayed history adds 16 bytes of registers.

Use the RFC 0122 scorer based on c6cd5ff. Compile against the standalone Rust runner. Repeat the command with pooled, rotation and delayed. Baseline log loss was checked against the previous recorded TCH9 trace on every shared input to within 0.01 byte-equivalent.

```sh
rustc --edition 2024 --cfg disagreement_probe -C opt-level=3 -C strip=symbols benchmarks/runners/block_run_model.rs -o probe
taskset -c 1 python3 benchmarks/runners/disagreement_probe.py ./libsais.so ./probe --calibration-history recent INPUT
```

Use all Calgary members individually and the [RFC 0121 paths and window offsets](2026-12-04-frozen-disagreement-transfer.md). The additional files are /usr/bin/sed, GIMP gimpressionist/Paper/burlap.pgm and the decompressed SNAP ca-HepPh.txt. The fresh panel uses different files within previously seen input types. These scores establish predictive effects within TCH9. Complete artifact size, encoder speed and decoder speed for the controls were not measured.

[SNAP graph](https://snap.stanford.edu/data/ca-HepPh.html) · [Loss by file and decision family](../../benchmarks/reports/raw/2026-12-04-fine-history-loss.tsv) · [Input hashes and resource rows](../../benchmarks/reports/raw/2026-12-04-fine-history-resources.tsv)

## Decision

Retain the two recent outcome bits. All four panel totals favored them even against controls with the same allocated table. The fresh graph contributed almost the entire fresh-panel gain against pooling. Pooling performed slightly better on the raster and executable. This comparison isolates row selection and its downstream weight adaptation. It does not isolate a unique benefit of tensor arithmetic or establish a higher-rank requirement.
