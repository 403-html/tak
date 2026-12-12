# Larger suffix neighborhoods with compact inverse sorting

This experiment tests whether wider sorting improves complete file sizes while keeping each process below 1 GiB. All development results are preliminary. Single runs are screens. Do not use them for publishable speed comparisons.

## 1. Transform check

[RFC 0161](../../docs/rfcs/0161-compact-inverse.md) sorts suffixes in batches. The decoder represents each sorted symbol as two digits. It first finds the high digit and its occurrence number. It then uses that occurrence number to find the low digit among symbols with the same high digit. Each lookup counts matching digits in at most ten machine words after reading a checkpoint. Only the decoder uses this index. It derives it from the sorted bytes.

The scheme uses 144 bytes per 160 digits at each of two levels, plus page rounding. The index needs about 900 million bytes for a full 500 MB block. The encoder holds the source and up to 120 million four-byte offsets. The scratch files are additional storage. A 1 GiB per-process cap does not bound total system memory, especially on tmpfs.

The primary indices and every sorted byte matched libsais on 18 Calgary members and five synthetic inputs. The inverse restored each input. For the other inputs use Python random.Random(161).randbytes(100003), 4096 zero bytes, 3000 copies of ASCII abc, 231 copies of hexadecimal 00ff and one ASCII a. The transform-only rows record direct subprocess wall time and peak RSS. The parent had already loaded the comparison library and reference arrays. Inherited pages can dominate the smallest RSS readings.

## 2. Transfer and selection

[RFC 0162](../../docs/rfcs/0162-wide-neighborhoods.md) keeps the RFC 0160 raster detector. AUTO3 chooses LMJ3 for large non-raster files. PROD3 uses the same policy with the product projection. Both select the earlier small-file methods below the threshold. Neither tries multiple encodes. Timing includes prefix inspection.

| Trial | Bytes | Encode s | MB/s | Decode + cmp s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|---:|
| Calgary AUTO3 | 777,592 | 3.200 | 1.016 | 3.045 | 1.068 | 18,240 / 18,120 |
| Calgary PROD3 | 777,655 | 3.103 | 1.048 | 3.032 | 1.072 | 18,224 / 18,096 |
| Fax AUTO3 | 70,872 | 0.589 | 1.673 | 0.597 | 1.651 | 13,584 / 13,088 |
| Fax PROD3 | 70,872 | 0.672 | 1.467 | 0.600 | 1.643 | 13,584 / 13,088 |
| NewPanel AUTO3 | 13,867 | 0.161 | 0.240 | 0.162 | 0.238 | 17,608 / 17,608 |
| NewPanel PROD3 | 13,869 | 0.179 | 0.215 | 0.170 | 0.227 | 17,596 / 17,436 |
| Extra LMJ3 | 8,316 | 0.110 | 0.275 | 0.105 | 0.287 | 17,580 / 17,596 |
| Extra LMP3 | 8,315 | 0.102 | 0.296 | 0.109 | 0.277 | 17,600 / 17,584 |

AUTO3 reproduced the earlier AUTO hashes for all 24 small inputs. Fax includes Calgary pic again and two libtiff files. NewPanel uses addr2line, Artistic and the GDAL CSV from RFC 0160. These inputs were previously seen. Extra forces both new methods on /usr/bin/c++filt and /usr/share/common-licenses/CC0-1.0. Their outputs restored exactly. The joint method cost one extra byte on the executable and tied on the license. The small files test correctness and selection. None measures the benefit of larger blocks.

## 3. Full enwik9

| Trial | Bytes | Encode s | MB/s | Decode + cmp s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|---:|
| LMP2 | 175,385,348 | 1190.181 | 0.840 | 880.626 | 1.136 | 987,336 / 989,404 |
| AUTO | 175,380,010 | 521.395 | 1.918 | 485.758 | 2.059 | 987,416 / 989,296 |
| AUTO3 | 168,732,554 | 805.359 | 1.242 | 849.309 | 1.177 | 958,500 / 880,928 |
| PROD3 | 168,737,036 | 796.380 | 1.256 | 870.105 | 1.149 | 958,496 / 880,804 |

AUTO3 used 168,732,554 bytes in two sorted blocks with four entropy pieces per block. The artifact includes 60 bytes of framing (12 file, 16 block and 32 piece bytes). The CRC, primary indices, lengths and method are in these bytes. No external dictionary or index is required.

AUTO3 saved 6,647,456 bytes over AUTO. This measures the combined effect of wider sorting and more frequent probability resets. LMJ3 used 4,482 fewer bytes than the matched product control. Only the latter comparison isolates joint-state retention. The two new full runs overlapped on a shared machine. Earlier runs are historical. The single samples include scheduling and process overhead.

