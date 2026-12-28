# Smaller rank histograms for DH01

## 1. Decision

Retain the flat conditional histogram for the RMG0 and RMA0
research workers. It removes 46.875% of the conditional counter
and total storage without changing a probability or stream field.
The improvement in physical memory depends on which pages are
touched. This is a classical implementation change.

| Full enwik9 | Artifact bytes | Decode s | MB/s | Entropy s | Entropy peak KiB | Full peak KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [Parent](2026-12-28-scratch.md) | 161,425,272 | 682.985 | 1.464 | 464.402 | 207,312 | 828,104 |
| Flat | 161,425,272 | 662.379 | 1.510 | 454.772 | 195,268 | 827,848 |

One observation each in separate sessions. These are screening
figures. The time difference cannot establish a full-file speedup.
The largest entropy worker used 12,044 KiB less peak RSS. The
unchanged inverse sort still set the overall peak. Scratch
remained 904,421,339 bytes excluding output. The previous
[full encode](2026-12-21-collation.md) measured 0.730 MB/s
from stage clocks and 938,020 KiB peak child RSS. We did not
repeat the billion-byte encode.

Use two entropy workers at 480,000,000 bytes each or one sorter
at 960,000,000 bytes with a 40,000,000-byte controller. CPU
was 196.4% for the entropy phase and 166.0% overall. RSS is
the largest individual child peak. Time from entry to return
of wide_decode includes the sorted digest scan and temporary
file cleanup. Exclude external verification. The sorted digest,
both CRCs, full cmp and restored SHA-256 matched. The scratch
directory was empty after the run. The same complete DH01
file provided the dictionary and every coded piece.

## 2. What changed

[RFC 0296](../../docs/rfcs/0296-rank-storage.md) groups symbols
from the same history and context in memory. In the parent the
index in 32-bit words was (256 × key + symbol) × 8 + history.
The full transpose uses (4096 × history + key) × 256 + symbol.

The first four histories use single byte keys. The remaining
four combine a byte and a four-bit value. Reserve 256 rows each
for histories zero through three and 4096 rows each for four
through seven. This leaves 17,408 rows instead of 32,768.
For history h use base 256h if h < 4 and 1024 + 4096(h − 4)
otherwise. The row is base plus the original key. Each history
starts at its own row for key zero. The same row indexes its
total. The update order and arithmetic stay unchanged.

[RFC 0297](../../docs/rfcs/0297-flat-histograms.md) uses one
zero-filled vector of scalar counters instead of a vector of
256-counter arrays. Index it by 256 × row + symbol. The largest
index is 4,456,447. Counter width remains 32 bits. The size of
the counters plus totals drops from 33,685,504 to 17,895,424
bytes per worker, excluding the vector headers and allocator.
Both compact variants have that logical size. Their measured
RSS differs. Zero initialization and page allocation can vary
with the compiler, system and input.

## 3. Entropy worker screens

[Raw worker trials](../../benchmarks/reports/raw/2026-12-28-rank-workers.tsv).
Use the existing independently sorted two-million-byte windows
at decimal offsets 100, 500 and 900 million in enwik9. Compare
within a trial. The first uses base, transpose and compact.
The second uses base, flat and compact. For A, B and C in those
orders run ABC as warm-up then CBA, BCA, ACB, CAB and BAC.
Check every payload against the [previous hashes](../../benchmarks/reports/raw/2026-12-28-counts.tsv).
Every restore matched the sorted input. Payload bytes exclude
framing. No complete-file comparison follows from this table.

| Build | Stage | Payload bytes | Wall s | MB/s | RSS KiB | CPU % |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 296 base | encode | 952104 | 5.2865 | 1.135 | 41156 | 99.9 |
| 296 base | decode | 952104 | 5.2458 | 1.144 | 41028 | 99.8 |
| 296 transpose | encode | 952104 | 4.7932 | 1.252 | 54400 | 99.9 |
| 296 transpose | decode | 952104 | 4.8048 | 1.249 | 54220 | 99.9 |
| 296 compact | encode | 952104 | 4.8526 | 1.236 | 38956 | 99.9 |
| 296 compact | decode | 952104 | 4.8037 | 1.249 | 38908 | 99.9 |
| 297 base | encode | 952104 | 5.0910 | 1.179 | 41152 | 99.9 |
| 297 base | decode | 952104 | 5.2616 | 1.140 | 41028 | 99.9 |
| 297 flat | encode | 952104 | 4.8633 | 1.234 | 33272 | 99.9 |
| 297 flat | decode | 952104 | 5.2001 | 1.154 | 33068 | 99.9 |
| 297 compact | encode | 952104 | 5.0399 | 1.191 | 39036 | 99.8 |
| 297 compact | decode | 952104 | 5.1429 | 1.167 | 38908 | 99.9 |

The first compact version increased measured peak decode RSS
on w5 from 29,508 to 38,268 KiB. In the second trial flat
used 27,948 KiB there. Across all three windows flat cut peak
decoder RSS from 41,028 to 33,068 KiB. Full transposition alone
increased measured memory. Reject it.

## 4. Complete streams

Use both endpoint MiB of enwik9 and 18 separate Calgary files.
Force the split threshold to zero to exercise the optimized
path on small files. Use DH01 including its RMG1 fallback.
Compare all file hashes against the [earlier measurements](../../benchmarks/reports/raw/2026-12-28-direct.tsv).
These previously used files test regression, not independent
generalization. The [first compact trial](../../benchmarks/reports/raw/2026-12-28-rank-initial.tsv)
has one observation per file and method. The [flat trial](../../benchmarks/reports/raw/2026-12-28-rank-transfer.tsv)
has one warm-up and five paired rounds. Reverse the order
on odd rounds. Pairs are encode/decode.

