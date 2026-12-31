# Which history should affect confidence?

## 1. Run lengths and current confidence

[RFC 0404](../../docs/rfcs/0404-run-interactions.md) keeps
the final DM02 correction at 256 cells per decision group.
Instead of using all eight bits for four completed run
classes, let the current zero probability select part of
the key. The same run pattern can then produce corrections
of opposite sign. Each arm uses the original DM02 variance
prior, integer update and fixed rank-two copy process.

Let h be the DM02 four-run key, newest two bits at the low
end. Let q be the zero frequency after the first two
corrections and j the group decision count before coding.
Use these indices within each group.

| Arm | Index | Development bytes saved over DM02 |
| --- | --- | ---: |
| Middle | h | 0 |
| Short | h mod 16 | −9 |
| Rotate | h mod 16 + 16 × (j mod 16) | −320 |
| Pair | h mod 16 + 16 × floor(q / 256) | 37 |
| Triple | h mod 64 + 64 × floor(q / 1024) | 92 |

Triple saved 43, 15 and 34 bytes across the three development
windows. Freeze it for transfer. Both endpoints shrank by
23 and 27 bytes respectively. Seventeen Calgary files shrank
and one tied. The total saving there was 126 bytes. Rotate
controls for partitioning Pair. The Triple comparison changes
both resolution and depth, so it cannot isolate either alone.

## 2. Source continuity

[RFC 0405](../../docs/rfcs/0405-source-discontinuity.md)
changes only the transition of the copy process and its
matched controls. Start from Middle independently of Triple.
Store the low two bits of the source run index at bits 38
and 39 of each copy slot. Preserve the 28-bit tag, symbol,
singleton and valid bits. Move phase with the slot. On each
new forecast compare its phase with the previous one plus
one modulo four. Clear history on a missing forecast.

For hot mass h the ordinary transition computes

```text
t = 16 + floor((61440 - 16) × h / 65536)
```

Break uses 16 + floor((t − 16) / 2) on a mismatch. Invert
applies that discount on a match. Both use the rank-two
forward update, multiplying by the observed bit likelihoods
and normalizing before the next transition. Gradient uses the
Break transition with the [matched gradient](../../docs/rfcs/0357-copy-duration.md).
Fixed uses the gradient without a discount. All keep the
same forecast, emissions and arithmetic coder.

Break saved one byte on each of the last two windows but lost
four on the first. Invert added 159 bytes overall. Gradient
and Fixed added 3,577 and 4,069. The discount helped the
gradient more than the posterior. Neither beat Middle.

[RFC 0406](../../docs/rfcs/0406-source-entry.md) tests the
opposite intervention. Keep hot survival fixed. Change both
instances of 16 in the ordinary transition to 256 on exact
adjacency (Exact), modulo-four adjacency (Modulo), or any
two consecutive hits (Both). Adaptive uses Exact's transition
and the matched gradient. Move the transition after lookup
so it can use the current source. Track indices in a separate
51,200-entry u32 array. Each piece contains at most 125 million
runs. No position can overflow. All arms use the same array.

Exact added five development bytes, Modulo added 15, Both
added 50 and Adaptive added 4,089. Stop both source tests
before transfer. Neither result supports a higher rank.

## 3. Reproduction and screening costs

