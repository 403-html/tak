# Joint prediction of local alphabet reliability and memory length

The model chooses how much to trust the recent alphabet and how far back to look. A four-cell table retains their dependence. The projected control uses the same observations and reconstructs the table from its two marginals after each rank. Sharing a single table lets evidence carry over when the front byte changes. The successor experiment also learns how much to trust the distribution of symbols that followed the current byte in the last 256 transitions.

XGC1 and XGS1 extend the successor history to 4096 transitions while keeping both local alphabets fixed. The immediate update in XGC1 competes with the smoothed update in XGS1.

These development results are preliminary. All single runs are screening data unsuitable for published speed comparisons. Each operation used one thread.

## Common screens

Each size is the sum of complete artifacts. The window column covers three 16 MiB slices. The remaining columns follow the panel names in the raw rows.

| Profile | Calgary | Windows | Transfer | Reserved | Fresh | Untouched |
|---|---:|---:|---:|---:|---:|---:|
| ELS1 | 815,274 | 8,214,054 | 643,808 | 309,596 | 760,424 | 436,199 |
| JAP1 | 815,271 | 8,214,004 | 643,806 | 309,595 | 760,420 | 436,198 |
| JAC1 | 815,099 | 8,212,682 | 643,600 | 309,510 | 760,298 | 436,170 |
| PJP1 | 812,151 | 8,186,343 | 640,833 | 308,041 | 756,878 | 434,756 |
| PJC1 | 811,908 | 8,184,890 | 640,622 | 307,942 | 756,728 | 434,684 |
| SGS1 | 810,328 | 8,168,588 | 636,963 | 306,405 | 755,321 | 431,717 |
| SGC1 | 810,163 | 8,167,141 | 636,738 | 306,302 | 755,140 | 431,408 |
| XGS1 | 808,061 | 8,147,459 | 633,779 | 304,671 | 750,354 | 430,134 |
| XGC1 | 807,224 | 8,142,069 | 633,446 | 304,502 | 750,224 | 429,991 |

| Profile | Encode s | MB/s | Decode + cmp s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|
| ELS1 | 52.747 | 1.350 | 51.751 | 1.376 | 92,732 / 93,708 |
| JAP1 | 19.102 | 3.728 | 17.797 | 4.001 | 92,720 / 93,752 |
| JAC1 | 19.239 | 3.701 | 17.872 | 3.985 | 92,732 / 93,712 |
| PJP1 | 46.294 | 1.538 | 46.313 | 1.538 | 92,716 / 93,772 |
| PJC1 | 43.056 | 1.654 | 38.714 | 1.839 | 92,736 / 93,720 |
| SGS1 | 65.180 | 1.093 | 61.007 | 1.167 | 92,752 / 93,720 |
| SGC1 | 72.391 | 0.984 | 64.801 | 1.099 | 92,744 / 93,724 |
| XGS1 | 66.750 | 1.067 | 66.657 | 1.068 | 92,720 / 93,720 |
| XGC1 | 66.236 | 1.075 | 67.119 | 1.061 | 92,728 / 93,724 |

## Additional transfer checks

| Panel | Profile | Bytes | Encode s | MB/s | Decode + cmp s | MB/s | Peak KiB encode / decode |
|---|---|---:|---:|---:|---:|---:|---:|
| new | JAC1 | 56,105 | 0.708 | 0.403 | 0.559 | 0.510 | 15,508 / 15,528 |
| new | PJP1 | 55,877 | 0.599 | 0.476 | 0.523 | 0.546 | 15,668 / 15,668 |
| new | PJC1 | 55,857 | 0.354 | 0.806 | 0.328 | 0.870 | 15,520 / 15,520 |
| new | SGS1 | 55,650 | 0.581 | 0.491 | 0.513 | 0.556 | 15,636 / 15,644 |
| new | SGC1 | 55,614 | 0.564 | 0.506 | 0.486 | 0.587 | 15,644 / 15,780 |
| new | XGS1 | 55,442 | 0.535 | 0.533 | 0.565 | 0.505 | 15,784 / 15,792 |
| new | XGC1 | 55,407 | 0.591 | 0.482 | 0.488 | 0.584 | 15,644 / 15,652 |
| confirm | PJC1 | 307,720 | 2.938 | 0.273 | 2.526 | 0.317 | 16,816 / 16,536 |
| confirm | SGS1 | 306,914 | 2.139 | 0.375 | 1.931 | 0.415 | 16,804 / 16,828 |
| confirm | SGC1 | 306,757 | 1.927 | 0.416 | 1.892 | 0.424 | 16,944 / 16,644 |
| confirm | XGS1 | 305,083 | 2.396 | 0.335 | 2.016 | 0.398 | 16,796 / 16,648 |
| confirm | XGC1 | 304,953 | 2.174 | 0.369 | 1.941 | 0.413 | 16,804 / 16,668 |
| structured | PJC1 | 2,066,249 | 18.727 | 0.656 | 16.161 | 0.760 | 56,400 / 57,864 |
| structured | SGS1 | 2,046,558 | 12.352 | 0.994 | 11.745 | 1.045 | 56,448 / 57,808 |
| structured | SGC1 | 2,044,897 | 12.094 | 1.015 | 11.313 | 1.085 | 56,436 / 57,852 |
| structured | XGS1 | 2,013,449 | 11.242 | 1.092 | 10.520 | 1.167 | 56,432 / 57,804 |
| structured | XGC1 | 2,011,436 | 11.591 | 1.059 | 10.851 | 1.131 | 56,512 / 57,804 |
| prospective | SGC1 | 237,229 | 2.118 | 0.882 | 1.729 | 1.080 | 19,764 / 20,532 |
| prospective | XGS1 | 235,724 | 1.826 | 1.023 | 1.502 | 1.244 | 19,752 / 20,528 |
| prospective | XGC1 | 235,633 | 1.885 | 0.991 | 1.570 | 1.190 | 19,764 / 20,532 |

