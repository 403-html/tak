# Which successor should the copy model follow?

## 1. Agreement and calibration

[RFC 0364](../../docs/rfcs/0364-successor-votes.md) measures the
final coded probability of the newest successor's decision against
the frequency with which it was right. The other eligible successors
vote once each. Keep only a strict majority. Split rank and first
length decisions by agreement, support and hot weight before
observing the bit. Dp78 supplies the actual coding probabilities.

For a forecast with probability p and correctness y (zero or one),
multiplying its odds by k saves y log2(k) − log2(1 + (k − 1)p)
ideal bits. This follows by normalizing the two outcome masses.
Use floating point only in the diagnostic after committing the bit.
This quantity excludes final rounding and framing. It cannot
establish a stream improvement.

These are rank decisions with hot weight at least 1/16. Pool
the two support levels here for readability. Apply the advance
rule separately to each of the 16 original cells.

| Panel | Older majority | Decisions | Correct % | Expected % | Double odds bits saved | Half odds bits saved |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| dev | disagrees | 845 | 56.45 | 68.71 | -149.65 | 53.01 |
| dev | agrees | 11658 | 96.20 | 92.91 | 191.19 | -640.68 |
| end | disagrees | 236 | 48.73 | 62.46 | -47.73 | 15.83 |
| end | agrees | 976 | 85.66 | 84.04 | -17.83 | -57.64 |
| calgary | disagrees | 266 | 47.37 | 58.39 | -47.61 | 10.11 |
| calgary | agrees | 1397 | 84.75 | 83.93 | -37.20 | -72.30 |

When the older vote opposed a strong copy, the model consistently
overestimated copy accuracy. Halving the odds saved only 53.01
ideal bits across both development support groups combined.
Doubling the odds on agreement saved 191.19 bits but lost on
both transfer panels. No single cell met all gates. The diagnostic
reproduced all 23 Dp78 streams and both operations reported the
same counts and costs. See the [raw cells](../../benchmarks/reports/raw/2026-12-29-votes.tsv).

## 2. Source selection

[RFC 0365](../../docs/rfcs/0365-anchored-successor.md) tests
whether following one occurrence helps when a new five-symbol
lookup could switch to a different source. Anchor advances after
a symbol match. Strict also requires a singleton flag match.
Both cleared the development gate. Strict saved four more bytes
and advanced. It saved 176 and 61 bytes on the first two windows
and lost one on the third. The endpoint changes cancelled out
and Calgary grew one byte. Reject both for promotion.

[RFC 0366](../../docs/rfcs/0366-copy-streak.md) changes the
two-state transition after three confirmed strict advances.
Survive increases persistence. Boost also increases entry into
the copy state. Matched uses the same transition as boost and
replaces posterior inference with the classical gradient.

Survive and boost cost 11 and 10 bytes over strict. The matched
gradient cost 5,186 bytes over boost. Neither posterior qualified
for transfer. This does not establish a general tensor advantage.

[RFC 0367](../../docs/rfcs/0367-source-contrast.md) keeps the
newest forecast for the chain. It gives the classical mixers the
strict forecast or its difference from newest. Direct saved 12
development bytes over dense. Contrast saved two. Neither met
the 95-byte minimum. The zero-input arm reproduced all dense
hashes after marker normalization. Reject both.

### 2.1. Is a second encoding pass worth it?

For each file take the smaller complete size of dense and strict.
Both already use four-byte private identifiers. Even allowing
free selection and no other overhead, the maximum saving over
dense is the sum of positive per-file savings. The actual extra
time to encode every strict candidate is shown separately.
The decoder uses only the chosen streams. The table uses the
recorded single-pass times, with ties going to dense.

| Panel | Strict wins / ties / losses | Best possible bytes | Saved | Dense encode s | Extra strict s | Selected decode s | Selected decode MB/s | Search peak KiB | Decode peak KiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| dev | 2 / 0 / 1 | 945824 | 237 | 6.451 | 6.741 | 6.398 | 0.938 | 29672 | 29652 |
| end | 1 / 0 / 1 | 520472 | 1 | 3.220 | 3.479 | 3.358 | 0.625 | 28612 | 28508 |
| calgary | 1 / 14 / 3 | 785151 | 2 | 6.457 | 6.544 | 6.305 | 0.516 | 27820 | 27808 |

Only obj2 shrank on Calgary. Book2, geo and news each grew
one byte. These are sums from the measured pilots, not an
additional archive or a time for a deployed selector. A second
pass on this pair offers little benefit on the transfer panels.

## 3. Complete pilot artifacts

[Raw measurements](../../benchmarks/reports/raw/2026-12-29-successor.tsv).
Each row sums complete single-pass streams, including framing.
No search or transmitted parameters. Each pair gives encode/decode.
Report total wall time, decimal MB per second, maximum child RSS
and CPU time relative to one core. Model executable bytes exclude
the common 4,129,192-byte sorter and Python controller. Probe
includes diagnostics. Timings are preliminary screening data.

