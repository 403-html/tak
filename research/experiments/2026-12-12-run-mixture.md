# Conditional run mixtures and automatic raster selection

These are preliminary development results. Treat all single runs as non-publishable screens. Every row covers a complete physical artifact with byte-for-byte restoration. The paired comparisons use identical input digests.

## 1. Calgary

Each trial covers 18 independent files. XGC1 is historical. AUTO includes prefix inspection and one encode per file. The two wider profiles differ from their smaller counterparts only in the four-byte identifier on every Calgary file.

| Trial | Bytes | Encode s | MB/s | Decode + cmp s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|---:|
| XGC1 | 807,224 | 5.445 | 0.597 | 5.337 | 0.609 | 16,168 / 16,008 |
| LMJ1 | 799,228 | 3.333 | 0.976 | 3.476 | 0.935 | 18,116 / 17,984 |
| LMP1 | 799,292 | 3.287 | 0.989 | 3.447 | 0.943 | 18,112 / 17,984 |
| LMJ2 | 799,228 | 3.014 | 1.079 | 3.150 | 1.032 | 18,256 / 18,128 |
| LMP2 | 799,292 | 6.387 | 0.509 | 5.926 | 0.549 | 18,256 / 18,120 |
| RBC1 | 1,874,696 | 3.166 | 1.027 | 3.041 | 1.069 | 14,364 / 14,364 |
| AUTO | 777,592 | 7.392 | 0.440 | 6.795 | 0.479 | 18,256 / 18,128 |

The three-candidate minimum from LMJ1, LMP1 and RBC1 was 777,579 bytes. It saved 19,610 over the previous portfolio. The only change from AUTO in size was 13 bytes on geo. LMP1 won there. Trying the three candidates cost 9.786 encode seconds in total. Selected streams took 3.349 s to encode and 3.633 s to decode with comparison. Their peak RSS was 18,116 / 17,984 KiB. No filename or manifest is needed for decoding.

## 2. Run mixture

[RFC 0157](../../docs/rfcs/0157-run-mixing.md) learns a correction to the final XGC1 probability using recent run geometry, gaps and symbol counts. LMP1 uses the same inputs with the product projection. The comparison isolates the value of retaining dependence between alphabet reliability and memory length. It cannot establish an advantage over all classical filters.

### Windows

| Trial | Bytes | Encode s | MB/s | Decode + cmp s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|---:|
| XGC1 | 8,142,069 | 47.728 | 1.055 | 49.792 | 1.011 | 92,728 / 93,724 |
| LMJ1 | 8,051,859 | 22.619 | 2.225 | 23.827 | 2.112 | 92,752 / 93,728 |
| LMP1 | 8,052,358 | 22.703 | 2.217 | 23.574 | 2.135 | 92,752 / 93,728 |

### Transfer

| Trial | Bytes | Encode s | MB/s | Decode + cmp s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|---:|
| XGC1 | 633,446 | 3.616 | 3.703 | 3.291 | 4.068 | 61,336 / 62,228 |
| LMJ1 | 623,363 | 2.534 | 5.284 | 2.594 | 5.162 | 61,372 / 62,236 |
| LMP1 | 623,413 | 2.554 | 5.242 | 2.576 | 5.198 | 61,340 / 62,232 |

### Reserved

| Trial | Bytes | Encode s | MB/s | Decode + cmp s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|---:|
| XGC1 | 304,502 | 1.739 | 0.457 | 1.740 | 0.457 | 16,956 / 16,644 |
| LMJ1 | 299,605 | 1.253 | 0.634 | 1.204 | 0.660 | 18,880 / 18,888 |
| LMP1 | 299,603 | 1.219 | 0.652 | 1.206 | 0.659 | 18,880 / 18,752 |

### Binary and XML check

| Trial | Bytes | Encode s | MB/s | Decode + cmp s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|---:|
| XGC1 | 384,610 | 0.977 | 1.385 | 0.960 | 1.409 | 17,196 / 17,092 |
| LMJ1 | 379,019 | 1.317 | 1.028 | 1.334 | 1.014 | 19,392 / 19,264 |
| LMP1 | 379,017 | 1.453 | 0.931 | 1.353 | 1.000 | 19,392 / 19,264 |
| LMJ2 | 379,019 | 1.755 | 0.771 | 1.614 | 0.838 | 19,536 / 19,316 |
| LMP2 | 379,017 | 2.827 | 0.478 | 2.948 | 0.459 | 19,536 / 19,408 |
| AUTO | 379,019 | 3.140 | 0.431 | 3.034 | 0.446 | 19,536 / 19,400 |

The joint model saved 64 bytes on Calgary, 499 on the three windows and 50 on Transfer relative to LMP1. It cost two bytes on Reserved and two on the binary and XML pair. These effects are small and mixed.

### Development variants