SGC1 saved 19,781 bytes on the SQLite database, 42 bytes on ISO JSON and 1,529 bytes on the collaboration graph compared with PJC1. These three inputs had been used in earlier experiments.

Extending the history from SGC1 to XGC1 saved another 33,225 bytes on SQLite and 270 on ISO JSON. It cost 34 bytes on the collaboration graph. On the prospective linker and schema pair, the total fell from 237,229 to 235,633 bytes. The linker accounts for 1,594 of the 1,596 bytes saved.

## Calgary portfolio

Adding the eight profiles reduced the existing per-file minimum by 6,729 bytes to 797,189. Trying the eight new candidates cost 38.587 summed wall seconds. Selected encodes took 6.434 s and verified decodes 5.321 s. Peak RSS was 103,684 / 38,156 KiB. Earlier selections retain historical timings.

Using only XGC1 across all 18 files gave 807,224 bytes in 5.445 s of encoding and 5.337 s of decoding with verification. Peak RSS was 16,168 / 16,008 KiB. This isolates a single profile from the cost and benefit of per-file selection.

## Full enwik9

| Profile | Bytes | Encode s | MB/s | Decode + compare s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|---:|
| ELS1 | 182,505,693 | 367.093 | 2.724 | 273.190 | 3.660 | 711,728 / 692,772 |
| JAP1 | 182,504,431 | 784.765 | 1.274 | 577.879 | 1.730 | 711,692 / 692,788 |
| JAC1 | 182,483,911 | 615.731 | 1.624 | 608.371 | 1.644 | 711,696 / 692,812 |
| PJP1 | 182,032,980 | 798.648 | 1.252 | 493.108 | 2.028 | 711,624 / 692,732 |
| PJC1 | 182,010,864 | 729.172 | 1.371 | 450.106 | 2.222 | 711,608 / 692,696 |
| SGS1 | 181,710,240 | 714.579 | 1.399 | 649.995 | 1.538 | 711,512 / 692,764 |
| SGC1 | 181,705,407 | 569.695 | 1.755 | 640.704 | 1.561 | 711,540 / 692,756 |
| XGS1 | 181,170,373 | 782.016 | 1.279 | 423.234 | 2.363 | 711,384 / 692,560 |
| XGC1 | 181,121,937 | 782.592 | 1.278 | 357.477 | 2.797 | 711,396 / 692,684 |

JAC1 saved 20,520 bytes relative to its matched product projection JAP1. PJC1 saved 22,116 bytes relative to the pooled projection PJP1. Pooling the joint table saved 473,047 bytes compared with JAC1. This change reduced table storage from 8,192 to 32 bytes. A four-cell Bayesian filter also implements this calculation directly.

SGC1 saved 305,457 bytes against PJC1 and 4,833 bytes against SGS1, which uses the same evidence with a slower update. The successor count array costs 131,072 bytes per block in memory. All model state derives from the prefix. All sizes include identifiers, headers, checksum fields and entropy-coded data. No external dictionary is required.

XGC1 saved 583,470 bytes relative to the 256-transition chain. Its difference against the matched 4096-transition smoothed control was 48,436 bytes in its favor. The two profiles add 7,680 bytes for the larger transition ring.

The best result saved 1,383,756 bytes against ELS1. Strictly beating 7-Zip PPMd on both corpora requires another 2,293,181 bytes on enwik9 and 15,059 bytes on Calgary. M3 requires another 51,121,938 enwik9 bytes.

## Repeated performance

The full-file runs overlapped on a shared host. ELS1 is historical. Single-run wall times above include scheduling delays. For a separate serial check, rotate the profile order on gprof and nitf_spec.xml. Use one warm-up and five measured rounds. Rates divide original MB by median summed wall time. Peak RSS is the largest process peak across measured rounds. Small-file startup costs limit generalization.

