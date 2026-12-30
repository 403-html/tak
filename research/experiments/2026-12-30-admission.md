# Which contexts need a full history?

## 1. Admission and fallback

[Farbank](2026-12-30-sharing.md) stores eight successor
observations per histogram row. It also keeps the newest
successor and singleton flag in a separate five-byte slot.
[RFC 0379](../../docs/rfcs/0379-history-admission.md) tests
whether the slot can stand in for the row until a context
recurs. Compare two independent changes. Repeatonly waits for
a second observation before inserting a long row. Fallback
supplies a single observation to the mixer on a histogram miss
when a forecast exists. Combined uses both changes.

| Method | Development bytes saved | Endpoint bytes saved | Calgary bytes saved |
| --- | ---: | ---: | ---: |
| fallback | 6 | 0 | −2 |
| repeatonly | 23 | 0 | 1 |
| combined | 38 | 1 | 1 |

The combination saved nine more development bytes than the
sum of the isolated changes. Its endpoint decode took 3.840 s
against 3.346 s for farbank, a 14.8% penalty. Reject under
the original 10% time gate. The one-byte transfer savings
do not establish a general compression advantage.

## 2. Nine bits for eight flags and a count

[RFC 0380](../../docs/rfcs/0380-history-count.md) exploits the
fact that unused flag bits carry no information. For a count
n from zero through eight there are 2^n flag strings. The
sum is 511. Use the high bit of the 32-bit tag word for a full
row and the existing byte for all eight flags. On partial rows
the leading one in the flag byte marks the count. For example,
three flags 101 are stored as 00001101. A shift that removes
the marker sets the full bit. The empty representation is zero.

This leaves 31 tag bits at unchanged 13-byte row size. The
40-bit product now needs only nine set bits. Thus 512 paired
sets can distinguish every key. The copy cache still uses
28 tag bits. The test inserts every ten-bit sequence into
the same two slots and checks each prefix through saturation
and replacement. All 23 sentinel hashes matched farbank.
This establishes equivalence on those inputs. The encoding
alone does not reduce allocation or stream size.

## 3. Trading rows for forecasts

[RFC 0381](../../docs/rfcs/0381-forecast-budget.md) keeps
1,024 long rows. All table bytes include tags, counts,
observations, singleton flags and the entire copy cache.
Admission reuses the previous lookup without a separate
frequency table.

| Method | Entries per short bank | Copy entries | Admission and fallback | Table bytes |
| --- | ---: | ---: | --- | ---: |
| standardcopy | 1536 | 32768 | off | 217088 |
| recurrent | 1536 | 32768 | on | 217088 |
| widecopy | 1536 | 51200 | off | 309248 |
| extendedcopy | 1536 | 51200 | on | 309248 |
| baselinecopy | 1024 | 18432 | off | 132096 |
| modest | 1024 | 18432 | on | 132096 |

Selective admission saved 42 development bytes with either
forecast capacity. Increasing the cache saved 33 bytes with
either admission rule. The effects added exactly on this
panel. Extendedcopy saved 46 bytes against farbank. It tied
the endpoint sum and grew one byte across Calgary. Modest
saved 80 bytes against slimshort but cost one byte on the
endpoints and tied across Calgary. Neither passed both
transfer gates. Keep both original pilot baselines.

## 4. Measured streams

[Raw screening data](../../benchmarks/reports/raw/2026-12-30-admission.tsv).
Each row sums physical bytes and wall time by panel. Each
pair reports encode/decode. Use decimal MB, peak child RSS
and CPU percentage of one core. Model executable bytes
exclude the common 4,129,192-byte sorter and Python controller.
One pass per arm, no search. Trials 96, 97 and 98 appear
in sequence with fresh controls in trial 98. These single
passes are screening measurements.

