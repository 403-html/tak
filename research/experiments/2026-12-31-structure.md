# Which decisions benefit from calibration?

## 1. Rank and length

[RFC 0399](../../docs/rfcs/0399-rank-length.md) separates
the two parts of the final DB96 correction. Keep the
[DS93](2026-12-30-calibration.md) copy calibration throughout.
Use the same 512 cells in each partial arm. Rank applies the
second correction only when the group index is below 16.
Length uses the other groups. Neither change alters the
underlying predictor training. Split is the original DS93
reference. Bins is [DB96](2026-12-31-support.md).

| Bytes saved over Split | Development | Endpoints | Calgary |
| --- | ---: | ---: | ---: |
| Rank | 134 | 52 | 100 |
| Length | 156 | 80 | 94 |
| Bins | 291 | 132 | 192 |
| Joint minus sum | +1 | 0 | −2 |

Keep both. Neither partial arm reached 95% of the joint gain
on any panel. The separate groups have independent updates.
The arithmetic coder emits whole bytes, so physical sizes
need not add exactly. Contributions vary by file. On Calgary
geo, rank alone saved 45 bytes of 47 and length saved two.
On book2, rank saved ten and length saved twenty. The joint
saving was 29. These files already belonged to the benchmark.

## 2. Feature energy

[RFC 0400](../../docs/rfcs/0400-gradient-energy.md) tests
whether high-energy feature vectors cause overly large changes
to the online linear predictors. Before rounding and clipping,
an update moves the next score for the same vector by

```text
delta = error * sum(x[i]^2) / 2^30
```

The weight update divides by 2^14 and the dot product divides
by 2^16. Limit caps the energy factor at 2^24. Tight uses
2^22. Both scale the signed error with integer division toward
zero before applying the existing training rule. Half divides
the error by two regardless of the vector. All three keep the
DB96 correction and rank-two transition rules fixed.

Half added 2,095 development bytes. Limit added 24 and Tight
added 1,119. Every arm lost on all three windows. Reject
these update limits and keep the original training rule.

## 3. Recent run patterns

[RFC 0401](../../docs/rfcs/0401-run-residuals.md) applies a
third correction after DB96. Each of the 32 decision groups
uses 256 cells of 16 bytes each. Total cell storage grows
by 131,072 bytes per worker. The new layer uses the same
integer estimator as DB96. Its input is the final DB96
probability of zero. It updates only after coding the bit.
Keep all earlier model updates unchanged.

Use one of four keys. Cycle uses the decision index within
the group modulo 256. Runs packs the last four completed
run lengths, newest in the low bits. Each occupies two bits
with value min(3, floor(log2(length))). Front uses the front
symbol of the current decision. Errors packs eight previous
DB96 mistakes in the group. Predict zero on ties. Start all
histories at zero. These features require no transmitted data.

With an initial variance equivalent to 16 fair decisions,
Cycle added 2,036 bytes. Runs added 300, Front added 904
and Errors added 1,563. None beat DB96. The rotating
control shows the cost of splitting observations without
an informative key.

[RFC 0402](../../docs/rfcs/0402-residual-shrinkage.md)
repeats Runs and Cycle with a larger initial variance for
the third correction. Each fair decision contributes 2^22.
Middle and Phase start at 2^30. Guard and Wheel start at
2^34. Only Middle and Guard use the run key.

Middle saved 296 development bytes and Guard saved 245.
Their rotating controls added 456 and 10 bytes respectively.
The matched advantage therefore fell from 752 to 255 bytes
as the prior grew. Select Middle. It saved 176 endpoint bytes
and 262 Calgary bytes over DB96. Phase added 270 and 290.
The results support conditioning on recent run lengths.
They do not isolate any benefit from tensor computation.

## 4. Reproduction and costs