| Trial and method | Bytes | Wall s | MB/s | Peak KiB | CPU % |
| --- | ---: | ---: | ---: | ---: | ---: |
| 296 end base | 521577 | 3.3786/3.4299 | 0.621/0.611 | 44588/44452 | 99.9/99.9 |
| 296 end compact | 521577 | 3.2379/3.2129 | 0.648/0.653 | 38060/37932 | 99.9/99.9 |
| 296 calgary base | 786593 | 7.8405/7.1939 | 0.415/0.452 | 51540/51536 | 99.8/99.8 |
| 296 calgary compact | 786593 | 7.1069/6.7377 | 0.458/0.483 | 37164/37064 | 99.8/99.8 |
| 297 end base | 521577 | 3.3292/3.2909 | 0.630/0.637 | 44612/44480 | 99.9/99.9 |
| 297 end flat | 521577 | 3.1228/3.1741 | 0.672/0.661 | 35772/35648 | 99.9/99.9 |
| 297 calgary base | 786593 | 6.8667/6.7689 | 0.474/0.480 | 51628/51628 | 99.9/99.8 |
| 297 calgary flat | 786593 | 6.3490/5.9859 | 0.512/0.543 | 36800/36780 | 99.8/99.8 |

On the repeated complete trials peak decoder RSS fell 19.9%
on the endpoints and 28.8% on Calgary. Median decode times
fell 3.55% and 11.57% respectively. The forced Calgary path
tests compatibility. It does not replace AUTO11.

Calgary keeps [AUTO11](2026-12-17-lags.md) at 660,063 bytes,
0.203/0.208 MB/s and 217,660/216,764 KiB peak RSS. The lead
over max6 stays 54,455 bytes. On enwik9 the gap to beat max6
remains 19,172,668 bytes. M3 needs 31,425,273 fewer bytes.
## 5. Where entropy decoding spends time

Use a separate instrumented parent build to replay one decode
per sorted window and verify every result. Sample every 1,024th
RankMass::predict call. The [raw profile and full run](../../benchmarks/reports/raw/2026-12-28-rank-full.txt)
include elapsed seconds, RSS, CPU time and sample totals.
Use Rust Instant on sampled calls at entry, before left,
after left, after constructing rank odds and after model training.
Take one further timestamp to estimate clock overhead. Inside
Switch::code measure the two estimates, mixing plus arithmetic
coding and posterior updates, then both gradient updates. The
nested timers perturb the outer model measurement.

| Window | Samples | Setup | Interval | Odds | Model | Clock | Two estimates | Mix and code | Updates |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| w1 | 4620 | 40.4 | 67.3 | 44.6 | 230.4 | 23.1 | 42.8 | 54.0 | 29.3 |
| w5 | 1485 | 44.1 | 63.0 | 41.4 | 301.5 | 22.9 | 42.2 | 46.6 | 72.4 |
| w9 | 3290 | 45.9 | 72.8 | 43.1 | 234.4 | 23.0 | 42.3 | 53.9 | 29.2 |

Values are mean nanoseconds per sample. The last three columns
are inside Model. Do not sum them with Model. No overhead
subtraction. The clock cost is large relative to these intervals.
This profile does not establish a single dominant instruction.
A useful next trial is to evaluate the two 64-input estimates
in one loop and compare generated code and payloads. Both use
the same input vector. Keep the 64-bit accumulators separate.

## 6. Reproduction

Parent edce1a3. Debian 13, Linux 6.18.64, AMD EPYC 9V74, two CPU
quota. Rust 1.85.0 and Python 3.12.14. Compile in benchmarks/runners.
Use the parent for base. For transpose allocate 32,768 rows of
256 u32 values and use 4096h for the base. Compact uses the
same array type with the shorter row ranges. Flat is the retained
implementation. Build each separately. For worker trials use
RMG0 and fresh output paths.

```bash
rustc --edition 2024 -O -C target-cpu=native block_run_model.rs -o "$model"
rustc --edition 2024 -O -C target-cpu=native compact_sort.rs -o "$sort"
"$model" encode "$sorted" "$payload" RMG0
"$model" decode "$payload" "$output" 2000000 RMG0
cmp "$sorted" "$output"
```

For complete small streams set SPLIT_THRESHOLD to zero in
wide_runs.py and export TAK_WIDE_SPLIT=1. Use the same CLI
with the ordinary threshold for full enwik9. For the full run
use the wrapper limits and extra digest check from the
[direct decoder protocol](2026-12-28-scratch.md).

```bash
python3 wide_runs.py encode . "$model" "$sort" "$input" "$artifact" DH01
python3 wide_runs.py decode . "$model" "$sort" "$artifact" "$restored" "$(stat -c%s "$input")"
cmp "$input" "$restored"
```

Use one worker and a 1,000,000,000-byte address limit per process
on small inputs. Measure launch through exit by monotonic wall
time and wait4, excluding external checks. Report median sums
per round, total input decimal MB divided by that median,
highest job RSS in KiB and aggregate user plus system divided
by aggregate wall time as percent of one core. Exclude warm-up.
Executable sizes are outside the file comparison. The base worker
was 4,696,952 bytes. Flat was 4,692,896 bytes. No external
model, candidate search or decoder metadata change.
