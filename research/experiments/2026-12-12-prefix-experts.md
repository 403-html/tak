# Direct prediction for small inputs

**AUTO4 passed M2c.** It beat the [lrzip with ZPAQ checkpoint](../../benchmarks/reports/2026-12-03-general-purpose-checkpoints.md) by 53,303 bytes on Calgary and 957,630 bytes on enwik9. Both corpora used the same policy with one encode per file. Measurements include headers, checksums and all required model data. Executables are excluded on both sides. TAK decode times include byte comparison. The comparator timings exclude it.

## 1. Calgary

[RFC 0163](../../docs/rfcs/0163-prefix-experts.md) mixes the predictions of 20 byte and word contexts with a copy predictor. All counts and weights derive from decoded bytes. The detector first checks for a raster. It uses direct prediction for other files up to 1 MiB and retains AUTO3 above that limit. The Calgary gain comes from classical context mixing on 17 files. The raster method and the large-file joint posterior are unchanged.

Calgary is development data. These are preliminary measurements. Run one warm-up and five measured rounds, alternating which profile goes first. Use median summed seconds per operation, divide the original 3.251493 MB by those medians and take maximum measured process RSS. All input and artifact hashes matched across rounds. Fresh processes include startup, selection and file I/O. Other checks ran on the shared machine during some rounds.

| Profile | Bytes | Encode s | MB/s | Decode + cmp s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|---:|
| AUTO3 | 777,592 | 4.985 | 0.652 | 4.424 | 0.735 | 18,220 / 18,084 |
| AUTO4 | 677,023 | 13.565 | 0.240 | 14.104 | 0.231 | 138,272 / 137,512 |

![Calgary size versus speed and decoder peak memory](../../benchmarks/reports/2026-12-12-prefix-experts-pareto.png)

Dotted lines join nondominated observations.

AUTO4 saved 100,569 bytes over AUTO3 and 100,556 over the previous three-candidate minimum. It traded speed and memory for size. All 17 direct files shrank. The detector kept RBC1 on pic, which tied. The table shows how the savings are distributed.

| File | AUTO3 bytes | AUTO4 bytes | Saved |
|---|---:|---:|---:|
| bib | 25,813 | 21,699 | 4,114 |
| book1 | 211,034 | 197,854 | 13,180 |
| book2 | 144,124 | 125,985 | 18,139 |
| geo | 53,328 | 45,503 | 7,825 |
| news | 110,357 | 93,678 | 16,679 |
| obj1 | 10,067 | 8,386 | 1,681 |
| obj2 | 71,615 | 52,563 | 19,052 |
| paper1 | 15,589 | 13,511 | 2,078 |
| paper2 | 23,451 | 20,880 | 2,571 |
| paper3 | 14,950 | 13,325 | 1,625 |
| paper4 | 4,901 | 4,349 | 552 |
| paper5 | 4,565 | 4,087 | 478 |
| paper6 | 11,595 | 9,898 | 1,697 |
| pic | 23,088 | 23,088 | 0 |
| progc | 11,849 | 10,034 | 1,815 |
| progl | 14,630 | 11,607 | 3,023 |
| progp | 10,060 | 8,000 | 2,060 |
| trans | 16,576 | 12,576 | 4,000 |

## 2. Full enwik9

| Trial | Bytes | Encode s | MB/s | Decode + cmp s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|---:|
| AUTO3 | 168,732,554 | 805.359 | 1.242 | 849.309 | 1.177 | 958,500 / 880,928 |
| AUTO4 | 168,732,554 | 711.024 | 1.406 | 779.640 | 1.283 | 958,496 / 880,804 |

The entire billion-byte input restored exactly. AUTO4 selected LMJ3 and reproduced the earlier complete artifact SHA-256. AUTO3 is historical. These single runs are screening data and cannot establish a speed change. The [compact inverse limitations](2026-12-12-compact-inverse.md) still apply, including temporary storage outside the 1 GiB process limit.

M2d requires beating ZPAQ method 5 on both corpora. AUTO4 already saves 41,232 bytes on Calgary. It needs another 141,814 bytes on enwik9 to win strictly. M3 needs another 38,732,555 bytes.

## 3. Transfer and development trials

The first two Calgary trials used provisional PFX1 builds. Trial A used numerator 4096a+512 and the high 16 bits of the hash OR 1 as tag. Trial B used 4096a+2048 and the folded tag in RFC 0163. The two changes were simultaneous, so the 6,380-byte difference does not isolate either. Both used 2048 allocated weight rows. Only the first 1024 were addressed. The retained build removed unused rows and matched B on every artifact. Only the retained semantics define PFX1.

| Trial | Bytes | Encode s | MB/s | Decode + cmp s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|---:|
| A | 683,403 | 12.517 | 0.260 | 12.225 | 0.266 | 138,528 / 137,636 |
| B | 677,023 | 12.540 | 0.259 | 12.112 | 0.268 | 138,520 / 137,536 |
| Retained | 677,023 | 11.520 | 0.282 | 11.601 | 0.280 | 138,268 / 137,392 |

| Trial | Bytes | Encode s | MB/s | Decode + cmp s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|---:|
| newpanel AUTO3 | 13,867 | 0.199 | 0.194 | 0.205 | 0.188 | 17,560 / 17,576 |
| newpanel AUTO4 | 12,070 | 0.218 | 0.177 | 0.225 | 0.171 | 13,588 / 13,720 |
| reserved163 AUTO3 | 14,071 | 0.180 | 0.228 | 0.180 | 0.228 | 17,544 / 17,688 |
| reserved163 AUTO4 | 12,419 | 0.220 | 0.186 | 0.231 | 0.178 | 13,732 / 13,720 |
| fax AUTO3 | 70,872 | 0.607 | 1.622 | 0.636 | 1.550 | 13,592 / 13,092 |
| fax AUTO4 | 70,872 | 0.592 | 1.665 | 0.568 | 1.735 | 13,600 / 13,092 |