Use 328a3ae and the [DB96 build](2026-12-31-support.md#4-reproduction)
on Linux 6.18.64 x86-64, AMD EPYC 9V74, two CPU quota,
Rust 1.85.0 and Python 3.12.14. Apply each patch separately
to the reconstructed Bins tree. Retain all flags including
divided and bins. Append one cfg from the table. In
token_sort.rs and wide_runs.py replace the B96 part of
DB96 and RB96 with the arm initial and two trial digits.
Keep existing control binaries and markers.

| Trial | Arm and extra cfg | Patch |
| --- | --- | --- |
| 99 | Rank rank_only, Length length_only | [0399](2026-12-31-0399.patch) |
| 00 | Half half_step, Limit limit_step, Tight tight_step | [0400](2026-12-31-0400.patch) |
| 01 | Cycle cycle_key, Runs run_key, Front front_key, Errors miss_key | [0401](2026-12-31-0401.patch) |
| 02 | Phase phase_middle, Middle run_middle, Wheel phase_guard, Guard run_guard | [0402](2026-12-31-0402.patch) |

Use the same pilot procedure as DB96. Use one worker and
1 GB per process. Limit output to the exact input length.
Use 2 MB at each of offsets 100, 500 and 900 million in
enwik9 for development. Check transfer on the first and
last MiB and 18 Calgary files in filename order. These
panels have been used before. Include all framing and
dictionary bytes. No candidate search.

[Raw screening data](../../benchmarks/reports/raw/2026-12-31-structure.tsv)
cover one pass per row in trial order. Trials 00, 01 and
02 each begin with a new Bins development pass. Sum
monotonic wall times and child CPU times. Use wait4 for
peak child RSS and CPU relative to one core. Pairs list
encode then decode. Model bytes exclude the common sorter
and controller. Compare exact output outside the clock.

| Model | Panel | Bytes | Seconds | MB/s | Peak KiB | CPU % | Model bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Split | dev | 946015 | 6.375/6.337 | 0.941/0.947 | 27588/27564 | 99.7/99.8 | 4735200 |
| Bins | dev | 945724 | 6.917/6.720 | 0.867/0.893 | 27692/27484 | 99.7/99.7 | 4740376 |
| Rank | dev | 945881 | 6.772/6.225 | 0.886/0.964 | 27708/27484 | 99.8/99.9 | 4740288 |
| Length | dev | 945859 | 7.048/6.930 | 0.851/0.866 | 27596/27564 | 99.8/99.9 | 4740376 |
| Split | end | 520466 | 3.469/3.485 | 0.605/0.602 | 26324/26272 | 99.7/99.8 | 4735200 |
| Bins | end | 520334 | 3.545/3.666 | 0.592/0.572 | 26440/26344 | 99.8/99.8 | 4740376 |
| Rank | end | 520414 | 3.520/3.615 | 0.596/0.580 | 26444/26276 | 99.7/99.8 | 4740288 |
| Length | end | 520386 | 3.356/3.328 | 0.625/0.630 | 26472/26196 | 99.8/99.8 | 4740376 |
| Split | calgary | 785145 | 6.588/6.708 | 0.494/0.485 | 25688/25692 | 99.6/99.8 | 4735200 |
| Bins | calgary | 784953 | 7.028/6.398 | 0.463/0.508 | 25680/25684 | 99.7/99.7 | 4740376 |
| Rank | calgary | 785045 | 7.070/6.519 | 0.460/0.499 | 25800/25788 | 99.7/99.8 | 4740288 |
| Length | calgary | 785051 | 6.796/6.525 | 0.478/0.498 | 25684/25772 | 99.9/99.7 | 4740376 |
| Bins | dev | 945724 | 6.399/6.328 | 0.938/0.948 | 27692/27624 | 99.8/99.7 | 4740376 |
| Half | dev | 947819 | 6.393/6.293 | 0.939/0.954 | 27708/27564 | 99.9/99.8 | 4740384 |
| Limit | dev | 945748 | 7.130/6.816 | 0.842/0.880 | 27708/27592 | 99.8/99.9 | 4740464 |
| Tight | dev | 946843 | 6.822/6.919 | 0.880/0.867 | 27752/27564 | 99.7/99.8 | 4740456 |
| Bins | dev | 945724 | 6.743/6.618 | 0.890/0.907 | 27604/27556 | 99.8/99.5 | 4740376 |
| Cycle | dev | 947760 | 7.350/6.699 | 0.816/0.896 | 27824/27596 | 99.8/99.8 | 4744496 |
| Runs | dev | 946024 | 7.093/7.130 | 0.846/0.842 | 27856/27696 | 99.7/99.8 | 4744664 |
| Front | dev | 946628 | 6.711/6.473 | 0.894/0.927 | 27712/27696 | 99.8/99.5 | 4744552 |
| Errors | dev | 947287 | 6.757/6.355 | 0.888/0.944 | 27824/27684 | 99.8/99.9 | 4744680 |
| Bins | dev | 945724 | 6.672/6.656 | 0.899/0.901 | 27752/27552 | 99.8/99.7 | 4740376 |
| Phase | dev | 946180 | 6.961/6.382 | 0.862/0.940 | 27740/27608 | 99.8/99.8 | 4744712 |
| Middle | dev | 945428 | 6.626/6.490 | 0.905/0.925 | 27852/27728 | 99.8/99.7 | 4744680 |
| Wheel | dev | 945734 | 6.852/6.482 | 0.876/0.926 | 27836/27556 | 99.9/99.7 | 4744672 |
| Guard | dev | 945479 | 7.981/7.417 | 0.752/0.809 | 27840/27696 | 99.7/99.9 | 4744688 |
| Bins | end | 520334 | 3.527/3.801 | 0.595/0.552 | 26412/26312 | 99.7/99.7 | 4740376 |
| Phase | end | 520604 | 3.468/3.439 | 0.605/0.610 | 26544/26444 | 99.7/99.8 | 4744712 |
| Middle | end | 520158 | 3.587/3.582 | 0.585/0.585 | 26604/26476 | 99.9/99.4 | 4744680 |
| Bins | calgary | 784953 | 6.660/6.380 | 0.488/0.510 | 25772/25772 | 99.6/99.8 | 4740376 |
| Phase | calgary | 785243 | 6.904/6.345 | 0.471/0.512 | 25920/25696 | 99.8/99.6 | 4744712 |
| Middle | calgary | 784691 | 6.831/6.586 | 0.476/0.494 | 25904/25812 | 99.8/99.9 | 4744680 |

## 5. Repeated decoding

All 194 paired screens restored the exact bytes. All Bins
and Split control artifacts matched the prior digests.
Rebuild Bins and Middle for decode with additional flags
`-C codegen-units=1 -C lto=fat`. Use the native encoders and
check each artifact hash against the screen. Alternate
starting arm on each pass. Discard pass zero for timing.
Take medians over five panel sums and peak RSS over those
passes. The [raw observations](../../benchmarks/reports/raw/2026-12-31-structure-decode-02.tsv)
include warmups. All 276 restorations matched.

| Panel | Model | Seconds | MB/s | Peak KiB | CPU % |
| --- | --- | ---: | ---: | ---: | ---: |
| dev | Bins | 6.358 | 0.944 | 26872 | 99.8 |
| dev | Middle | 6.371 | 0.942 | 26944 | 99.8 |
| end | Bins | 3.792 | 0.553 | 25132 | 99.9 |
| end | Middle | 3.871 | 0.542 | 25304 | 99.8 |
| calgary | Bins | 6.357 | 0.511 | 25336 | 99.8 |
| calgary | Middle | 6.639 | 0.490 | 25432 | 99.8 |

Median time rose 0.2%, 2.1% and 4.4% respectively. Each
of the 15 measured pairs stayed within 10%. Two Calgary
files grew by one and two bytes. Sixteen shrank.

RFC 0400 initially failed a fixed vector check. Its shared
training change also affects SplitJoint and RankMass in
those private builds. The patch now pins their separate
vectors as well as RankSwitch. No measured encoder changed.

## 6. Full enwik9

[RFC 0403](../../docs/rfcs/0403-full-runs.md) tests DM02
with RM02 inside. Use the [DB96 procedure](2026-12-31-support.md#6-full-enwik9)
with native Middle (4,744,680 bytes), its fused decoder
(2,522,552 bytes), system Python 3.13.5, TAK_WIDE_SPLIT=1
and two workers. Use decimal MB and the same 1 GB stage
budget. Reserve 28 MB for the encode controller and 40 MB
for decode. Limit each entropy worker to 480 MB. Allow
972 MB for forward sorting and 960 MB for inverse sorting
and expansion. Limit output to 1,000,000,000 bytes.

Count every stream byte. Exclude executables. No selection.
Include sorted digest scans in the clocks. Report total
child CPU relative to one core and the largest child RSS.
Sample disk every 10 ms including output, counting each
inode once. Sampling can miss peaks.
[Full log](../../benchmarks/reports/raw/2026-12-31-full-runs.txt).

| Stream | Bytes | Seconds | MB/s | Peak child KiB | CPU % |
| --- | ---: | ---: | ---: | ---: | ---: |
| DB96, prior | 161071045 | 1269.87/696.71 | 0.787/1.435 | 938084/827820 | 135.6/167.9 |
| DM02 | 161029545 | 1496.41/835.09 | 0.668/1.197 | 938060/827820 | 139.3/168.9 |

Both sorted digests matched DB96. Outside the clock, cmp
verified every restored byte. The restored SHA-256 matched
enwik9. DM02 saved 41,500 bytes (0.0258%). Encoding took
17.8% longer and decoding took 19.9% longer. Both stayed
within the 25% gate. These separate single trials cannot
isolate the cost of the new correction.

Entropy decoding took 597.69 seconds at 185,440 KiB peak.
The inverse sorter set the overall decoder peak. Sampled
logical sizes reached 908,381,552 and 1,000,280,960 bytes.
Allocated peaks reached 908,390,400 and 1,000,288,256 bytes.

Both 376-byte prefixes matched outside the two identifiers.
Read eight little-endian 32-bit lengths, each followed by
its payload. Both streams ended exactly after piece eight.
Framing totals 408 bytes.

| Piece | DB96 | DM02 | DM02 minus DB96 |
| ---: | ---: | ---: | ---: |
| 1 | 24250793 | 24244881 | -5912 |
| 2 | 40803755 | 40791129 | -12626 |
| 3 | 19978870 | 19974986 | -3884 |
| 4 | 20806614 | 20801204 | -5410 |
| 5 | 17570386 | 17565752 | -4634 |
| 6 | 15134713 | 15131007 | -3706 |
| 7 | 18283383 | 18279005 | -4378 |
| 8 | 4242123 | 4241173 | -950 |
| With framing | 161071045 | 161029545 | -41500 |

## 7. Distance and next experiment

All eight pieces shrank. The reduction covers 0.415% of the
requested 10,000,000 bytes. Reaching 151,071,045 needs
9,958,500 more. Beating [ZPAQ max6](../../benchmarks/reports/2026-12-14-max6.md)
requires 18,776,941 fewer bytes. Reaching M3 below
130,000,000 needs 31,029,546 fewer bytes.

[Calgary AUTO11](2026-12-17-lags.md) remains 660,063 bytes
at 0.203/0.208 MB/s and 217,660/216,764 KiB, 54,455 bytes
ahead of max6. The pilots used another profile. We did
not rerun AUTO11.

Before adding another correction, measure residual coding
cost by run class and decision group. Compare a shared
backoff estimator against Middle on identical histories.
Test whether sparse groups can skip the third lookup
without giving back the gain. This trial provides no
evidence for a larger tensor rank.