Use 3e42fbe, Linux 6.18.64 x86-64 on AMD EPYC 9V74, a
two-core quota, Rust 1.85.0 and Python 3.12.14. Reconstruct
[Middle](2026-12-31-structure.md#4-reproduction) including
its markers and flags. Apply only the patch for the selected
trial from that tree root. In token_sort.rs and wide_runs.py
replace DM02 and RM02 with D and R followed by the capital
arm initial and trial digits. Keep Middle unchanged. Use
the following additional cfg values.

| Trial | Arm and cfg | Patch |
| --- | --- | --- |
| 04 | Short short_key, Rotate rotate_key, Pair pair_key, Triple triple_key | [0404](2026-12-31-0404.patch) |
| 05 | Break break_phase, Invert invert_phase, Gradient break_grad, Fixed fixed_grad | [0405](2026-12-31-0405.patch) |
| 06 | Exact exact_entry, Modulo mod_entry, Both both_entry, Adaptive entry_grad | [0406](2026-12-31-0406.patch) |

Build in benchmarks/runners with the selected cfg in METHOD.

```bash
rustc --edition 2024 -O -C target-cpu=native --cfg gradient_short --cfg plain --cfg persist --cfg paired --cfg farbank --cfg extendedcopy --cfg threebank --cfg run_middle --cfg divided --cfg bins --cfg "$METHOD" block_run_model.rs -o model
```

Repeat the [DM02 pilot procedure](2026-12-31-structure.md#4-reproduction)
with TAK_WIDE_SPLIT=1, one worker, a decimal GB per process
and exact input length as the output limit. Use three 2 MB
enwik9 windows at 100, 500 and 900 million bytes for development.
Reserve the first and last MiB and all 18 Calgary files in
filename order for transfer. These are familiar panels.

[Raw data](../../benchmarks/reports/raw/2026-12-31-interactions.tsv)
record one preliminary pass per row in trial order. Each
development block starts with a fresh Middle pass. All 85
complete streams restored exactly. Every Middle digest matched
RFC 0402. Count headers, checksums and dictionaries. No search.
Exclude executables. Model bytes omit the common sorter and
controller. Sum monotonic wall times and child CPU. Use wait4
for peak child RSS and CPU percentage relative to one core.
Pairs list encode then decode. Check output outside the clock.

| Model | Panel | Bytes | Seconds | MB/s | Peak KiB | CPU % | Model bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Middle | dev | 945428 | 7.575/7.281 | 0.792/0.824 | 27744/27608 | 99.7/99.7 | 4744680 |
| Short | dev | 945437 | 7.470/7.287 | 0.803/0.823 | 27856/27756 | 99.8/99.7 | 4744688 |
| Rotate | dev | 945748 | 7.556/7.231 | 0.794/0.830 | 27852/27696 | 99.6/99.8 | 4744640 |
| Pair | dev | 945391 | 7.545/7.477 | 0.795/0.802 | 27820/27724 | 99.8/99.8 | 4744680 |
| Triple | dev | 945336 | 7.560/7.221 | 0.794/0.831 | 27896/27724 | 99.7/99.8 | 4744712 |
| Middle | end | 520158 | 4.193/3.800 | 0.500/0.552 | 26452/26444 | 99.7/99.8 | 4744680 |
| Triple | end | 520108 | 3.791/4.011 | 0.553/0.523 | 26572/26444 | 99.8/99.7 | 4744712 |
| Middle | calgary | 784691 | 8.313/7.950 | 0.391/0.409 | 25892/25820 | 99.8/99.7 | 4744680 |
| Triple | calgary | 784565 | 7.810/7.711 | 0.416/0.422 | 25964/25812 | 99.9/99.8 | 4744712 |
| Middle | dev | 945428 | 7.743/8.107 | 0.775/0.740 | 27888/27696 | 99.8/99.8 | 4744680 |
| Break | dev | 945430 | 7.814/7.379 | 0.768/0.813 | 27852/27684 | 99.8/99.8 | 4744704 |
| Invert | dev | 945587 | 7.334/7.044 | 0.818/0.852 | 27652/27612 | 99.9/99.7 | 4744680 |
| Gradient | dev | 949005 | 6.994/7.066 | 0.858/0.849 | 27852/27756 | 99.8/99.8 | 4744664 |
| Fixed | dev | 949497 | 6.880/6.646 | 0.872/0.903 | 27728/27712 | 99.7/99.9 | 4744664 |
| Middle | dev | 945428 | 7.390/6.713 | 0.812/0.894 | 27852/27456 | 99.6/99.8 | 4744680 |
| Exact | dev | 945433 | 7.373/6.778 | 0.814/0.885 | 27868/27944 | 99.7/99.8 | 4744264 |
| Modulo | dev | 945443 | 7.387/6.860 | 0.812/0.875 | 28108/27952 | 99.8/99.7 | 4744224 |
| Both | dev | 945478 | 7.374/6.582 | 0.814/0.912 | 28096/27952 | 99.8/99.9 | 4744272 |
| Adaptive | dev | 949517 | 6.893/6.618 | 0.870/0.907 | 27952/27980 | 99.9/99.9 | 4744216 |

## 4. Repeat decoding

Use the native streams after checking their hashes. Rebuild
both decoders with additional flags `-C codegen-units=1 -C lto=fat`.
Alternate starting arm. Take median panel times and CPU over
five measured passes after one warm-up. Report maximum RSS
across measured passes. All 276 outputs matched byte for byte.
[Raw timings](../../benchmarks/reports/raw/2026-12-31-interactions-decode.tsv)
include warm-ups.

| Panel | Model | Seconds | MB/s | Peak KiB | CPU % |
| --- | --- | ---: | ---: | ---: | ---: |
| dev | Middle | 7.121 | 0.843 | 27000 | 99.8 |
| dev | Triple | 7.091 | 0.846 | 26920 | 99.8 |
| end | Middle | 3.559 | 0.589 | 25308 | 99.8 |
| end | Triple | 3.694 | 0.568 | 25280 | 99.7 |
| calgary | Middle | 6.486 | 0.501 | 25464 | 99.8 |
| calgary | Triple | 6.712 | 0.484 | 25432 | 99.7 |

Median time changed by −0.4%, +3.8% and +3.5%. One individual
Calgary pair exceeded 10% growth. All three medians passed.

## 5. Full enwik9

[RFC 0407](../../docs/rfcs/0407-full-interactions.md)
repeats the [DM02 procedure](2026-12-31-structure.md#6-full-enwik9)
with DT04, inner RT04, native Triple (4,744,712 bytes)
and its fused decoder (2,522,552 bytes). Use system Python
3.13.5, TAK_WIDE_SPLIT=1 and two workers. Reserve 28 MB
for the encode controller and 40 MB for decode. Limit each
entropy worker to 480 MB. Allow 972 MB for forward sorting
and 960 MB for inverse sorting and expansion. Cap output
at 1,000,000,000 bytes.

Count every stream byte. Exclude executables. No search.
Include sorted digest scans in the clocks. Report total
child CPU relative to one core and the largest child RSS.
Sample disk every 10 ms including output and counting each
inode once. Sampling can miss peaks.
[Full log](../../benchmarks/reports/raw/2026-12-31-full-interactions.txt).

| Stream | Bytes | Seconds | MB/s | Peak child KiB | CPU % |
| --- | ---: | ---: | ---: | ---: | ---: |
| DM02, prior | 161029545 | 1496.41/835.09 | 0.668/1.197 | 938060/827820 | 139.3/168.9 |
| DT04 | 161021442 | 1387.78/759.82 | 0.721/1.316 | 938172/827828 | 137.9/168.3 |

Both sorted digests matched DM02. Outside the clock, cmp
verified every restored byte. The restored SHA-256 matched
enwik9. DT04 saved 8,103 bytes (0.0050%). Encoding took
7.3% less time and decoding took 9.0% less in separate
single trials. Repeated pilot times varied in direction.
These results cannot establish a speed advantage.

Entropy decoding took 539.73 seconds at 185,440 KiB peak.
The inverse sorter set the overall decoder peak. Sampled
logical sizes reached 908,381,300 and 1,000,280,960 bytes.
Allocated peaks reached 908,390,400 and 1,000,288,256 bytes.

Both 376-byte prefixes matched outside the two identifiers.
Read eight little-endian 32-bit lengths, each followed by
its payload. Both streams ended exactly after piece eight.
Framing totals 408 bytes.

| Piece | DM02 | DT04 | DT04 minus DM02 |
| ---: | ---: | ---: | ---: |
| 1 | 24244881 | 24242887 | -1994 |
| 2 | 40791129 | 40790896 | -233 |
| 3 | 19974986 | 19973577 | -1409 |
| 4 | 20801204 | 20800040 | -1164 |
| 5 | 17565752 | 17564737 | -1015 |
| 6 | 15131007 | 15130019 | -988 |
| 7 | 18279005 | 18277957 | -1048 |
| 8 | 4241173 | 4240921 | -252 |
| With framing | 161029545 | 161021442 | -8103 |

## 6. Targets and next experiment

DT04 saves 49,603 bytes cumulatively against DB96. Reaching
151,071,045 needs 9,950,397 more. Beating [ZPAQ max6](../../benchmarks/reports/2026-12-14-max6.md)
requires 18,768,838 fewer bytes. Reaching M3 below
130,000,000 requires 31,021,443 fewer bytes.

[Calgary AUTO11](2026-12-17-lags.md) remains 660,063 bytes
at 0.203/0.208 MB/s and 217,660/216,764 KiB, 54,455 bytes
ahead of max6. The pilots used another profile. We did
not rerun AUTO11.

Piece two costs the most bytes but saved only 233. Before
testing more corrections, measure the cost of rank choices
and singleton decisions by piece with the final DT04
probabilities. The older decision counter samples an earlier
forecast. Check whether a reversible change in symbol order
can reduce those costs, including any permutation metadata.