| Profile | Bytes | Encode MB/s | Decode + cmp MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|
| ELS1 | 56,112 | 1.844 | 1.839 | 15,660 / 15,660 |
| JAP1 | 56,110 | 1.823 | 1.829 | 15,524 / 15,664 |
| JAC1 | 56,105 | 1.629 | 1.466 | 15,664 / 15,524 |
| PJP1 | 55,877 | 1.759 | 1.807 | 15,660 / 15,664 |
| PJC1 | 55,857 | 1.826 | 1.847 | 15,656 / 15,656 |
| SGS1 | 55,650 | 1.688 | 1.723 | 15,688 / 15,784 |
| SGC1 | 55,614 | 1.656 | 1.705 | 15,792 / 15,644 |
| XGS1 | 55,442 | 1.498 | 1.525 | 15,784 / 15,792 |
| XGC1 | 55,407 | 1.450 | 1.520 | 15,792 / 15,792 |

![Complete size relative to speed and decoder peak memory](../../benchmarks/reports/2026-12-12-joint-stream-pareto.png)

Dotted lines join nondominated observations.

[Concurrent repetitions](../../benchmarks/reports/raw/2026-12-12-joint-stream-concurrent.tsv) cover the first seven profiles during the longer-history trials. Their artifact hashes match the serial runs. The plot excludes their timings. Both repetition files use zero-based positions and round 0 for warm-up.

## Interpretation and next test

The matched product controls isolate a benefit from retaining dependence in the first two experiments. The 22,116-byte difference applies to PJC1. Its magnitude with the longer successor history remains unknown. Compare XGC1 with the same history and gate but project the four cells onto their marginals after each active rank. Include new binary and structured files before attributing the final gain to the joint state.

On the repeated pair, XGC1 reduced size by 705 bytes against ELS1. Median decode throughput fell from 1.839 to 1.520 MB/s. Test whether caching the successor counts in rank order preserves every encoded byte and recovers speed before promoting this research profile.

## Reproduction

[PR 86](https://github.com/403-html/tak/pull/86) contains the four standalone model revisions. Use ac4e4ea6 for RFC 0147, 727a50b0 for RFC 0149, c4d7632f for RFC 0154 and 987a94d5 for RFC 0156 and the serial runs. The historical ELS1 rows come from the [alphabet trust experiment](2026-12-11-alphabet-trust.md).

Use the Rust 1.85.0 standalone model with edition 2024, opt-level 3 and stripped symbols. The RFC 0147 runner measured 465,376 bytes. RFCs 0149, 0154 and 0156 used 469,472-byte runners. Use Python 3.12 and the RFC 0135 libsais build (169,744 bytes). Executables are outside stream sizes. The host used Linux 6.18.64, AMD EPYC 9V74, a two-CPU quota and an 8 GiB cgroup. Pin each operation to one CPU with a 1 GiB virtual-address limit per process. Use tmpfs scratch space. Record monotonic wall time and wait4 CPU time and maximum child RSS around each encode and around each decode plus cmp. The following commands take the paths, input byte count and profile as arguments.

```sh
rustc --edition 2024 -C opt-level=3 -C strip=symbols benchmarks/runners/block_run_model.rs -o model
ulimit -v 1048576
taskset -c 0 python3 benchmarks/runners/block_runs.py encode ./libsais.so ./model INPUT ARTIFACT PROFILE
taskset -c 0 python3 benchmarks/runners/block_runs.py decode ./libsais.so ./model ARTIFACT RESTORED BYTES
cmp INPUT RESTORED
```

Use all 18 Calgary members. Windows start at offsets 100, 500 and 900 million in enwik9. Transfer, Reserved, Fresh and Untouched correspond to the five system files, readelf and MPL, ar/library/JSON and strip/mime/font panels in the [previous report](2026-12-11-alphabet-trust.md). New adds /usr/bin/gprof and /usr/share/gdal/nitf_spec.xml. Confirm uses /usr/bin/as and /usr/share/gdal/gml_registry.xml. Structured follows RFC 0136. Only the initial evaluation of a reserved panel is prospective. All profiles passed byte comparisons. Additional checks verified 32 boundary artifacts and rejected 144 malformed or over-limit attempts.

The offline probes use the same Rust build flags plus --cfg disagreement_probe. Invoke benchmarks/runners/disagreement_probe.py LIBRARY PROBE INPUT with the selector in each RFC. Use --offset and --bytes 16777216 for window scores. The earlier uniform scores serve as matched controls. Recorded probe times cover scoring after transform verification. The prospective panel used /usr/bin/ld.bfd and /usr/share/gdal/gdalmdiminfo_output.schema.json. Binary64 score differences are diagnostic.

[Common screens](../../benchmarks/reports/raw/2026-12-12-joint-stream-screen.tsv) · [Additional transfer](../../benchmarks/reports/raw/2026-12-12-joint-stream-transfer.tsv) · [Full enwik9](../../benchmarks/reports/raw/2026-12-12-joint-stream-enwik9.tsv) · [Portfolio selection](../../benchmarks/reports/raw/2026-12-12-joint-stream-selection.tsv) · [Repeated runs](../../benchmarks/reports/raw/2026-12-12-joint-stream-repetitions.tsv)