The earlier panel uses addr2line, Artistic and ozi_datum.csv. The reserved files are /usr/bin/size, /usr/share/common-licenses/Apache-2.0 and /usr/share/gdal/gdalicon.png. Each shrank. Their combined total fell from 14,071 to 12,419. The raster panel includes Calgary pic and both libtiff inputs from RFC 0158. It tied. These are small, single-run checks and do not test direct coding on large files.

## 4. Rejected change to the large-file model

[RFC 0164](../../docs/rfcs/0164-symmetric-run-prior.md) tested the empirical frequency numerator offset and weight update divisor in the sorted-run mixer. Each pair below names a separate experimental build. All four builds used LMJ3 locally. Only the original 1024 / 16384 pair defines LMJ3. Never interchange trial streams across builds.

| Trial | Bytes | Encode s | MB/s | Decode + cmp s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|---:|
| windows 1024 / 16384 | 1,921,657 | 6.481 | 1.942 | 6.407 | 1.964 | 22,664 / 22,688 |
| windows 1024 / 32768 | 1,923,346 | 7.084 | 1.776 | 6.462 | 1.947 | 22,828 / 22,696 |
| windows 2048 / 16384 | 1,921,590 | 7.394 | 1.702 | 7.189 | 1.750 | 22,704 / 22,696 |
| windows 2048 / 32768 | 1,923,290 | 7.161 | 1.757 | 6.872 | 1.831 | 22,824 / 22,536 |
| link 1024 / 16384 | 231,779 | 1.565 | 1.193 | 1.173 | 1.592 | 19,996 / 19,868 |
| link 1024 / 32768 | 232,047 | 1.528 | 1.222 | 1.031 | 1.811 | 19,848 / 19,772 |
| link 2048 / 16384 | 231,727 | 1.525 | 1.225 | 1.069 | 1.747 | 19,848 / 19,732 |
| link 2048 / 32768 | 232,012 | 1.613 | 1.158 | 1.095 | 1.706 | 19,992 / 19,772 |

The best pair saved 67 bytes on 1,921,657 bytes across three 4 MiB windows. This missed the 0.1% gate. It saved 52 bytes on the linker and schema pair. No alternate prior advanced to full enwik9. For the next experiment, separate probability reset frequency from sorting by keeping both 500 MB sort blocks fixed and testing fewer entropy pieces.

## 5. Reproduction

Use [PR 89](https://github.com/403-html/tak/pull/89) revision 602b568f for the measured predictor. Use Rust 1.85.0, Python 3.12.14, Linux 6.18.64 and AMD EPYC 9V74 with a two-CPU quota and 8 GiB cgroup. Each operation used one CPU and a 1 GiB virtual address limit per process. Use fresh tmpfs output paths. Record monotonic wall time and wait4 user time, system time and maximum child RSS around each encode and each decode plus cmp. CPU utilization is 100 times summed user and system time divided by wall time.

~~~sh
rustc --edition 2024 -O -C strip=symbols benchmarks/runners/compact_sort.rs -o sort
rustc --edition 2024 -C opt-level=3 -C strip=symbols benchmarks/runners/block_run_model.rs -o model
ulimit -v 1048576
taskset -c 0 python3 benchmarks/runners/wide_runs.py encode ./libsais.so ./model ./sort INPUT ARTIFACT AUTO4
taskset -c 0 python3 benchmarks/runners/wide_runs.py decode ./libsais.so ./model ./sort ARTIFACT RESTORED BYTES
cmp RESTORED INPUT
~~~

Use the recorded profile in place of AUTO4. Follow [RFC 0162 measurements](2026-12-12-compact-inverse.md) for datasets and library build. For RFC 0164 take 4194304 bytes at offsets 100000000, 500000000 and 900000000. Also test /usr/bin/ld.bfd and /usr/share/gdal/gdalmdiminfo_output.schema.json. Change only the count numerator offset and gradient divisor in run_mix.rs. Pin those runs to CPU 1.

The model binary measured 522,720 bytes, the sorter 412,128 and libsais 169,744. A rebuild of the measured Rust source matched its executable SHA-256 c0052aa458195ddea8f1d0c0459a638a3e6caf6f8bf73ca84645c8409f84462e. Revision 14918b7b shares odds tables and simplifies nibble indexing. Its 518,624-byte binary matched the earlier artifact hashes on Calgary, the transfer panels and both LMJ2 and LMJ3 linker and schema checks. Full enwik9 used the measured build. The refactor was not timed on the full file.

Additional checks restored seven PFX1 inputs including empty, overlapping copies, all symbols, seeded noise and a block boundary. All 57 malformed or over-limit attempts failed. CRC detects accidental corruption only.

[Development](../../benchmarks/reports/raw/2026-12-12-prefix-experts-development.tsv) · [Calgary rounds](../../benchmarks/reports/raw/2026-12-12-prefix-experts-repetitions.tsv) · [Transfer](../../benchmarks/reports/raw/2026-12-12-prefix-experts-transfer.tsv) · [Full enwik9](../../benchmarks/reports/raw/2026-12-12-prefix-experts-enwik9.tsv) · [Prior trials](../../benchmarks/reports/raw/2026-12-12-prefix-experts-prior.tsv) · [Rebuild](../../benchmarks/reports/raw/2026-12-12-prefix-experts-replay.tsv)
