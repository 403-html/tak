# Which history bank needs the memory?

## 1. Capacity by depth

The copy predictor uses the last five completed run symbols.
Its classical mixer also uses three and four. Each bank holds
pairs of 13-byte entries. A pair shares a set index. Both
entries keep exact tags. Capacities below count entries in
units of 1,024 at depths three, four and five respectively.

[RFC 0371](../../docs/rfcs/0371-history-allocation.md)
changes capacity without changing the address calculation
apart from its width. [RFC 0372](../../docs/rfcs/0372-product-index.md)
uses the top bits of a 40-bit product for the longest bank
and its low 28 bits for the tag. This supports 4,096 sets.
[RFC 0373](../../docs/rfcs/0373-fractional-sets.md) scales
the product by the set count. This gives exact lookup even
when the number of sets is not a power of two.

| Trial | Method | Entries (Ki) | Table bytes | Development bytes versus paired |
| --- | --- | --- | ---: | ---: |
| Control | paired | 32/32/32 | 1277952 | 0 |
| 90 | narrow | 8/8/32 | 638976 | +1 |
| 90 | small | 16/16/32 | 851968 | +2 |
| 90 | lean | 8/8/64 | 1064960 | −55 |
| 90 | wide | 16/16/64 | 1277952 | −52 |
| 91 | index | 8/8/32 | 638976 | +2 |
| 91 | half | 8/8/16 | 425984 | +77 |
| 91 | micro | 8/8/8 | 319488 | +135 |
| 92 | early | 16/8/16 | 532480 | +78 |
| 92 | middle | 8/16/16 | 532480 | +76 |
| 92 | fraction | 12/12/16 | 532480 | +78 |
| 92 | uniformsets | 16/16/16 | 638976 | +76 |

Doubling the long bank from 32 to 64 Ki entries saved 56 bytes
with 8 Ki short banks and 54 with 16 Ki short banks. In contrast,
doubling both short banks changed size by at most three bytes
in trial 90. Neither larger copy bank reached the 95-byte
minimum. Lean also missed the 25% memory reduction requirement.

At fixed 8/8/32 the new indexing rule cost one byte versus
narrow. Under that same rule halving the long bank cost 75
bytes and halving it again cost another 58. At 16 Ki long
entries the three short splits in trial 92 differed by only
two bytes. The long bank is the first place to spend additional
memory on these inputs. It supports both copy and histogram
predictions, so these results cannot isolate a tensor effect.

## 2. Transfer and single-pass results

Narrow, micro and middle passed their pilot transfer gates.
Narrow saved four bytes on the endpoints and cost one across
Calgary. Micro had the same aggregate changes. On Calgary
micro saved two bytes on book1 and one on book2 but added one
on news and three on obj2. Middle saved three endpoint bytes
and added one Calgary byte. These differences are too small
to recommend a change for size.

[Raw screening results](../../benchmarks/reports/raw/2026-12-29-allocation.tsv)
cover 156 complete streams. Every decode matched the input.
All paired hashes matched [trial 89](2026-12-29-paired.md).
One pass per arm. Sum physical bytes and wall time. Report
encode/decode pairs in decimal MB/s, peak child RSS and CPU
percentage of one core. Model executable bytes exclude the
common 4,129,192-byte sorter and Python controller. The
paired row before each transfer candidate is its fresh control.