## 4. Checkpoints

The same AUTO3 policy beat [bzip3](../../benchmarks/reports/2026-12-03-general-purpose-checkpoints.md) by 25,199 bytes on Calgary and 1,258,167 on enwik9. Both sides include one physical artifact per file and exclude executables. The bzip3 decoder timing excludes byte comparison. TAK includes it. The previous best-of-three Calgary total of 777,579 bytes remains a separate portfolio result. No trial selection was needed for M2b.

The next checkpoint is lrzip with ZPAQ. AUTO3 needs 47,267 fewer Calgary bytes for a strict win on both. It is already 957,630 bytes below lrzip with ZPAQ on enwik9. M3 requires another 38,732,555 enwik9 bytes.

## 5. Repeated transfer trials

Force the method on /usr/bin/ld.bfd and /usr/share/gdal/gdalmdiminfo_output.schema.json. Each file fits in one entropy piece. The experiment measures transform overhead at small sizes. Run one serial warm-up (round zero) and five measured rounds. Rotate the first profile. Report median summed wall times, throughput from original bytes divided by those times and maximum observed process RSS across measured rounds.

| Profile | Bytes | Encode s | MB/s | Decode + cmp s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|---:|
| LMJ2 | 231,787 | 0.897 | 2.083 | 0.838 | 2.229 | 20,040 / 20,580 |
| LMJ3 | 231,779 | 1.530 | 1.221 | 1.089 | 1.715 | 20,040 / 19,868 |
| LMP3 | 231,794 | 1.448 | 1.290 | 0.978 | 1.910 | 20,032 / 19,912 |

![Transfer results](../../benchmarks/reports/2026-12-12-compact-inverse-pareto.png)

Dotted lines join nondominated measurements.

## 6. Reproduction

Use [PR 88](https://github.com/403-html/tak/pull/88) revision f71d7745, Python 3.12.14, Rust 1.85.0, Linux 6.18.64 and AMD EPYC 9V74. The cgroup allowed two CPUs and 8 GiB. Pin each operation to one CPU with a 1 GiB virtual address limit per process. Use fresh output paths on tmpfs. The model executable measured 489,952 bytes. The compact sorter measured 412,128 bytes. The prior 169,744-byte libsais shared library handles earlier methods. Follow the [previous report](2026-12-12-run-mixture.md) for datasets and library build.

~~~sh
rustc --edition 2024 -O -C strip=symbols benchmarks/runners/compact_sort.rs -o sort
rustc --edition 2024 -C opt-level=3 -C strip=symbols benchmarks/runners/block_run_model.rs -o model
ulimit -v 1048576
taskset -c 0 python3 benchmarks/runners/wide_runs.py encode ./libsais.so ./model ./sort INPUT ARTIFACT AUTO3
taskset -c 0 python3 benchmarks/runners/wide_runs.py decode ./libsais.so ./model ./sort ARTIFACT RESTORED BYTES
cmp RESTORED INPUT
~~~

The full runs reused the RFC 0159 model binary (SHA-256 125092de775a224978f66fcb2155ad04ef8ddc9483664beceeb6b5725c6f74ce). A fresh build from the formatted source produced a different executable hash. Both the opt-level 3 and the -O rebuilds reproduced all four complete artifact hashes on Extra. We did not repeat the full-file measurements with the rebuilt model. [Rebuild checks](../../benchmarks/reports/raw/2026-12-12-compact-inverse-rebuild.tsv)

Use the method column in place of AUTO3. PROD3 ran on CPU 1. For the direct transform checks run ./sort sort INPUT SORTED and pass its printed primary index to ./sort inverse SORTED RESTORED PRIMARY. Use monotonic wall time and wait4 maximum child RSS around each command, including cmp in the complete decode. Full artifact rows include CPU time. Divide summed user and system time by elapsed time for utilization. Every decoded file passed cmp. The tests also check malformed lengths, cycles, corruption, trailing data and output limits.

## 7. Limitations

The research encoder rejects a two-byte prefix bucket above 120 million suffix starts. Direct comparisons may be expensive for long repeated strings. The decoder uses bounded page lookups and temporary seekable storage. Neither property establishes production readiness. Next, isolate the cost of the new reset schedule at a fixed sort extent and test an encoder that handles highly repetitive inputs without oversized buckets.

[Transform checks](../../benchmarks/reports/raw/2026-12-12-compact-inverse-transforms.tsv) · [Screens](../../benchmarks/reports/raw/2026-12-12-compact-inverse-screen.tsv) · [Full enwik9](../../benchmarks/reports/raw/2026-12-12-compact-inverse-enwik9.tsv) · [Repetitions](../../benchmarks/reports/raw/2026-12-12-compact-inverse-repetitions.tsv)
