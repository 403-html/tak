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

Forward site history saved 117 bytes on Calgary, 867 bytes on the three enwik9 windows and 28 bytes on Debian A against TCH9. Reversing the direction increased the enwik9 window total, closing its full-file trial. Compare RRC1/RRS1 with RLC1/RLS1 to separate reversal from the tensor weight update.

## Full enwik9

| Profile | Stream bytes | Encode seconds | Encode MB/s | Decode + compare seconds | Decode MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|---:|
| TCH9 | 188,450,414 | 790.282 | 1.265 | 506.193 | 1.976 | 713,156 / 693,620 |
| RLC1 | 188,436,246 | 414.958 | 2.410 | 444.574 | 2.249 | 713,160 / 693,628 |
| RLS1 | 188,489,607 | 633.047 | 1.580 | 784.014 | 1.275 | 713,168 / 693,648 |
| ALC1 | 184,331,563 | 405.172 | 2.468 | 316.032 | 3.164 | 712,164 / 693,052 |
| ALS1 | 184,361,920 | 699.774 | 1.429 | 321.069 | 3.115 | 712,164 / 693,056 |

ALC1 saved 4,118,851 bytes against the previous record. With the local alphabet held fixed, the rank-two base saved 30,357 bytes against the matched smoothed base. With the rank-two base held fixed, adding the local alphabet saved 4,104,683 bytes. The local update uses the smoothing rule selected in RFC 0130. These are different controlled comparisons. Attempting both RFC 0131 encoders used 1,104.945 summed wall seconds. Each standalone profile makes one encoding pass. Timings are descriptive single runs on a shared host.

## Calgary selection

Trying the six new candidates added 43.823 summed encode seconds. Keeping the smallest verified complete stream for each member yielded 809,309 bytes, saving 11,837 against the previous selection. Selected passes took 12.484 s to encode and 10.258 s to decode, with peaks of 126,328 / 48,672 KiB. Historical decoder times for surviving RFC 0054 selections exclude comparison. A strict win over 7-Zip PPMd requires another 27,179 bytes on Calgary and 5,502,807 bytes on enwik9. M3 requires another 54,331,564 enwik9 bytes.


## Frozen structured workloads

The four profiles also ran unchanged on a SQLite database, JSON and a collaboration graph. These inputs were reserved after the physical screen. All 12 archives restored exactly.

| Profile | SQLite bytes | JSON bytes | Graph bytes | Encode MB/s | Decode + compare MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|---:|
| RLC1 | 1,319,010 | 42,513 | 764,268 | 0.604 | 0.616 | 56,280 / 57,700 |
| RLS1 | 1,319,940 | 42,536 | 764,657 | 0.716 | 0.676 | 56,276 / 57,700 |
| ALC1 | 1,310,246 | 41,981 | 740,330 | 1.107 | 1.155 | 56,276 / 57,700 |
| ALS1 | 1,311,087 | 42,002 | 740,468 | 1.140 | 1.269 | 56,344 / 57,700 |