| Method | Panel | Bytes | Seconds | MB/s | Peak KiB | CPU % | Model bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| paired | dev | 946076 | 6.491/6.236 | 0.924/0.962 | 28240/28100 | 99.7/99.8 | 4731336 |
| small | dev | 946078 | 6.324/6.138 | 0.949/0.978 | 27820/27680 | 99.9/99.9 | 4731344 |
| lean | dev | 946021 | 6.141/5.919 | 0.977/1.014 | 28100/27884 | 99.9/99.8 | 4735400 |
| wide | dev | 946024 | 6.007/6.105 | 0.999/0.983 | 28360/28228 | 99.9/99.8 | 4735432 |
| narrow | dev | 946077 | 6.231/5.936 | 0.963/1.011 | 27436/27468 | 99.7/99.8 | 4731288 |
| index | dev | 946078 | 6.199/5.933 | 0.968/1.011 | 27716/27460 | 99.7/99.7 | 4731376 |
| half | dev | 946153 | 6.533/5.703 | 0.918/1.052 | 27436/27308 | 99.7/99.8 | 4735440 |
| micro | dev | 946211 | 6.605/6.749 | 0.908/0.889 | 27308/27208 | 99.6/99.8 | 4731304 |
| early | dev | 946154 | 6.298/5.849 | 0.953/1.026 | 27592/27460 | 99.4/99.8 | 4731352 |
| middle | dev | 946152 | 5.910/5.790 | 1.015/1.036 | 27476/27500 | 99.9/99.9 | 4731360 |
| fraction | dev | 946154 | 6.128/6.079 | 0.979/0.987 | 27476/27436 | 99.6/99.9 | 4735472 |
| uniformsets | dev | 946152 | 6.233/6.208 | 0.963/0.967 | 27684/27588 | 99.7/99.7 | 4735488 |
| paired | end | 520473 | 3.311/3.425 | 0.633/0.612 | 27076/26924 | 99.8/99.8 | 4731336 |
| narrow | end | 520469 | 3.115/3.270 | 0.673/0.641 | 26436/26284 | 99.8/99.8 | 4731288 |
| paired | end | 520473 | 3.584/3.599 | 0.585/0.583 | 27052/26796 | 99.8/99.8 | 4731336 |
| micro | end | 520469 | 3.660/3.548 | 0.573/0.591 | 26028/25924 | 99.7/99.8 | 4731304 |
| paired | end | 520473 | 3.259/3.152 | 0.643/0.665 | 27044/26712 | 99.7/99.9 | 4731336 |
| middle | end | 520470 | 3.268/3.170 | 0.642/0.662 | 26180/26028 | 99.7/99.9 | 4731360 |
| paired | calgary | 785153 | 5.986/5.826 | 0.543/0.558 | 26348/26344 | 99.8/99.8 | 4731336 |
| narrow | calgary | 785154 | 5.920/5.833 | 0.549/0.557 | 25668/25668 | 99.8/99.7 | 4731288 |
| paired | calgary | 785153 | 6.223/6.213 | 0.522/0.523 | 26200/26284 | 99.9/99.6 | 4731336 |
| micro | calgary | 785154 | 5.960/5.703 | 0.546/0.570 | 25332/25304 | 99.8/99.8 | 4731304 |
| paired | calgary | 785153 | 6.185/5.849 | 0.526/0.556 | 26284/26192 | 99.8/99.6 | 4731336 |
| middle | calgary | 785154 | 5.782/5.668 | 0.562/0.574 | 25508/25516 | 99.8/99.7 | 4731360 |

## 3. Repeated decoding

[RFC 0374](../../docs/rfcs/0374-micro-replay.md) compares micro
with paired. For each panel encode with each method and verify
the original artifact hash. Reuse those streams. Warm up once,
paired first. Reverse order each pass for five timed passes.
Complete one method per panel before switching. Report median
total decode time, throughput at that median, highest measured
RSS and median CPU after warm-up.
[Raw timings](../../benchmarks/reports/raw/2026-12-29-allocation-decode.tsv)
include pass zero. All 276 file comparisons passed.

| Panel | Method | Seconds | MB/s | Peak KiB | CPU % |
| --- | --- | ---: | ---: | ---: | ---: |
| dev | paired | 5.933 | 1.011 | 28228 | 99.8 |
| dev | micro | 5.852 | 1.025 | 27204 | 99.8 |
| end | paired | 3.430 | 0.611 | 26948 | 99.8 |
| end | micro | 3.288 | 0.638 | 25928 | 99.8 |
| calgary | paired | 5.798 | 0.561 | 26308 | 99.8 |
| calgary | micro | 5.689 | 0.572 | 25412 | 99.8 |