| Trial | Bytes | Encode s | MB/s | Decode + cmp s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|---:|
| a | 800,663 | 3.004 | 1.082 | 3.001 | 1.084 | 18,128 / 18,120 |
| b | 799,228 | 3.145 | 1.034 | 3.311 | 0.982 | 18,128 / 18,000 |
| c | 799,828 | 3.873 | 0.839 | 3.605 | 0.902 | 18,240 / 18,076 |
| d | 803,997 | 3.708 | 0.877 | 3.640 | 0.893 | 18,236 / 18,184 |

All four development builds used the provisional LMJ1 label locally. Only b defines the retained identifier. Trial a split the 32 weight rows by geometry and divided updates by 8192. Trial b pooled geometry and used 16384. Trial c appended eight keys to b and used 32768. In RFC 0157 notation the extra keys were gap, l, h mod 64, 256(h mod 512)+f, 65536f+256o+third, old, 16gap+g and 16(h mod 4096)+gap. Third is the third move-to-front byte. Trial d changed c to 65536 and replaced opposite counts above 16 by eight plus half the count rounded down. Neither expansion beat b. The development file also records a baseline on book1, obj2 and three 4 MiB prefixes of the windows. No alternative was measured on that subset.

## 3. Row contexts

[RFC 0158](../../docs/rfcs/0158-row-contexts.md) infers spacing and codes bits directly. The stride costs two bytes per block in addition to normal framing. The table includes that cost and the time to find the spacing. The [RFC 0054 comparison](2026-11-30-raster-column-scan.md) used 34,966, 28,641 and 43,643 bytes respectively. The two libtiff rasters were already known to the project.

| Trial | Bytes | Encode s | MB/s | Decode + cmp s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|---:|
| pic | 23,088 | 0.273 | 1.879 | 0.285 | 1.799 | 13,088 / 13,112 |
| fax2d.bin | 19,719 | 0.151 | 1.546 | 0.151 | 1.549 | 11,776 / 11,816 |
| g3test.bin | 28,065 | 0.155 | 1.534 | 0.150 | 1.588 | 11,796 / 11,828 |

## 4. One-pass selection

[RFC 0160](../../docs/rfcs/0160-bounded-dispatch.md) reads at most 512 KiB. It chose RBC1 only for pic and both fax files. It chose LMJ2 for enwik9, the remaining Calgary files and the transfer files. The dispatch file records isolated inspection wall time and cumulative Python process peak RSS. Full enwik9 includes separate timings for AUTO and its selected codec. The AUTO rows on smaller inputs include inspection.

| Trial | Bytes | Encode s | MB/s | Decode + cmp s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|---:|
| LMJ2 | 13,867 | 0.349 | 0.110 | 0.361 | 0.107 | 17,596 / 17,476 |
| AUTO | 13,867 | 0.343 | 0.112 | 0.329 | 0.117 | 17,616 / 17,544 |

On the fresh addr2line, Artistic and CSV panel, the complete hashes matched. This panel did not include a new positive raster case.

## 5. Full enwik9

| Trial | Bytes | Encode s | MB/s | Decode + cmp s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|---:|
| XGC1 | 181,121,937 | 782.592 | 1.278 | 357.477 | 2.797 | 711,396 / 692,684 |
| LMJ1 | 179,397,064 | 1011.266 | 0.989 | 1158.211 | 0.863 | 710,948 / 692,504 |
| LMJ2 | 175,380,010 | 589.356 | 1.697 | 496.229 | 2.015 | 987,340 / 989,296 |
| LMP2 | 175,385,348 | 1190.181 | 0.840 | 880.626 | 1.136 | 987,336 / 989,404 |
| AUTO | 175,380,010 | 521.395 | 1.918 | 485.758 | 2.059 | 987,416 / 989,296 |

[RFC 0159](../../docs/rfcs/0159-sort-extent.md) compares five 200,000,000-byte blocks with the eight blocks used by LMJ1. The mixture at the original extent saved 1,724,873 bytes against XGC1. Changing only the maximum block size saved 4,017,054 more. LMJ2 used 5,338 fewer bytes than LMP2. Only this last difference isolates joint retention at the larger extent. Each wide stream includes a 12-byte header and five 16-byte block headers. The decoder derives all model state from the prefix. Full-file timings overlap on a shared host. XGC1 is historical.

AUTO used the same bounded selection policy on both datasets and passed both strict thresholds. The full enwik9 artifact hash matched direct LMJ2. AUTO used 3,448,747 fewer bytes on enwik9 and 4,539 fewer bytes on Calgary than PPMd. PPMd timings exclude byte comparison. TAK timings include it. Do not infer a speed advantage from these shared-host trials.

The [checkpoint measurements](../../benchmarks/reports/2026-12-03-general-purpose-checkpoints.md) charge physical artifacts and exclude executables. LMJ2 beats 7-Zip PPMd by 3,448,747 bytes on enwik9. The portfolio beats it by 4,552 on Calgary. The next checkpoint, bzip3, is 25,212 bytes larger on Calgary. Beating it on enwik9 requires saving another 5,389,290 bytes. M3 needs another 45,380,011 bytes.