| Method | Panel | Bytes | Seconds | MB/s | Peak KiB | CPU % | Model bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| farbank | dev | 946102 | 6.582/5.916 | 0.912/1.014 | 27100/27204 | 99.8/99.9 | 4735432 |
| fallback | dev | 946096 | 6.405/5.967 | 0.937/1.006 | 27240/27044 | 99.8/99.8 | 4735032 |
| repeatonly | dev | 946079 | 7.207/6.779 | 0.832/0.885 | 27304/27096 | 99.9/99.8 | 4735088 |
| combined | dev | 946064 | 6.401/5.958 | 0.937/1.007 | 27228/27084 | 99.8/99.8 | 4735112 |
| farbank | end | 520465 | 3.271/3.346 | 0.641/0.627 | 26016/25924 | 99.8/99.8 | 4735432 |
| fallback | end | 520465 | 3.319/3.504 | 0.632/0.598 | 26028/25900 | 99.9/99.9 | 4735032 |
| repeatonly | end | 520465 | 3.920/4.300 | 0.535/0.488 | 25944/25928 | 99.6/99.8 | 4735088 |
| combined | end | 520464 | 4.109/3.840 | 0.510/0.546 | 26052/25928 | 99.7/99.7 | 4735112 |
| farbank | calgary | 785151 | 7.235/6.539 | 0.449/0.497 | 25412/25300 | 99.6/99.8 | 4735432 |
| fallback | calgary | 785153 | 6.897/6.553 | 0.471/0.496 | 25416/25296 | 99.8/99.7 | 4735032 |
| repeatonly | calgary | 785150 | 6.200/5.969 | 0.524/0.545 | 25300/25416 | 99.8/99.8 | 4735088 |
| combined | calgary | 785150 | 6.479/6.348 | 0.502/0.512 | 25388/25448 | 99.8/99.8 | 4735112 |
| sentinel | dev | 946102 | 6.916/6.949 | 0.868/0.863 | 27220/27120 | 99.8/99.8 | 4735408 |
| sentinel | end | 520465 | 3.346/3.692 | 0.627/0.568 | 25944/25900 | 99.9/99.8 | 4735408 |
| sentinel | calgary | 785151 | 6.549/6.535 | 0.496/0.498 | 25300/25296 | 99.8/99.7 | 4735408 |
| farbank | dev | 946102 | 6.451/6.539 | 0.930/0.918 | 27304/27176 | 99.6/99.2 | 4735432 |
| standardcopy | dev | 946131 | 6.503/6.468 | 0.923/0.928 | 27204/27204 | 99.5/99.9 | 4734960 |
| recurrent | dev | 946089 | 6.853/6.414 | 0.875/0.935 | 27100/26984 | 99.5/99.8 | 4735104 |
| widecopy | dev | 946098 | 6.406/6.320 | 0.937/0.949 | 27332/27180 | 99.9/99.7 | 4734992 |
| extendedcopy | dev | 946056 | 6.294/6.312 | 0.953/0.951 | 27332/27104 | 99.8/99.9 | 4735072 |
| slimshort | dev | 946229 | 6.769/6.587 | 0.886/0.911 | 26956/26924 | 99.8/99.8 | 4731336 |
| baselinecopy | dev | 946196 | 6.856/6.498 | 0.875/0.923 | 27180/26924 | 99.8/99.7 | 4735024 |
| modest | dev | 946149 | 6.385/6.634 | 0.940/0.904 | 27040/27076 | 99.7/99.8 | 4735072 |
| farbank | end | 520465 | 3.622/3.797 | 0.579/0.552 | 26052/25836 | 99.7/99.6 | 4735432 |
| extendedcopy | end | 520465 | 4.003/3.789 | 0.524/0.554 | 25932/25828 | 99.6/99.8 | 4735072 |
| slimshort | end | 520464 | 3.517/3.652 | 0.596/0.574 | 25816/25772 | 99.8/99.8 | 4731336 |
| modest | end | 520465 | 3.515/3.754 | 0.597/0.559 | 25924/25668 | 99.8/99.8 | 4735072 |
| farbank | calgary | 785151 | 6.700/6.420 | 0.485/0.506 | 25300/25388 | 99.5/99.8 | 4735432 |
| extendedcopy | calgary | 785152 | 6.682/6.442 | 0.487/0.505 | 25388/25292 | 99.7/99.7 | 4735072 |
| slimshort | calgary | 785148 | 5.985/5.663 | 0.543/0.574 | 25036/25124 | 99.8/99.9 | 4731336 |
| modest | calgary | 785148 | 6.101/5.917 | 0.533/0.550 | 25132/25048 | 99.8/99.9 | 4735072 |

### 4.1. Direct comparison with the full profile

[RFC 0382](../../docs/rfcs/0382-dense-comparison.md) asks
a separate question after screening. Dense emits the same
streams as the current full Dp78 profile. The comparison
is exploratory because the earlier results were known.
It does not reverse the failed farbank comparison.

Use the same launcher with [dense](2026-12-29-budget.md)
then extendedcopy. Check their hashes against the original
measurements. Record [fresh complete streams](../../benchmarks/reports/raw/2026-12-30-dense.tsv).

| Method | Panel | Bytes | Seconds | MB/s | Peak KiB | CPU % | Model bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| dense | dev | 946061 | 7.487/6.997 | 0.801/0.858 | 29388/29380 | 99.8/99.9 | 4731488 |
| extendedcopy | dev | 946056 | 6.726/6.542 | 0.892/0.917 | 27336/27092 | 99.9/99.9 | 4735072 |
| dense | end | 520473 | 3.880/3.683 | 0.540/0.569 | 28120/28068 | 99.9/99.9 | 4731488 |
| extendedcopy | end | 520465 | 3.407/3.749 | 0.616/0.559 | 26028/25824 | 99.9/99.9 | 4735072 |
| dense | calgary | 785153 | 7.686/6.927 | 0.423/0.469 | 27564/27588 | 99.8/99.8 | 4731488 |
| extendedcopy | calgary | 785152 | 7.178/6.692 | 0.453/0.486 | 25304/25324 | 99.7/99.9 | 4735072 |