Micro stayed inside the 10% limit in all 15 pairs. Median
time fell 1.37% on development, 4.15% on the endpoints and
1.88% on Calgary. Timing ranges overlap. The stronger result
is lower memory. Peak RSS fell by 1,024, 1,020 and 896 KiB
respectively. This is a pilot process measurement. The inverse
sorter dominated peak memory in the previous full decode.

## 4. Decision

Keep micro as a lower-memory research option. Its table payload
fell 75% from paired, saving 958,464 bytes per model. The extra
135 development bytes are 0.0143% of the paired total. Keep
paired as the comparison for this series. No new size record
or public stream identifier follows. Next measure how much
prediction loss comes from the depth-five histogram versus the
newest successor when they share this smaller table. Compare
them at separate capacities within the same total byte budget.

## 5. Reproduction

Use parent 420239b, Linux 6.18.64 x86-64 on AMD EPYC 9V74,
two CPU quota, Rust 1.85.0 and Python 3.12.14. Follow the
[paired build](2026-12-29-paired.md#4-reproduction) through
patch 0369. Keep paired unchanged. Apply exactly one additional
patch in each fresh tree before changing markers.

| Trial | Methods | Additional patch |
| --- | --- | --- |
| 90 | narrow small lean wide | [0371](2026-12-29-0371.patch) |
| 91 | index half micro | [0372](2026-12-29-0372.patch) |
| 92 | early middle fraction uniformsets | [0373](2026-12-29-0373.patch) |

Use p89 for paired. Otherwise concatenate the first letter
of the method and the two trial digits. Use each method name
as the final cfg. The control needs only one paired flag.

```bash
sed -i "s/Dg58/D$suffix/g;s/Rg58/R$suffix/g" token_sort.rs wide_runs.py
rustc --edition 2024 -O -C target-cpu=native --cfg gradient_short --cfg plain --cfg persist --cfg paired --cfg "$method" block_run_model.rs -o model
rustc --edition 2024 -O compact_sort.rs -o sort
```

Use the paired pilot launcher with TAK_WIDE_SPLIT=1 and split
threshold zero. Use one worker and 1,000,000,000 address bytes
per process. Cap output at the exact input length. Measure
subprocess wall time with a monotonic clock and CPU and peak RSS
with wait4. Compare restored bytes outside the clock. Each arm
encodes once without search. Development uses three 2 MB windows
at offsets 100, 500 and 900 million bytes of enwik9. Transfer
uses first and last MiB, then 18 Calgary files in filename order.
These inputs have seen earlier experiments. This is a transfer
check on familiar panels, without fresh blind validation.

### 5.1. Configuration correction

The first 8/8/32 build used the name tiny. That also activated
a legacy conditional counter cap of 32 instead of 128. Exclude
[those three observations](../../benchmarks/reports/raw/2026-12-29-allocation-excluded.tsv).
Reproduce the draft by replacing narrow with tiny in the layout
condition and using tiny and t90. The change to narrow affects
only this layout. Compare 946,288 bytes in the excluded run with
946,077 after correction. The difference would have changed
which layout advanced.

The initial order was paired, tiny, small, lean and wide.
[Preliminary transfer](../../benchmarks/reports/raw/2026-12-29-allocation-preliminary.tsv)
ran paired then small before the correction. Retain those data
separately. Trial 91 then ran in table order. Rerun narrow on
development, run trial 92 and repeat the trial 90 transfer
with the corrected selection. Use paired followed by the
selected method on each transfer panel. Reuse the trial 90
paired development control throughout.

## 6. Project targets

[Full Dp78](2026-12-29-support.md#5-full-enwik9) remains
161,154,235 bytes at 0.713/1.293 MB/s and 938,292/827,976 KiB.
Beating [ZPAQ max6](../../benchmarks/reports/2026-12-14-max6.md)
requires 18,901,631 fewer bytes. M3 needs 31,154,236.
[Calgary AUTO11](2026-12-17-lags.md) remains 660,063 bytes
at 0.203/0.208 MB/s and 217,660/216,764 KiB, 54,455 bytes
ahead of max6. The forced pilot streams do not replace either
full result.