## 6. Repeated Calgary trials

Run the profiles serially on CPU 0 with a warm-up (round zero) and five measured rounds. Rotate the first profile in each round. Divide 3.251493 MB by median summed wall time. Report the largest measured child peak for each operation. Each file uses a fresh process. Times include I/O, startup, and byte comparison on decode. All hashes matched across repetitions.

| Profile | Bytes | Encode s | MB/s | Decode + cmp s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|---:|
| XGC1 | 807,224 | 2.157 | 1.507 | 2.096 | 1.551 | 16,208 / 16,080 |
| LMJ2 | 799,228 | 2.982 | 1.090 | 2.887 | 1.126 | 18,256 / 18,128 |
| LMP2 | 799,292 | 2.942 | 1.105 | 2.885 | 1.127 | 18,256 / 18,128 |
| AUTO | 777,592 | 3.173 | 1.025 | 2.980 | 1.091 | 18,256 / 18,128 |

![Calgary size versus speed and decoder peak memory](../../benchmarks/reports/2026-12-12-run-mixture-pareto.png)

Dotted lines join nondominated measurements.

AUTO reduced median Calgary decode throughput from the historical profile’s 1.551 MB/s in this replay to 1.091 MB/s. The size gain carries a practical speed cost. On enwik9, the AUTO process peaked at 989,296 KiB during decode. This leaves 59,280 KiB below the 1 GiB limit and exceeds the aspirational decimal 1 GB target.

## 7. Reproduction and limits

Use [PR 87](https://github.com/403-html/tak/pull/87) revisions d3ded9c5 for RFCs 0157 and 0158, a237664d for RFC 0159 and c27e0827 for dispatch. Use Linux 6.18.64, AMD EPYC 9V74, a two-CPU quota and an 8 GiB cgroup. Each operation used one CPU and a 1 GiB virtual-address limit per process. Use Rust 1.85.0, Python 3.12.14 and the RFC 0135 libsais build. The stripped standalone executables measured 481,760 bytes for the initial mixture and 489,952 bytes with row and wide support. The shared library measured 169,744 bytes. These sizes are outside the artifact totals.

~~~sh
rustc --edition 2024 -C opt-level=3 -C strip=symbols benchmarks/runners/block_run_model.rs -o model
ulimit -v 1048576
taskset -c 0 python3 benchmarks/runners/block_runs.py encode ./libsais.so ./model INPUT ARTIFACT PROFILE
taskset -c 0 python3 benchmarks/runners/block_runs.py decode ./libsais.so ./model ARTIFACT RESTORED BYTES
cmp RESTORED INPUT
~~~

Use unique output paths in tmpfs. Set PROFILE to the recorded method or AUTO. Time encode and decode with cmp separately using monotonic wall time and wait4 user time, system time and maximum child RSS. CPU utilization is 100 times summed user and system seconds divided by wall seconds. The one-thread trials used CPU 0 or 1. The AUTO full run used CPU 1 and finished before the serial Calgary repetitions. The dispatch-only check used CPU 1. The 1 GiB address limit applies separately to the orchestrator and children. The wide workspace leaves little headroom and the full runs do not establish production speed or a decimal 1 GB bound.

Follow the [earlier report](2026-12-12-joint-stream.md) for Calgary, enwik9, 16 MiB windows at 100, 500 and 900 million bytes, Transfer and Reserved. Hold uses /usr/bin/g++ and the previously used /usr/share/gdal/nitf_spec.xml. NewPanel uses the three RFC 0160 paths. Obtain libtiff pics-3.8.0 and run convert FILE.tif -depth 1 gray:FILE.bin for fax2d and g3test. Check input digests before comparison.

Verification covered 20 boundary artifacts and 96 rejections, including checksum changes, truncation, invalid methods, invalid spacing, invalid row markers, trailing bytes and excess output. Both pairs of sort extents matched on all 20 small inputs after replacing only the magic. The numerical mixer trace uses an independent integer calculation. There is no independent implementation of these research decoders.

Next, test whether a smaller sort workspace preserves the full suffix order. Evaluate unseen images with different packing and widths before relying on the dispatcher outside this test set.

[Development](../../benchmarks/reports/raw/2026-12-12-run-mixture-development.tsv) · [All screens](../../benchmarks/reports/raw/2026-12-12-run-mixture-screen.tsv) · [Isolated inspection](../../benchmarks/reports/raw/2026-12-12-run-mixture-dispatch.tsv) · [Selected streams](../../benchmarks/reports/raw/2026-12-12-run-mixture-selection.tsv) · [Full enwik9](../../benchmarks/reports/raw/2026-12-12-run-mixture-enwik9.tsv) · [Repetitions](../../benchmarks/reports/raw/2026-12-12-run-mixture-repetitions.tsv)