Encode both once more per input. Verify the stream hashes.
Reuse each artifact. Warm up once with dense first. Reverse
the order on each of five measured passes. Finish one
method per panel before switching. Report median total
decode time, throughput at that median, highest measured
RSS and median CPU after warm-up.
[Raw timings](../../benchmarks/reports/raw/2026-12-30-dense-decode.tsv)
include pass zero.

| Panel | Decoder | Seconds | MB/s | Peak KiB | CPU % |
| --- | --- | ---: | ---: | ---: | ---: |
| dev | dense | 6.790 | 0.884 | 29384 | 99.8 |
| dev | extendedcopy | 6.309 | 0.951 | 27204 | 99.8 |
| end | dense | 3.623 | 0.579 | 28100 | 99.9 |
| end | extendedcopy | 3.572 | 0.587 | 25888 | 99.8 |
| calgary | dense | 6.344 | 0.513 | 27588 | 99.8 |
| calgary | extendedcopy | 6.269 | 0.519 | 25416 | 99.8 |

Extendedcopy saved five development bytes, eight endpoint
bytes and one Calgary byte versus dense. All 46 direct checks
and 276 repeated file comparisons passed. Decoder peak RSS
fell by 2,180, 2,212 and 2,172 KiB respectively. All 15 pairs
met the time gate. The median fell 7.09%, 1.41% and 1.18%.
These clocks overlap. The memory difference is more reliable.
Advance the frozen build to full validation against Dp78.

## 5. Reproduction

