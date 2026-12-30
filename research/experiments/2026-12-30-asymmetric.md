# Separating three-run and four-run histories

## 1. Equal-cost comparison

[RFC 0390](../../docs/rfcs/0390-asymmetric-history.md) tests
whether a larger short history helps the rank-two predictor.
Keep 16,384 five-run rows and 51,200 copy entries. Give either
three-run or four-run contexts 16,384 rows. Keep 1,536 for the
other. The split uses separate offsets and the original paired
replacement policy. Both builds allocate 701,952 table bytes
per worker. Dd86 used 508,928. The bank size is fixed per build.
No table contents travel with the stream.

This diagnostic uses enwik9 sorted piece three because it
accounted for the largest regression. It cannot establish
generalization. The other seven pieces together saved 705
bytes against Dp78 in the previous trial.

## 2. Reproduction

Use fec2cb7, Linux 6.18.64 x86-64 on AMD EPYC 9V74, a two-core
quota, Rust 1.85.0 and Python 3.12.14. Recreate
[deep](2026-12-30-capacity.md#3-combined-allocation) including
the 508928 test limit. Apply [0390](2026-12-30-0390.patch)
from the root. In token_sort.rs and wide_runs.py replace
Dd86 and Rd86 with Dt90 and Rt90 for threebank or Df90 and
Rf90 for fourbank. Keep the extendedcopy flags. In each
benchmarks/runners directory build with the arm name as METHOD.

```bash
rustc --edition 2024 -O -C target-cpu=native --cfg gradient_short --cfg plain --cfg persist --cfg paired --cfg farbank --cfg extendedcopy --cfg "$METHOD" block_run_model.rs -o model
```

Recover the exact input with the previous fused Dd86 decoder.
Use separate output paths and one worker per arm. Run the two
trials concurrently once with 480 MB per process.

```bash
ulimit -v 468750
./fused decode-rmg-slice Dd86 65106240 19991062 125000000 >third
./model encode-rmg-slice third 0 125000000 >piece
./model decode-rmg-slice piece 0 "$(wc -c <piece)" 125000000 >decoded
cmp third decoded
```

Record monotonic subprocess times, wait4 peak RSS and CPU relative
to one core. Compare bytes and hashes outside the clock. Report
encode/decode pairs with decimal MB/s. These single measurements
are preliminary. The payload excludes framing and cannot be
decoded independently without the piece size and method.
[Raw measurements](../../benchmarks/reports/raw/2026-12-30-asymmetric.tsv).

| Arm | Payload bytes | Saved vs deep | Seconds | MB/s | Peak KiB | CPU % | Model bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| threebank | 19989624 | 1438 | 167.893/143.069 | 0.745/0.874 | 166052/165848 | 99.5/99.5 | 4731040 |
| fourbank | 19990296 | 766 | 171.228/141.645 | 0.730/0.882 | 166060/165720 | 99.7/99.7 | 4731040 |

Both decoders recovered all 125,000,000 bytes. Threebank saved
672 more bytes than fourbank. Reject the four-run preference.
Threebank beat the Dp78 payload by 52 bytes and passed the
time gate. It was the only arm advanced.

## 3. Complete streams

Use the [RFC 0387 procedure](2026-12-30-capacity.md#5-complete-pilot-streams).
Run dense Dp78 and then threebank on each panel. Use a single
worker and a 1,000,000,000-byte address limit per process.
Development uses three 2 MB enwik9 windows at 100, 500 and 900
million bytes. Check the first and last MiB separately from
development. Use all 18 Calgary files in filename order.
These familiar panels are preliminary. Include the headers,
dictionary and checksums. No encoder search. Report summed
times and maximum child RSS. Exclude the common 4,129,192-byte
sorter and Python controller from model sizes.
[Complete streams](../../benchmarks/reports/raw/2026-12-30-asymmetric-90.tsv).

| Arm | Panel | Bytes | Seconds | MB/s | Peak KiB | CPU % | Model bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| dense | dev | 946061 | 7.117/6.706 | 0.843/0.895 | 29396/29380 | 99.3/99.7 | 4731488 |
| threebank | dev | 946027 | 6.920/6.539 | 0.867/0.918 | 27612/27564 | 99.6/99.7 | 4731040 |
| dense | end | 520473 | 3.466/3.534 | 0.605/0.593 | 28200/28100 | 99.8/99.7 | 4731488 |
| threebank | end | 520468 | 3.602/3.606 | 0.582/0.582 | 26476/26284 | 99.7/99.9 | 4731040 |
| dense | calgary | 785153 | 7.692/7.659 | 0.423/0.425 | 27484/27564 | 99.7/99.9 | 4731488 |
| threebank | calgary | 785152 | 8.133/7.227 | 0.400/0.450 | 25800/25568 | 99.8/99.7 | 4731040 |

All 46 comparisons passed. Dense reproduced the previous
23 stream hashes. Development savings were 21, 13 and zero
bytes. Endpoints saved five and zero. Two Calgary files
shrank by two bytes each. Two grew by one and two bytes.
Fourteen tied. A one-byte aggregate win is weak evidence.

## 4. Fused decoder comparison

Use the [RFC 0388 protocol](2026-12-30-capacity.md#6-decoder-compiler-settings).
Add `-C codegen-units=1 -C lto=fat` only for decoding. Rebuild
each stream with its original encoder and check its hash.
Warm both decoders once starting with dense. Reverse order
each pass and compare every restored byte. Use the median
of five panel times, throughput at the median, maximum RSS
and median CPU. [Raw passes](../../benchmarks/reports/raw/2026-12-30-asymmetric-decode-90.tsv)
include warm-up.

| Panel | Arm | Seconds | MB/s | Peak KiB | CPU % |
| --- | --- | ---: | ---: | ---: | ---: |
| dev | dense | 7.067 | 0.849 | 28724 | 99.8 |
| dev | threebank | 6.931 | 0.866 | 26744 | 99.8 |
| end | dense | 3.715 | 0.565 | 27060 | 99.9 |
| end | threebank | 3.924 | 0.534 | 25144 | 99.8 |
| calgary | dense | 7.239 | 0.449 | 27124 | 99.8 |
| calgary | threebank | 7.040 | 0.462 | 25272 | 99.8 |

All 276 decoded files matched. Threebank changed median time by
−1.92%, +5.65% and −2.75%. Five, five and four paired times
met the limit. Peak RSS fell by 1,980, 1,916 and 1,852 KiB.
The dense and threebank decoder executables occupy 2,517,792
and 2,517,880 bytes.

## 5. Full enwik9

[RFC 0391](../../docs/rfcs/0391-full-threebank.md) uses the
[RFC 0389 procedure](2026-12-30-capacity.md#7-full-enwik9)
with the native threebank encoder, fused decoder and Dt90
and Rt90 markers. Use system Python 3.13.5, TAK_WIDE_SPLIT=1,
two workers and a one billion byte output cap. Reserve 28 MB
for encode control and 40 MB for decode control. Limit each
model to 480 MB, the forward sorter to 972 MB and the inverse
sorter and expansion to 960 MB. Include sorted hash checks
in the clock and compare restored bytes outside it.

Count all dictionary, checksum and framing bytes. No search.
Report maximum child RSS, total child CPU and file sizes
including the destination. Sample disk usage every 10 ms,
counting each inode once. Sampling can miss peaks.
[Raw full run](../../benchmarks/reports/raw/2026-12-30-full-threebank.txt).

| Stream | Bytes | Seconds | MB/s | Peak child KiB | CPU % |
| --- | ---: | ---: | ---: | ---: | ---: |
| Dp78, prior | 161154235 | 1402.99/773.57 | 0.713/1.293 | 938292/827976 | 137.8/167.3 |
| Dd86, prior | 161154916 | 1567.06/941.35 | 0.638/1.062 | 938032/827820 | 136.6/167.3 |
| Dt90 | 161153560 | 1558.98/886.24 | 0.641/1.128 | 938028/827936 | 138.3/164.0 |

Both sorted digests matched Dp78. The restored hash matched
enwik9 and cmp verified all 1,000,000,000 bytes. Dt90 saved
675 bytes (0.00042%) over Dp78. Encode and decode took 11.1%
and 14.6% longer in separate single trials. Both passed the
25% limit. Retain Dt90 as the full size record. Dp78 remains
a useful speed reference. These runs cannot establish which
implementation is faster under identical conditions.

Entropy decoding took 600.17 seconds and peaked at 185,312 KiB.
The inverse sorter set the overall decoder peak. Sampled lengths
reached 906,237,531 bytes on encode and 1,000,280,960 on decode.
Allocated peaks reached 908,341,248 and 1,000,288,256 bytes.

Use the [same piece accounting](2026-12-30-admission.md#61-where-did-the-size-change).
The 376-byte prefixes matched outside the two method IDs. All
eight length words and payloads consumed each file exactly.
Framing adds 408 bytes. The third payload matched section 2.

| Piece | Dp78 | Dd86 | Dt90 | Dt90 minus Dp78 | Dt90 minus Dd86 |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 24265442 | 24265369 | 24265336 | -106 | -33 |
| 2 | 40840363 | 40840483 | 40840358 | -5 | -125 |
| 3 | 19989676 | 19991062 | 19989624 | -52 | -1438 |
| 4 | 20813358 | 20813033 | 20813155 | -203 | +122 |
| 5 | 17575204 | 17574958 | 17575058 | -146 | +100 |
| 6 | 15138382 | 15138277 | 15138314 | -68 | +37 |
| 7 | 18288323 | 18288155 | 18288232 | -91 | +77 |
| 8 | 4243079 | 4243171 | 4243075 | -4 | -96 |
| With framing | 161154235 | 161154916 | 161153560 | -675 | -1356 |

Dt90 beat Dp78 on all eight pieces. Relative to Dd86 the other
seven pieces together cost 82 bytes. The extra three-run
capacity saved 1,438 bytes on piece three and 1,356 overall.
Only the Dd86 comparison isolates the change in bank size.
This experiment held tensor rank fixed. It cannot attribute
the savings to tensor modeling.

## 6. Targets and next test

Beating [ZPAQ max6](../../benchmarks/reports/2026-12-14-max6.md)
on enwik9 needs 18,900,956 fewer bytes. Reaching M3 below
130,000,000 bytes needs 31,153,561. [Calgary AUTO11](2026-12-17-lags.md)
remains 660,063 bytes at 0.203/0.208 MB/s and 217,660/216,764
KiB, 54,455 bytes ahead of max6. That record was not rerun.

Next measure when the three-run history adds evidence beyond
the five-run forecast. Separate missing forecasts, agreement
and disagreement. Compare a conditioned mixer with a classical
control given identical observations before changing tensor rank.
