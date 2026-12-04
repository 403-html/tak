# Does the previous error at the same site predict the next decision?

TCH9 uses two recent rare outcomes from the same decision family to select its fine calibration row. Split history keeps the newest family outcome and substitutes the most recent outcome from the same (family, confidence bin, front byte) site for the other bit. Both models use four slots. The split scorer adds 26,624 bytes of site state. The tensor rank, emissions calculation, weight partition and bit sequence follow RFC 0119. The smoothed control receives exactly the same features as its paired tensor chain.

## First screen

Each cell gives a difference in causal log loss divided by eight. Negative favors the first model named. Each input starts with empty state. The final column isolates the effect of changing the history only for run-length magnitude. All sizes in these tables are byte-equivalents of predictive loss.

| Panel | Inputs | Split − recent, chain | Split − recent, smooth | Split chain − split smooth | Run-length magnitude only, chain − recent chain |
|---|---:|---:|---:|---:|---:|
| Calgary | 18 | −55.99 | −80.39 | −371.70 | −116.66 |
| enwik9 windows | 3 | +154.67 | −424.64 | −2,403.40 | −867.94 |
| Mixed | 5 | +57.36 | +41.16 | −330.11 | −53.89 |
| RFC 0122 transfer | 3 | +270.09 | +108.62 | −510.30 | −41.71 |
| RFC 0123 transfer | 3 | −11.63 | −13.68 | −85.91 | −9.96 |
| Additional transfer | 3 | −7.16 | −9.02 | −104.38 | −9.78 |

The same change had opposite effects on the two magnitude decisions. For the three enwik9 windows it cost 1,110.09 byte-equivalents on rank magnitude and saved 867.94 on run-length magnitude. Applying the site feature to every family missed the first gate.

## Frozen follow-up

Choose run-length magnitude from the first screen. Freeze that choice before testing the four inputs below. To score the restricted rule, sum family 2 from split history and families 0, 1 and 3 from recent history within each update type. This sum is exact for the offline model because the observed bits drive the base predictor and each family's calibration state and posterior weights are disjoint.

| Additional input | Restricted chain − TCH9 | Restricted chain − matched smooth |
|---|---:|---:|
| enwik9, 16 MiB at byte 700,000,000 | −312.055 | −1,168.306 |
| DejaVuMathTeXGyre.ttf | −11.333 | −137.916 |
| find executable | −19.389 | −64.611 |
| stone.pgm | +0.010 | −34.025 |

The three gains transferred across distinct inputs. The raster missed the strict gate by 0.082 bits. The measured difference on that file is below one coded bit. Practical archive impact remains open. A future artifact test could predefine a tolerance in physical bytes for small files and require a pooled win across independent file types. Freeze that criterion on new inputs before running it.

## Resources and reproduction

Single-run scorer measurements over all 39 cases follow. Wall time includes process startup and excludes block sorting. Each scorer ran on one pinned CPU under a 1 GiB virtual-address limit. Concurrent runs shared a two-CPU quota. The follow-up overlapped workspace checks. These timings describe the offline scorer only.

| Update and history | Summed wall s | Summed user / system s | Highest peak RSS KiB |
|---|---:|---:|---:|
| Chain, recent | 18.183 | 15.560 / 0.322 | 94,852 |
| Chain, split | 19.182 | 16.310 / 0.414 | 94,856 |
| Smooth, recent | 22.015 | 18.146 / 0.390 | 94,852 |
| Smooth, split | 22.514 | 19.220 / 0.410 | 94,880 |

Build the offline scorer on base 5309018 with the RFC 0124 patch. Use the RFC 0123 libsais build, host and original input manifest. Additional files are /usr/bin/{sort,find}, /usr/share/common-licenses/Apache-2.0, GIMP Paper/{defaultpaper,stone}.pgm and /usr/share/fonts/truetype/dejavu/DejaVuMathTeXGyre.ttf. The fourth enwik9 window uses the same 16 MiB length. Use the offset and input digest in the resource rows. Each wrapper verified the inverse BWT by SHA-256. The original recent-history scores and event counts reproduced for both updates on every shared case. No new bitstream was issued. The verified complete artifacts remain 188,450,414 bytes on enwik9 and 821,146 on Calgary.

```sh
rustc --cfg disagreement_probe --edition 2024 -C opt-level=3 -C strip=symbols benchmarks/runners/block_run_model.rs -o probe
taskset -c 0 python3 benchmarks/runners/disagreement_probe.py ./libsais.so ./probe --calibration-history split INPUT
```

Use recent for the baseline. Add --smooth for the classical arm (CPU 1). For each window add --offset OFFSET --bytes 16777216. Hardware and software were Xeon Platinum 8573C, Linux 6.18.57, Rust 1.85.0 and Python 3.12.14.

[RFC and gate decisions](../../docs/rfcs/0124-site-history.md) · [Per-family loss](../../benchmarks/reports/raw/2026-12-04-site-history-loss.tsv) · [Input hashes and resources](../../benchmarks/reports/raw/2026-12-04-site-history-resources.tsv) · [Original panel definitions](2026-12-04-mixture-history.md)