Use 849359d on Linux 6.18.64 x86-64, AMD EPYC 9V74, two CPU
quota, Rust 1.85.0 and Python 3.12.14. Follow the [farbank
build](2026-12-30-sharing.md#5-reproduction) through patch
0376. In separate trees apply one additional patch before
changing markers. Use the original farbank and slimshort
controls from trials 94 and 95.

| Trial | Methods | Additional patch |
| --- | --- | --- |
| 96 | fallback repeatonly combined | [0379](2026-12-30-0379.patch) |
| 97 | sentinel | [0380](2026-12-30-0380.patch) |
| 98 | standardcopy recurrent widecopy extendedcopy baselinecopy modest | [0381](2026-12-30-0381.patch) |

Keep f94 for sentinel. Otherwise concatenate the initial of
the method and the two trial digits. Use each method name as
the final cfg. These are private builds. The patches include
tests for admission, exact tags, saturation and replacement.

```bash
sed -i "s/Dg58/D$suffix/g;s/Rg58/R$suffix/g" token_sort.rs wide_runs.py
rustc --edition 2024 -O -C target-cpu=native --cfg gradient_short --cfg plain --cfg persist --cfg paired --cfg farbank --cfg "$method" block_run_model.rs -o model
rustc --edition 2024 -O compact_sort.rs -o sort
```

Use the farbank pilot launcher with TAK_WIDE_SPLIT=1 and split
threshold zero. Use one worker and 1,000,000,000 address bytes
per process. Limit output to the exact input length. Measure
subprocess wall time with a monotonic clock and CPU and peak RSS
with wait4. Compare restored bytes outside the clock. Development
uses three 2 MB windows at offsets 100, 500 and 900 million
bytes in enwik9. Transfer uses the first and last MiB then
18 Calgary files in filename order. These are familiar panels
and do not constitute fresh blind validation.

## 6. Full enwik9

[RFC 0383](../../docs/rfcs/0383-full-admission.md) uses the
exact trial 98 extendedcopy encoder and a second build with
-C codegen-units=1 -C lto=fat for decode. Use De98 and Re98.
Follow the [Dp78 full procedure](2026-12-29-support.md#5-full-enwik9)
with the portable forward sorter, native inverse sorter, two
workers and TAK_WIDE_SPLIT=1. Use /usr/bin/python3 -S for
wide_encode and /usr/bin/python3 for wide_decode. Use paths
and a 1,000,000,000-byte output cap.

Reserve 28 MB for the encode controller and 40 MB for decode.
Allow 972 MB for sorting, 960 MB for inverse and in-place
expansion and 480 MB per model process. Report maximum child
RSS and CPU totals from resource usage. Include sorted-column
hash checks in wall time. Compare all restored bytes outside
the clock. Sample disk lengths and allocated bytes every 10 ms,
including the destination, excluding existing inputs and
counting each hard link group once. Sampling can miss peaks.
The encoder and decoder executables occupy 4,735,072 and
2,517,880 bytes respectively, separate from the stream.
Count all framing, dictionary and checksum bytes. No search.

[Full run log](../../benchmarks/reports/raw/2026-12-30-full-admission.txt).
The system Python version was 3.13.5. Both sorted hashes matched
Dp78. The restored SHA-256 matched the input and cmp passed on
all 1,000,000,000 bytes.

| Stream | Bytes | Seconds | MB/s | Peak child KiB | CPU % |
| --- | ---: | ---: | ---: | ---: | ---: |
| Dp78, previous run | 161154235 | 1402.99/773.57 | 0.713/1.293 | 938292/827976 | 137.8/167.3 |
| De98 | 161160620 | 1361.85/764.02 | 0.734/1.309 | 938016/827816 | 135.6/166.4 |

Reject De98 for size. It added 6,385 bytes (0.00396%).
Encoding took 41.14 seconds less and decoding took 9.55
seconds less. These single runs cannot establish a speedup.
Entropy decoding took 538.31 seconds and peaked at 184,948 KiB,
down 4,224 KiB from Dp78. The inverse sorter dominated overall
decoder RSS. Its peak fell by only 160 KiB.

Sampled file lengths including output reached 906,237,531 bytes
during encode and 1,000,280,960 during decode. Allocated peaks
were 908,341,248 and 1,000,288,256 bytes respectively.

### 6.1. Where did the size change?

The two sorted columns have the same digest. Compare the first
376 bytes of each stream excluding method IDs at offsets 0 and
356. They match, including the dictionary, primary index and
checksums. From offset 376 read a little-endian u32 length,
skip that many bytes and repeat eight times. Both cursors
finish at EOF. The length words take another 32 bytes.

| Piece | Dp78 payload | De98 payload | Change in bytes |
| ---: | ---: | ---: | ---: |
| 1 | 24265442 | 24265733 | +291 |
| 2 | 40840363 | 40841567 | +1204 |
| 3 | 19989676 | 19995009 | +5333 |
| 4 | 20813358 | 20813103 | -255 |
| 5 | 17575204 | 17575017 | -187 |
| 6 | 15138382 | 15138354 | -28 |
| 7 | 18288323 | 18288213 | -110 |
| 8 | 4243079 | 4243216 | +137 |

The first three pieces grew by 6,828 bytes. Even free selection
of the shorter payload on every piece could save at most 580
bytes against Dp78 here. This upper bound ignores signaling and
the cost of trying both models. It is not a measured hybrid.

## 7. Isolating the third piece

[RFC 0384](../../docs/rfcs/0384-piece-admission.md) tests the
largest loss after inspecting the breakdown. Save the third
piece during De98 decode. This extra 125 MB diagnostic copy
took 0.56 s of concurrent I/O. It is outside the codec disk
totals and may affect decode timing. Use the trial 98 native
builds. Run the two arms concurrently once, one worker each,
under a 480,000,000-byte address limit each. For each model run

```bash
./model encode-rmg-slice third 0 125000000 >piece
./model decode-rmg-slice piece 0 "$(wc -c <piece)" 125000000 >decoded
cmp third decoded
```

| Method | Payload bytes | Seconds | MB/s | Peak KiB | CPU % |
| --- | ---: | ---: | ---: | ---: | ---: |
| extendedcopy | 19995009 | 150.30/131.06 | 0.832/0.954 | 165480/165500 | 99.6/99.6 |
| widecopy | 19995624 | 149.79/132.03 | 0.835/0.947 | 165508/165548 | 99.6/99.5 |

Both restored all 125,000,000 bytes. Extendedcopy reproduced
the exact payload at offset 65,107,688. See the [raw checks](../../benchmarks/reports/raw/2026-12-30-full-admission.txt).
Turning off admission and fallback added 615 bytes. Reject
the hypothesis that these decisions explain half the loss.
They recovered part of a 5,948-byte deficit at this capacity.
These timings cover entropy coding only.

Next hold admission, the short banks and 51,200 forecasts
fixed. Increase only the long histogram from 1,024 to 8,192
entries. This costs 93,184 bytes per worker. Test whether it
recovers half the third-piece loss before repeating the
complete panel comparisons. The three windows missed the
full regression. Include a large sorted piece in screening.

## 8. Distance to the targets

[Full Dp78](2026-12-29-support.md#5-full-enwik9) remains
161,154,235 bytes at 0.713/1.293 MB/s and 938,292/827,976 KiB.
Beating [ZPAQ max6](../../benchmarks/reports/2026-12-14-max6.md)
requires 18,901,631 fewer bytes. M3 needs 31,154,236.
[Calgary AUTO11](2026-12-17-lags.md) remains 660,063 bytes
at 0.203/0.208 MB/s and 217,660/216,764 KiB, 54,455 bytes
ahead of max6. Dp78 and AUTO11 are prior measurements.
