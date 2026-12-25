# DH01 throughput and token boundaries

## 1. Decisions

Keep the byte-compatible implementation. Median time fell 50.7%
for substitution and 53.1% for expansion. Both builds peaked at
10,112 KiB in these stages. This measures the combined changes.
We did not isolate the effect of each optimization.

## 2. Full enwik9 token stages

[RFC 0289](../../docs/rfcs/0289-token-throughput.md) changes the
dictionary implementation. CRC-32 processes eight bytes per step with
eight tables. A 4,096-bucket index uses the token length and first
two bytes. Every hit requires an exact spelling match. The encoder
keeps incomplete tokens across 64 KiB reads. The decoder batches
expansions, checks the remaining length and computes the CRC before
writing each batch. The last spelling can extend the batch by at
most 47 bytes. The dictionary and format stay unchanged.

[Raw stage observations](../../benchmarks/reports/raw/2026-12-25-token-stages.tsv).
Use median wall time, original decimal MB per median second, maximum
process RSS across measured rounds and median CPU utilization.
The encode stage includes dictionary selection and both input scans.
Expand includes verification of the outer checksum. No search.

| Stage | Build | Wall s | MB/s | Peak KiB | CPU % |
| --- | --- | ---: | ---: | ---: | ---: |
| encode | base | 12.358 | 80.92 | 10112 | 99.2 |
| encode | fast | 6.095 | 164.07 | 10112 | 98.4 |
| expand | base | 5.290 | 189.04 | 10112 | 98.2 |
| expand | fast | 2.479 | 403.38 | 10112 | 92.3 |

These are component rates. The previous [full DH01 run](2026-12-21-collation.md)
measured 161,425,272 bytes, 0.730/1.106 MB/s from stage sums and
938,020/824,848 KiB peak child RSS. We reused its
[verified files and SHA-256 values](../../benchmarks/reports/raw/2026-12-21-token-full.tsv).
Each encode reproduced the 356-byte header and the 904,140,379-byte
input to the sort. Each expansion read the dictionary from the
complete artifact and the previously inverted bytes. Every result
matched the billion original bytes by cmp. We did not repeat the
full sort or entropy coding. The earlier stage timings came from a
different session. Do not subtract these savings from those times.

## 3. Complete small streams

[RFC 0290](../../docs/rfcs/0290-token-neighbors.md) tests the two
neighbor policies with the fast implementation. In the pilot, count
eligible neighbors in a second pass over the in-memory sample.
Use two arrays of 257 unsigned 32-bit counts per eligible word.
Use unsigned 64-bit products for the score. The threshold limits
the sample to at most 2,604 eligible words. Use the same decoder.

[Raw screens](../../benchmarks/reports/raw/2026-12-25-neighbors.tsv).
One observation per file and method. These are preliminary checks
on previously used data. They cannot establish generalization or
an end-to-end speed improvement. Both base and fast must match all
23 previous RFC 0288 artifact digests. Every row includes headers,
dictionary and checksums. No external model. Exclude executables.
Sum file sizes and wall times. Rates use total original bytes.
Report the largest job RSS and summed CPU time divided by total
wall time. Pairs are encode/decode.

| Panel and method | Bytes | % input | Wall s | MB/s | Peak KiB | CPU % |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| calgary base | 786,593 | 24.19 | 6.002/5.773 | 0.542/0.563 | 51556/51560 | 99.8/99.8 |
| calgary fast | 786,593 | 24.19 | 5.815/5.515 | 0.559/0.590 | 51644/51504 | 99.9/99.9 |
| dev base | 949,160 | 15.82 | 5.976/5.635 | 1.004/1.065 | 48060/47828 | 99.8/99.9 |
| dev fast | 949,160 | 15.82 | 5.805/5.455 | 1.034/1.100 | 48048/47920 | 99.9/99.8 |
| dev fixed | 949,246 | 15.82 | 5.773/5.504 | 1.039/1.090 | 48088/47920 | 99.9/99.9 |
| dev varied | 949,268 | 15.82 | 5.483/5.164 | 1.094/1.162 | 48048/47952 | 99.9/99.9 |
| end base | 521,577 | 24.87 | 2.886/2.889 | 0.727/0.726 | 44604/44388 | 99.9/99.9 |
| end fast | 521,577 | 24.87 | 2.935/2.863 | 0.715/0.733 | 44524/44336 | 99.9/99.9 |

Fixed changed w1, w5 and w9 by −8, +25 and +69 bytes relative
to fast. Varied changed them by +97, −26 and +37 bytes.
Each improved just one window. Reject both without transfer.
The panel had 95, 201 and 146 eligible words competing for
64, 115 and 66 codes. The different outputs reflect a real
choice among words. Neither direction of marginal concentration
earned a more expensive selection rule.

The next throughput experiment should target the inverse sort.
In the previous full decode that stage alone took 439.660 seconds.
Profile the rank lookups and compare cache layouts with the same
verified inner bytes before considering a new format.

Calgary keeps [AUTO11](2026-12-17-lags.md) at 660,063 bytes,
0.203/0.208 MB/s and 217,660/216,764 KiB peak RSS. Its lead
over max6 stays 54,455 bytes. On enwik9 we still need 19,172,668
fewer bytes to beat max6 and 31,425,273 to reach M3.

## 4. Reproduction

Base 1a37b95. AMD EPYC 9V74, Debian 13, Linux 6.18.64,
two CPU quota. Rust 1.85.0 and Python 3.12.14. One worker,
serial jobs. Linux RLIMIT_AS of 1,000,000,000 bytes per process.
Measure process launch through exit by Python time.monotonic
and os.wait4, including I/O. Use user plus system time for CPU.
Exclude the external byte comparisons and digest checks.

In benchmarks/runners build each version separately. Set MODEL
to the corresponding executable path. The optimized runner grew
from 4,673,352 to 4,676,488 bytes. Use fresh output names.

```bash
rustc --edition 2024 -O -C target-cpu=native block_run_model.rs -o "$MODEL"
rustc --edition 2024 -O compact_sort.rs -o "$SORT"
"$MODEL" token-encode enwik9 substituted header
cmp substituted decoded
cmp header head
"$MODEL" token-expand art decoded restored 1000000000
cmp restored enwik9
python3 wide_runs.py encode . "$MODEL" "$SORT" "$src" "$dst" DH01
python3 wide_runs.py decode . "$MODEL" "$SORT" "$dst" "$out" "$(stat -c%s "$src")"
cmp "$src" "$out"
```

Use the first 356 bytes of the earlier art as head. Use the
verified inverse sort output as decoded. Warm up base then fast.
Run five more rounds starting with fast on odd rounds and base
on even rounds. For the last three commands use dev (2,000,000
bytes each at decimal offsets 100, 500 and 900 million), end
(first and last MiB) and calgary (18 separate files). Use base
then fast, followed by fixed and varied on dev only.
