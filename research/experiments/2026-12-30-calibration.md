# Do short histories predict copy errors?

## 1. Residual diagnostic

[RFC 0392](../../docs/rfcs/0392-copy-residual.md) compares
the five-run copy bit with the majority of eligible three-run
successors in Dt90. For each rank split the majority considers
only successors in the current interval. For the singleton
decision it considers only the selected symbol. A positive
log-odds feature favors zero. A negative one favors one.
Neutral includes ties and missing evidence. Ignore decisions
where the copy predictor abstains.

For a predicted copy probability q in units of 1/4096, sum
q and q(4096 − q). Divide the first sum by 4096 to get expected
hits. Divide the square root of the second by 4096 to get the
scale below. Residual means actual minus expected hits.
[Raw counts](../../benchmarks/reports/raw/2026-12-30-copy-counts.tsv)
use codes 0 to 5 in table order.

| Decision | Vote | Count | Hits | Expected | Residual | Scale |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Rank | Neutral | 77645 | 43374 | 43265.82 | +108.18 | 128.27 |
| Rank | Agrees | 433162 | 325326 | 322372.70 | +2953.30 | 262.14 |
| Rank | Opposes | 123542 | 50279 | 50995.76 | −716.76 | 160.18 |
| Singleton | Neutral | 20369 | 11192 | 11261.91 | −69.91 | 66.56 |
| Singleton | Agrees | 89542 | 60886 | 60861.29 | +24.71 | 130.06 |
| Singleton | Opposes | 26315 | 11607 | 11835.45 | −228.45 | 77.11 |

Both directional rank cells passed on development. In window
order the agreement residuals were +1142, +1067 and +744.
Opposition residuals were −371, −104 and −241. The singleton
opposition residual fell just below the threshold in magnitude.
These are dependent observations. The residuals do not measure
compressed bytes. Both directions gave identical tallies and
all three streams matched the original hashes.

## 2. Causal correction

[RFC 0393](../../docs/rfcs/0393-copy-calibration.md) uses the
first-order change in a logistic probability. For probability
p and a small log-odds increment d the change is approximately
d p(1 − p). Estimate d from previous prediction errors divided
by accumulated variance with a fixed initial variance. Compute
the correction in integers. Preserve the probabilities used
to update the original posterior and all mixer weights.

Pooled learns one offset. Contrast uses opposite signs for
agreement and opposition. Split estimates two offsets. Every
arm uses the same eligible decisions. The two allocated cells
occupy 32 bytes per worker. No parameters travel with the stream.
The largest signed numerator magnitude is below 2^57 because
the variance stays below 2^49, the cap below 2^35 and the
per-decision variance at most 2^22.

Split saved four, six and two development bytes against Dt90.
Contrast saved four, five and two. Pooled saved one, three
and zero. Freeze Split for the two transfer comparisons.

## 3. Complete streams