Use /usr/share/proj/proj.db, /usr/share/iso-codes/json/iso_3166-2.json and the uncompressed ca-CondMat.txt. This run used proj-data 9.6.0-1 and iso-codes 4.18.0-1. File hashes identify the exact inputs. This panel is a single-run portability check across data types. [Raw measurements](../../benchmarks/reports/raw/2026-12-05-local-alphabet-structured.tsv) · [Graph source](https://snap.stanford.edu/data/ca-CondMat.html)

## Common screening workload resources

All seven profiles cover the same initial 24 streams. Times are summed single-pass seconds, with one thread per codec. Throughput divides total uncompressed bytes by summed time. These runs overlapped other jobs.

| Profile | Bytes | Encode s | Encode MB/s | Decode + compare s | Decode MB/s | Encode / decode peak KiB |
|---|---:|---:|---:|---:|---:|---:|
| TCH9 | 9,664,999 | 16.256 | 3.338 | 15.207 | 3.568 | 92,556 / 93,584 |
| RLC1 | 9,663,987 | 16.082 | 3.374 | 14.596 | 3.717 | 92,560 / 93,584 |
| RLS1 | 9,667,421 | 18.022 | 3.011 | 16.361 | 3.316 | 92,564 / 93,588 |
| RRC1 | 9,737,517 | 50.049 | 1.084 | 49.830 | 1.089 | 92,564 / 93,596 |
| RRS1 | 9,740,950 | 67.418 | 0.805 | 63.807 | 0.850 | 92,568 / 93,600 |
| ALC1 | 9,465,052 | 65.601 | 0.827 | 54.792 | 0.990 | 92,576 / 93,608 |
| ALS1 | 9,467,294 | 61.541 | 0.882 | 68.047 | 0.797 | 92,572 / 93,608 |

## Repeated transfer measurements

One warm-up and five measured rounds on Debian C, rotating the order of four profiles. Median summed seconds per measured round determine throughput. Peaks are maxima across those rounds. These small files include startup and filesystem overhead.

| Profile | Bytes | Encode MB/s | Decode + compare MB/s | Encode / decode peak KiB |
|---|---:|---:|---:|---:|
| RLC1 | 29,586 | 0.418 | 0.399 | 15,400 / 15,396 |
| RLS1 | 29,642 | 0.427 | 0.405 | 15,400 / 15,520 |
| ALC1 | 29,125 | 0.404 | 0.383 | 15,400 / 15,520 |
| ALS1 | 29,176 | 0.388 | 0.401 | 15,520 / 15,404 |

![Pareto comparison on the repeated three-file panel](../../benchmarks/reports/2026-12-05-local-alphabet-pareto.png)

Dotted lines join nondominated observations. Full enwik9 remains well below the 50/200 MB/s throughput objectives.

## Reproduction and limits

Use base 3905024 with the research code in 57dd559. The RFC 0125 archive and RFC 0126–0128 scorers were built incrementally. Build the Rust runner with edition 2024, opt-level=3 and strip=symbols. Use the RFC 0101 libsais build. One thread per profile, 1 GiB per-process virtual-address limit, two-CPU quota, Linux 6.18.57, Xeon Platinum 8573C, Rust 1.85.0, GCC 14.2.0 and Python 3.12.14. Parallel jobs shared the machine for the single-run screens and full files. CPU identifiers were 0 or 1 for full files and 0, 1 or 2 for screens. Use CPU 2 for the repeated panel. The historical TCH9 row uses its original timing conditions. The comparison includes all header, method, checksum and payload bytes and excludes executables on both sides. The research decoder requires Python, libsais (165,512 bytes) and the combined stripped Rust binary (444,896 bytes). All new state derives from decoded symbols. The local histogram, prefix sums, ring and weights occupy under 3 KiB. Decoder integrity checks covered 24 tiny complete artifacts and rejected 108 malformed or over-limit cases across all six new profiles. Each stream has a 12-byte header and each block has 16 bytes of framing. Peak process RSS excludes tmpfs scratch space and other processes.

Use /tmp/tak-calgary/* and the full enwik9 input with digest in the raw rows. Extract windows starting at 100000000, 500000000 and 900000000 bytes. Debian A uses cut, struc.pgm and DejaVuSansCondensed-Oblique.ttf. Debian B uses comm, canvas2.pgm and DejaVuSerifCondensed.ttf. Debian C uses paste, marble2.pgm and GPL-2. See the [offline report](2026-12-05-local-alphabet-probes.md) for directory roots. These local system files are transfer checks. They do not form a random workload sample.

```sh
rustc --edition 2024 -C opt-level=3 -C strip=symbols benchmarks/runners/block_run_model.rs -o model
ulimit -v 1048576
taskset -c 0 python3 benchmarks/runners/block_runs.py encode ./libsais.so ./model INPUT ARTIFACT ALC1
taskset -c 0 python3 benchmarks/runners/block_runs.py decode ./libsais.so ./model ARTIFACT RESTORED INPUT_BYTES
cmp INPUT RESTORED
```

Supply the exact input length for INPUT_BYTES. Use measure.py --cpu-time around encoding and around decoding plus cmp as in RFC 0119. A subsequent byte-identical optimization reduced median component CPU time on two sorted inputs. [RFC 0132 and timings](../../docs/rfcs/0132-local-frequency-division.md)

[Per-file resources and sizes](../../benchmarks/reports/raw/2026-12-05-local-alphabet-screen.tsv) · [Full enwik9](../../benchmarks/reports/raw/2026-12-05-local-alphabet-enwik9.tsv) · [Calgary selection](../../benchmarks/reports/raw/2026-12-05-local-alphabet-selection.tsv) · [All 72 repeated measurements](../../benchmarks/reports/raw/2026-12-05-local-alphabet-repetitions.tsv)