| Method | Panel | Bytes | Seconds | MB/s | Peak KiB | CPU % | Model bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| probe | dev | 946061 | 6.261/6.230 | 0.958/0.963 | 29632/29532 | 99.7/99.8 | 4766904 |
| probe | end | 520473 | 3.491/3.465 | 0.601/0.605 | 28400/28272 | 99.8/99.7 | 4766904 |
| probe | calgary | 785153 | 6.583/6.285 | 0.494/0.517 | 27696/27716 | 99.6/99.8 | 4766904 |
| dense | dev | 946061 | 6.451/6.515 | 0.930/0.921 | 29388/29268 | 99.8/99.6 | 4731488 |
| anchor | dev | 945829 | 6.968/6.832 | 0.861/0.878 | 29776/29648 | 99.9/99.7 | 4731272 |
| strict | dev | 945825 | 6.741/6.228 | 0.890/0.963 | 29672/29652 | 99.8/99.6 | 4731344 |
| dense | end | 520473 | 3.220/3.288 | 0.651/0.638 | 28204/28076 | 99.9/99.8 | 4731488 |
| strict | end | 520473 | 3.479/3.508 | 0.603/0.598 | 28612/28508 | 99.7/99.8 | 4731344 |
| dense | calgary | 785153 | 6.457/6.275 | 0.504/0.518 | 27564/27592 | 99.7/99.7 | 4731488 |
| strict | calgary | 785154 | 6.544/6.547 | 0.497/0.497 | 27820/27808 | 99.8/99.7 | 4731344 |
| survive | dev | 945836 | 6.518/6.349 | 0.921/0.945 | 29644/29728 | 99.8/99.8 | 4731360 |
| boost | dev | 945835 | 6.856/6.506 | 0.875/0.922 | 29672/29760 | 99.7/99.8 | 4731344 |
| matched | dev | 951021 | 6.425/6.054 | 0.934/0.991 | 29648/29740 | 99.8/99.8 | 4731384 |
| zero | dev | 946061 | 6.575/6.183 | 0.913/0.970 | 29744/29636 | 99.8/99.8 | 4735512 |
| direct | dev | 946049 | 6.740/6.387 | 0.890/0.939 | 29868/29656 | 99.7/99.9 | 4735480 |
| contrast | dev | 946059 | 6.710/6.199 | 0.894/0.968 | 29892/29728 | 99.9/99.7 | 4735488 |

## 4. Reproduction

Use a790dc2 on Linux 6.18.64 x86-64, AMD EPYC 9V74, two CPU
quota, Rust 1.85.0 and Python 3.12.14. Rebuild the [dense
control](2026-12-29-budget.md#5-reproduction-and-limits)
through patch 0362. In each fresh copy apply just the indicated
patch before changing the markers. Keep p78 for probe and dense.
For other methods concatenate the initial letter and trial number.
Set extra to an empty string except for trials 86 and 87 where it
is `--cfg strict`.

| Trial | Methods in order | Patch |
| --- | --- | --- |
| 84 | probe | [0364](2026-12-29-0364.patch) |
| 85 | dense anchor strict | [0365](2026-12-29-0365.patch) except dense |
| 86 | survive boost matched | [0366](2026-12-29-0366.patch) |
| 87 | zero direct contrast | [0367](2026-12-29-0367.patch) |

```bash
sed -i "s/Dg58/D$suffix/g;s/Rg58/R$suffix/g" token_sort.rs wide_runs.py
rustc --edition 2024 -O -C target-cpu=native --cfg gradient_short --cfg plain --cfg persist $extra --cfg "$method" block_run_model.rs -o model
rustc --edition 2024 -O compact_sort.rs -o sort
```

Use the same pilot launcher and timing procedure as dense.
Set TAK_WIDE_SPLIT=1 and split threshold zero. Use one worker,
1,000,000,000 bytes of address space per process and the exact
input length as output cap. Run one method at a time on 2 MB
windows at offsets 100, 500 and 900 million bytes in enwik9.
Transfer uses first and last MiB, then 18 Calgary files in
filename order. Run probe on all three panels. Repeat dense and
strict on both transfer panels. These are familiar transfer
inputs. They do not provide fresh blind validation.

For probe take the 16 stderr rows per file in input order.
The group index adds 8 for length, 4 for agreement, 2 for
at least three eligible older votes and 1 for hot mass at least
4096. Compare all fields across both operations. For zero,
repeat development encoding, verify the recorded hash and map
Dz87 and Rz87 back to Dp78 and Rp78 before comparing hashes.

## 5. Distance to the targets

[Full Dp78](2026-12-29-support.md#5-full-enwik9) remains
161,154,235 bytes at 0.713/1.293 MB/s and 938,292/827,976 KiB.
Beating [ZPAQ max6](../../benchmarks/reports/2026-12-14-max6.md)
requires 18,901,631 fewer bytes. M3 needs 31,154,236.
[Calgary AUTO11](2026-12-17-lags.md) remains 660,063 bytes
at 0.203/0.208 MB/s and 217,660/216,764 KiB, 54,455 bytes
ahead of max6. Forced pilot sums use different accounting.

All 90 pilot round trips restored every byte. No arm qualified
for a new full run. Keep dense. Next measure how often the
current lookup has already evicted the matching history when
a rank prediction is costly. Compare exact lookup misses with
a two-way table under the same memory budget before changing
how a successful match is weighted.