Use [Dt90](2026-12-30-asymmetric.md#2-reproduction) at 9d53df2
on Linux 6.18.64 x86-64, AMD EPYC 9V74, two CPU quota,
Rust 1.85.0 and Python 3.12.14. Follow the threebank build.
Apply [0392](2026-12-30-0392.patch) for the diagnostic only.
Compare the six hits lines on stderr between encode and decode
for each input. For correction arms apply only
[0393](2026-12-30-0393.patch) to the original threebank tree.
Use the same native build with the extra cfg below. Replace
Dt90 and Rt90 with the markers in token_sort.rs and wide_runs.py.

| Arm | Extra cfg | Markers |
| --- | --- | --- |
| threebank | none | Dt90 Rt90 |
| Pooled | pooled_vote | DP93 RP93 |
| Contrast | signed_vote | DC93 RC93 |
| Split | divided | DS93 RS93 |

Follow the [complete pilot procedure](2026-12-30-asymmetric.md#3-complete-streams).
Use one worker, one billion address bytes per process and a
decoded length cap equal to each input size. No encoder search.
Use three 2 MB enwik9 windows at 100, 500 and 900 million bytes,
then the first and last MiB and all 18 Calgary files in filename
order. These are familiar panels. Treat the results as screening
evidence. Measure subprocess wall time with a monotonic clock
and CPU and peak RSS with wait4. Compare restored bytes outside
the clock. Each encode/decode pair reports summed times, decimal
MB/s, maximum child RSS and CPU relative to a single core.
Model sizes exclude the common sorter and controller. Count
all stream headers and metadata. One pass in table order.
[Raw measurements](../../benchmarks/reports/raw/2026-12-30-calibration.tsv).

| Arm | Panel | Bytes | Seconds | MB/s | Peak KiB | CPU % | Model bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| probe | dev | 946027 | 7.240/6.856 | 0.829/0.875 | 27696/27556 | 99.7/99.7 | 4744472 |
| threebank | dev | 946027 | 6.806/7.027 | 0.882/0.854 | 27484/27564 | 99.5/99.9 | 4731040 |
| Pooled | dev | 946023 | 7.233/7.085 | 0.830/0.847 | 27716/27468 | 99.9/99.6 | 4735208 |
| Contrast | dev | 946016 | 7.219/7.324 | 0.831/0.819 | 27692/27500 | 99.7/99.7 | 4735168 |
| Split | dev | 946015 | 7.618/7.324 | 0.788/0.819 | 27624/27436 | 99.7/99.7 | 4735200 |
| threebank | end | 520468 | 3.552/3.858 | 0.590/0.544 | 26412/26308 | 99.9/99.8 | 4731040 |
| Pooled | end | 520468 | 3.802/3.961 | 0.552/0.529 | 26312/26308 | 99.9/99.8 | 4735208 |
| Split | end | 520466 | 3.560/3.757 | 0.589/0.558 | 26436/26296 | 99.8/99.9 | 4735200 |
| threebank | calgary | 785152 | 7.238/6.705 | 0.449/0.485 | 25676/25680 | 99.6/99.8 | 4731040 |
| Pooled | calgary | 785148 | 7.737/7.312 | 0.420/0.445 | 25704/25800 | 99.7/99.9 | 4735208 |
| Split | calgary | 785145 | 6.258/6.223 | 0.520/0.522 | 25692/25764 | 99.7/99.8 | 4735200 |

All 75 round trips passed. Split saved two endpoint bytes
and seven Calgary bytes against Dt90. It beat Pooled by two
and three respectively. Four Calgary files shrank against
Dt90. Fourteen tied. No individual file grew on these panels.

## 4. Repeat decoding

Use the [Dt90 decoder procedure](2026-12-30-asymmetric.md#4-fused-decoder-comparison).
Keep the native encoders. Add `-C codegen-units=1 -C lto=fat`
for both decoders. Verify rebuilt stream hashes. Warm up once
starting with threebank. Alternate order for five timed passes.
Report median panel time, throughput at the median, peak RSS
and median CPU. [Raw decodes](../../benchmarks/reports/raw/2026-12-30-calibration-decode.tsv)
include warm-up.

| Panel | Arm | Seconds | MB/s | Peak KiB | CPU % |
| --- | --- | ---: | ---: | ---: | ---: |
| dev | threebank | 6.618 | 0.907 | 26804 | 99.8 |
| dev | Split | 6.648 | 0.902 | 26692 | 99.8 |
| end | threebank | 3.822 | 0.549 | 25144 | 99.8 |
| end | Split | 3.487 | 0.601 | 25216 | 99.8 |
| calgary | threebank | 6.247 | 0.521 | 25332 | 99.7 |
| calgary | Split | 6.631 | 0.490 | 25312 | 99.7 |

All 276 decoded files matched. Median times changed by +0.46%,
−8.78% and +6.15%. Four pairs per panel stayed within 10%.
The distributions overlap. Keep the frozen Split build for
full validation without claiming a speed advantage.

## 5. Full enwik9

[RFC 0394](../../docs/rfcs/0394-full-calibration.md) uses the
[RFC 0391 protocol](2026-12-30-asymmetric.md#5-full-enwik9)
with DS93 and RS93. Use the same native encoder (4,735,200
bytes) and fused decoder (2,521,976 bytes), system Python
3.13.5, TAK_WIDE_SPLIT=1 and two workers. Reserve 28 MB for
encode control and 40 MB for decode control. Limit each model
to 480 MB, the forward sorter to 972 MB and the inverse sorter
and expansion to 960 MB. Cap output at one billion bytes.

Include sorted digest checks in the clocks and compare restored
bytes outside them. Report peak child RSS and total child CPU.
Sample disk use every 10 ms including output and counting each
inode once. Sampling can miss peaks. Include all framing and
dictionary bytes. No encoder search.
[Full log](../../benchmarks/reports/raw/2026-12-30-full-calibration.txt).

| Stream | Bytes | Seconds | MB/s | Peak child KiB | CPU % |
| --- | ---: | ---: | ---: | ---: | ---: |
| Dt90, prior | 161153560 | 1558.98/886.24 | 0.641/1.128 | 938028/827936 | 138.3/164.0 |
| DS93 | 161152018 | 1448.86/747.62 | 0.690/1.338 | 938016/827920 | 134.6/166.5 |

Both sorted digests matched Dt90. The restored hash matched
enwik9 and cmp verified all 1,000,000,000 bytes. DS93 saved
1,542 bytes (0.00096%). Encoding took 7.1% less time and
decoding 15.6% less in separate single trials. These timings
cannot establish a speed advantage. The smaller repeated
comparisons showed mixed results.

Entropy decoding took 525.74 seconds and peaked at 185,312 KiB.
The inverse sorter set the overall decoder peak. Sampled lengths
reached 904,140,735 bytes on encode and 1,000,280,960 on decode.
Allocated peaks reached 908,390,400 and 1,000,288,256 bytes.

Use the [same piece accounting](2026-12-30-admission.md#61-where-did-the-size-change).
The 376-byte prefixes matched outside the two method IDs. All
eight length words and payloads consumed each file exactly.
Framing adds 408 bytes.

| Piece | Dt90 | DS93 | DS93 minus Dt90 |
| ---: | ---: | ---: | ---: |
| 1 | 24265336 | 24265167 | -169 |
| 2 | 40840358 | 40840119 | -239 |
| 3 | 19989624 | 19989379 | -245 |
| 4 | 20813155 | 20812947 | -208 |
| 5 | 17575058 | 17574866 | -192 |
| 6 | 15138314 | 15138080 | -234 |
| 7 | 18288232 | 18288004 | -228 |
| 8 | 4243075 | 4243048 | -27 |
| With framing | 161153560 | 161152018 | -1542 |

Retain DS93 as the experimental enwik9 size record. All
eight pieces shrank. The full comparison measures the combined
effect of calibration and splitting. Only the smaller panels
isolate the split from Pooled. The rank-two state was unchanged.
This result provides no evidence for increasing tensor rank.

## 6. Targets and next test

Beating [ZPAQ max6](../../benchmarks/reports/2026-12-14-max6.md)
on enwik9 needs 18,899,414 fewer bytes. Reaching M3 below
130,000,000 bytes needs 31,152,019. [Calgary AUTO11](2026-12-17-lags.md)
remains 660,063 bytes at 0.203/0.208 MB/s and 217,660/216,764
KiB, 54,455 bytes ahead of max6. That record was not rerun.

Next check whether the residual differs with the number of
eligible three-run observations. Compare a support split
against the same number of cells partitioned by a fixed
alternating schedule. Keep the online estimator and original
training probabilities identical to isolate the feature.
