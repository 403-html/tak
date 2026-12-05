# Predicting the next run symbol

Each experiment replays the same RLC1 rank and length bits. The scorer multiplies the probabilities of the observed rank bits to obtain the probability P assigned to that run symbol. All alternatives share the same length probabilities. Each model estimates its rank distribution before seeing the outcome. Score the ratio of its probability to P. No offline arm produces a stream. The classical and tensor updates have the same emissions, information and input order.

## Change in ideal loss against RLC1

Cells are summed excess bits divided by eight. Negative favors the candidate. A dash means the panel was introduced later. A hit means that the candidate distribution assigns positive mass to the observed successor.

| Model | Update | Calgary | Three enwik9 windows | Transfer | Reserved | Additional | Last | Final |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| successor | chain | +1,503.8 | -20,052.9 | +40.7 | +108.3 | — | — | — |
| successor | smooth | +8,099.2 | -1,194.5 | +4,290.8 | +374.1 | — | — | — |
| successor | fixed | +18,076.5 | +196,200.8 | +6,206.0 | +481.7 | — | — | — |
| lookup | chain | -344.7 | -10,650.9 | -2,963.8 | -49.1 | -62.4 | — | — |
| lookup | smooth | -703.6 | -13,460.0 | -2,899.4 | -51.5 | -56.6 | — | — |
| lookup | fixed | +15,653.5 | +320,330.6 | -2,216.9 | +177.9 | +3.5 | — | — |
| lookup-streak | chain | -367.4 | -11,581.0 | -2,838.8 | -44.3 | -57.3 | — | — |
| lookup-streak | smooth | -966.4 | -19,803.7 | -3,006.5 | -59.1 | -68.4 | — | — |
| lookup-streak | fixed | +15,653.5 | +320,330.6 | -2,216.9 | +177.9 | +3.5 | — | — |
| extend | chain | -349.9 | -11,830.2 | -3,097.4 | -44.2 | -55.5 | — | — |
| extend | smooth | -938.8 | -19,799.8 | -3,295.9 | -55.8 | -64.2 | — | — |
| extend | fixed | +15,755.8 | +323,584.9 | -2,406.9 | +185.0 | +10.2 | — | — |
| calibrated | chain | -739.6 | -16,845.9 | -2,553.7 | -55.7 | -61.4 | -1,754.0 | — |
| calibrated | smooth | -930.5 | -19,826.1 | -3,317.5 | -60.3 | -67.5 | -2,222.7 | — |
| calibrated | fixed | -428.5 | -12,431.3 | -3,063.0 | -44.5 | -61.0 | -2,054.9 | — |
| calibrated | scalar | -951.5 | -19,523.0 | -3,276.3 | -60.8 | -63.2 | -2,191.0 | — |
| alphabet | chain | -10,160.3 | -160,135.3 | -683.0 | -400.5 | -89.1 | -339.0 | -871.6 |
| alphabet | smooth | -12,453.6 | -184,445.2 | -2,035.6 | -523.0 | -219.6 | -1,148.7 | -1,664.2 |
| alphabet | fixed | -10,273.1 | -166,617.7 | +961.4 | -392.3 | -95.6 | +928.1 | -429.4 |

## Decisions

The previous successor of a byte pair helped on the enwik9 windows, but missed Calgary and both transfer panels. The lookup control uses one weight lane. The additional lookup-streak control keeps the four streak lanes and chooses a new source at every run. Compare extend to lookup-streak to separate extension from the lane partition. Its fast switching update lost to smoothing on every extended-match panel. Calibrating the cold and hot rates narrowed several gaps. The additional hidden state still failed the matched-control criterion.

The 64-run alphabet recovered much more predictive mass. The smoothed update beat the fast posterior on all seven panels. RFC 0131 carries that smoothed local update into an integer-coded artifact over both RLC1 and RLS1. This distinguishes the contribution of the base tensor update from the benefit of local frequency counts.

## Inputs and measurements

Calgary uses 18 independent files. Use three 16 MiB enwik9 windows at 100000000, 500000000 and 900000000 bytes. Transfer uses cut, struc.pgm and DejaVuSansCondensed-Oblique.ttf. Reserved uses uniq, marble2.pgm and LGPL-2.1. Additional uses tr, bricks2.pgm and GFDL-1.3. Last uses comm, canvas2.pgm and DejaVuSerifCondensed.ttf. Final uses expand, marble.pgm and DejaVuSansMono-BoldOblique.ttf. Executables are in /usr/bin, fonts in /usr/share/fonts/truetype/dejavu, licenses in /usr/share/common-licenses and rasters in /usr/share/gimp/3.0/gimpressionist/Paper. Panels used to refine later models are development data for those models.

| Method | Inputs | Scorer seconds | User / system seconds | Maximum KiB |
|---|---:|---:|---:|---:|
| successor | 27 | 31.875 | 20.598 / 0.473 | 94,860 |
| lookup | 30 | 34.070 | 21.877 / 0.649 | 94,868 |
| lookup-streak | 30 | 55.331 | 24.280 / 0.568 | 94,864 |
| extend | 30 | 30.258 | 19.435 / 0.485 | 94,860 |
| calibrated | 33 | 34.809 | 22.482 / 0.563 | 94,872 |
| alphabet | 36 | 64.808 | 20.635 / 0.744 | 94,856 |

These single-run times include process startup and scoring and exclude BWT preparation. Each driver verified the inverse BWT digest and applied a 1 GiB per-process virtual-address limit. Concurrent jobs shared a two-CPU quota. Timing measures the scorer only. The pair predictor uses 65,536 possible sites. The continuation predictor stores a 1 MiB ring and 2 MiB of key-position pairs. The local alphabet uses 64 history bytes, 256 counts and 256 weight lanes.

Build on base 3905024 with the RFC patches. Use libsais from RFC 0101, Rust 1.85.0, Linux 6.18.57, Xeon Platinum 8573C, and Python 3.12.14. Replace METHOD with successor, lookup, lookup-streak, extend, calibrated or alphabet. For enwik9 add --offset OFFSET --bytes 16777216.

```sh
rustc --edition 2024 --cfg disagreement_probe -C opt-level=3 -C strip=symbols benchmarks/runners/block_run_model.rs -o probe
taskset -c 2 python3 benchmarks/runners/disagreement_probe.py ./libsais.so ./probe --rank-probe METHOD INPUT
```

[All input digests, per-file scores and resources](../../benchmarks/reports/raw/2026-12-05-local-alphabet-probes.tsv) · [Artifact experiments](2026-12-05-local-alphabet.md)
