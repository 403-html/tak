# Does knowing the last run was a singleton help?

## 1. Complete streams on the development windows

The [previous screens](2026-12-29-memory.md) found two signals.
The identities of the last three to five run symbols predicted
the next rank. Past successors also helped predict whether a
run has length one. Combine both signals against compact Dg58.
These are preliminary single-pass results on the same three
2 MB enwik9 windows. Each window has its own model, header,
dictionary and checksum. The [screen](../../docs/rfcs/0335-memory-ablation.md)
requires at most 946,098 bytes with two window wins, exact
restoration and at most 25% more total decode time than Dg58.

- [0343](../../docs/rfcs/0343-singletons.md). Plain saved 601
  bytes against Dg58. This adds 65 to the 536 saved by rank
  alone. Including the previous singleton bit saved 603. The
  follow-up without the flag using the same u64 hash also saved
  603. The two controls differ by window. The flag has no net
  advantage here. One flag per symbol saved only 563.
- [0344](../../docs/rfcs/0344-run-shape.md). Extra histories of
  returns alone or singleton runs alone gave back 76 or 42 bytes
  of the plain saving. Interleaving the two events saved another
  13 bytes over plain. The joint feature sees fewer runs for a
  fixed bit budget. This comparison cannot isolate history length.
- [0345](../../docs/rfcs/0345-coupled-shape.md). The coupled
  rank-two state cost 47 bytes against plain, 13 against its
  matched gradient and 14 against separate rank-two states.
  Separate gradient states cost 21 against plain. Reject these
  fixed emissions. No evidence here supports increasing rank.
- [0346](../../docs/rfcs/0346-mixture-loss.md). Switching to the
  log loss direction cost three bytes against plain. Limiting the
  influence of rare events cost 20. Both beat changing the
  squared error step alone, which added 147 at quarter speed and
  417 at four times the original step.
- [0347](../../docs/rfcs/0347-suffix-storage.md). With 65,536
  slots per bank, replacing 24-byte entries with 15-byte entries
  cut the table from 4,718,592 to 2,949,120 bytes per worker.
  Extra peak decode RSS over each trial's control fell from
  4,728 to 2,964 KiB. This missed the goal of halving the extra
  RSS. Halving the slot count as well cost 11 bytes on disk.
  Quarter capacity cost 34. Neither change qualifies for promotion.
- [0349](../../docs/rfcs/0349-disjoint-suffixes.md). Giving each
  observation to the deepest surviving match added 151 bytes for
  rank, 17 for length and 167 for both compared with joint.
  Keep the overlapping observations in the research control.

Joint finished at 946,432 bytes, 334 above the development
threshold. No candidate qualified for a full enwik9 run.
Section 5 checks whether the effect persists after warm-up.

## 2. Transfer and distance to goal

[0348](../../docs/rfcs/0348-suffix-transfer.md) freezes the plain
combination. Its packed implementation reproduced the same payload
after marker normalization on all 23 inputs. Both saved 16 bytes
at the start and nine at the end of enwik9. On Calgary eight files
shrank, nine tied and pic grew by one byte (1.000023 times control).
The total fell 39 bytes. These gains were small relative to the
601 bytes saved on the development windows. The transfer panels
were outside this tuning loop but have been used in prior research.

Pooled decode time increased by 14.0% for plain and 15.9% for
exact. On the endpoints alone the increases were 32.7% and 45.6%.
The packing change reduced peak memory on all three panels.
There is no consistent speed improvement. Forcing the large-file
model on Calgary cost 125,103 bytes over AUTO11 even after the
saving. Keep the existing profiles.

The [full enwik9 result](2026-12-29-history.md#3-full-enwik9)
remains 161,189,451 bytes at 0.682/1.372 MB/s with peak child
RSS of 938,096/827,988 KiB. Beating [max6](../../benchmarks/reports/2026-12-14-max6.md)
requires 18,936,847 fewer bytes. M3 needs 31,189,452 fewer.
[Calgary AUTO11](2026-12-17-lags.md) remains 660,063 bytes,
54,455 ahead of max6, at 0.203/0.208 MB/s and
217,660/216,764 KiB.

## 3. Screening measurements

[Raw results](../../benchmarks/reports/raw/2026-12-29-run-context.tsv)
include stream and input hashes. Each output was compared byte for
byte outside timing. One pass, no warm-up or search. These are
preliminary screens. Pairs show encode/decode. Sum monotonic wall
time from Python launch through exit and report process CPU time
as a percentage of one core. Use wait4 for CPU and the maximum
individual RSS. Exclude the model executable and common 4,129,192
byte sorter from the stream comparison. All control streams match
the earlier gradient_short hashes.

| Trial | Method | Set | Bytes | Seconds | MB/s | Peak KiB | CPU % | Model bytes |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 67 | compact | dev | 947046 | 6.520/6.749 | 0.920/0.889 | 26932/26796 | 99.5/99.7 | 4723232 |
| 67 | plain | dev | 946445 | 7.965/6.815 | 0.753/0.880 | 31404/31524 | 99.7/99.6 | 4727448 |
| 67 | last | dev | 946443 | 6.803/7.069 | 0.882/0.849 | 31532/31436 | 99.8/99.9 | 4731600 |
| 67 | flags | dev | 946483 | 7.634/6.901 | 0.786/0.869 | 31464/31532 | 99.8/99.9 | 4727392 |
| 67 | unmarked | dev | 946443 | 6.712/6.135 | 0.894/0.978 | 31436/31520 | 99.6/99.8 | 4727480 |
| 68 | compact | dev | 947046 | 6.873/6.152 | 0.873/0.975 | 26952/26840 | 99.6/99.8 | 4723232 |
| 68 | returns | dev | 946521 | 7.602/7.908 | 0.789/0.759 | 31576/31336 | 99.7/99.7 | 4731472 |
| 68 | singles | dev | 946487 | 6.986/6.903 | 0.859/0.869 | 31592/31404 | 99.8/99.8 | 4731384 |
| 68 | joint | dev | 946432 | 6.695/6.525 | 0.896/0.920 | 31688/31532 | 99.8/99.8 | 4731480 |
| 69 | compact | dev | 947046 | 5.628/5.472 | 1.066/1.097 | 27072/26836 | 99.8/99.8 | 4723232 |
| 69 | coupled | dev | 946492 | 6.535/6.473 | 0.918/0.927 | 31428/31556 | 99.8/99.7 | 4731600 |
| 69 | gradient | dev | 946479 | 6.655/6.281 | 0.902/0.955 | 31680/31452 | 99.8/99.8 | 4727296 |
| 69 | split | dev | 946478 | 6.803/6.430 | 0.882/0.933 | 31556/31600 | 99.8/99.8 | 4731600 |
| 69 | independent | dev | 946466 | 6.572/6.355 | 0.913/0.944 | 31660/31464 | 99.8/99.8 | 4727288 |
| 70 | compact | dev | 947046 | 5.874/5.624 | 1.022/1.067 | 27080/26928 | 99.9/99.9 | 4723232 |
| 70 | likelihood | dev | 946448 | 6.700/6.575 | 0.896/0.913 | 31580/31532 | 99.8/99.8 | 4727440 |
| 70 | bounded | dev | 946465 | 6.489/6.311 | 0.925/0.951 | 31660/31392 | 99.7/99.8 | 4727424 |
| 70 | quarter | dev | 946592 | 6.847/6.226 | 0.876/0.964 | 31452/31532 | 99.9/99.9 | 4727504 |
| 70 | fast | dev | 946862 | 6.371/6.164 | 0.942/0.973 | 31652/31424 | 99.8/99.8 | 4731592 |
| 71 | compact | dev | 947046 | 5.923/5.761 | 1.013/1.041 | 26956/26828 | 99.8/99.7 | 4723232 |
| 71 | exact | dev | 946445 | 6.892/6.826 | 0.871/0.879 | 29892/29792 | 99.9/99.8 | 4731544 |
| 71 | half | dev | 946456 | 6.543/6.196 | 0.917/0.968 | 28288/28364 | 99.6/99.9 | 4731632 |
| 71 | small | dev | 946479 | 6.839/6.926 | 0.877/0.866 | 27872/27708 | 99.8/99.7 | 4731600 |
| 72 | compact | dev | 947046 | 6.462/6.732 | 0.929/0.891 | 26984/26932 | 99.5/99.7 | 4723232 |
| 72 | rankonly | dev | 946583 | 8.358/7.931 | 0.718/0.757 | 37724/37700 | 99.7/99.8 | 4735592 |
| 72 | length | dev | 946449 | 7.876/7.725 | 0.762/0.777 | 37736/37600 | 99.9/99.8 | 4735528 |
| 72 | both | dev | 946599 | 7.291/7.150 | 0.823/0.839 | 37700/37664 | 99.9/99.9 | 4735528 |
| 71 | compact | end | 520511 | 3.144/3.460 | 0.667/0.606 | 25580/25524 | 99.7/99.6 | 4723232 |
| 71 | plain | end | 520486 | 4.146/4.591 | 0.506/0.457 | 30400/30144 | 99.5/99.6 | 4727448 |
| 71 | exact | end | 520486 | 4.673/5.039 | 0.449/0.416 | 28660/28544 | 99.7/99.5 | 4731544 |
| 71 | compact | calgary | 785205 | 7.382/6.692 | 0.440/0.486 | 25012/24992 | 99.7/99.7 | 4723232 |
| 71 | plain | calgary | 785166 | 7.516/6.982 | 0.433/0.466 | 29612/29612 | 99.8/99.7 | 4727448 |
| 71 | exact | calgary | 785166 | 7.103/6.730 | 0.458/0.483 | 27940/27888 | 99.7/99.8 | 4731544 |

## 4. Reproduction

Use parent 278c56f on Linux 6.18.64 x86-64, AMD EPYC 9V74, two CPU
quota, Rust 1.85.0 and Python 3.12.14. Follow the [compact Dg58
build and launcher](2026-12-29-memory.md#3-reproduction) including
the Vec<u8> change, gradient_short, one worker, split threshold
zero and 1,000,000,000 bytes of address space per process.

In each fresh compact tree apply exactly one additional patch
below before replacing Dg58 and Rg58 with D and R followed by
the first letter of the method and the two trial digits. Each
patch includes all changes beyond compact. Use the method name
as the second Rust cfg. Run compact then each listed method on
2,000,000 bytes at offsets 100, 500 and 900 million bytes in
that order. Run unmarked separately after trial 70. After trial
71 and before trial 72 run compact, plain (Dp67) and exact
(De71) in that order on each transfer panel. Use actual input
sizes for the decoder cap. Use the first and last 1,048,576 bytes
of enwik9, then Calgary in filename order.

| Trial | Methods | Patch |
| --- | --- | --- |
| 67 | plain last flags unmarked | [0343](2026-12-29-0343.patch) |
| 68 | returns singles joint | [0344](2026-12-29-0344.patch) |
| 69 | coupled gradient split independent | [0345](2026-12-29-0345.patch) |
| 70 | likelihood bounded quarter fast | [0346](2026-12-29-0346.patch) |
| 71 | exact half small | [0347](2026-12-29-0347.patch) |
| 72 | rankonly length both | [0349](2026-12-29-0349.patch) |

For exact normalize De71 to Dp67 and Re71 to Rp67 before
comparing SHA-256 with plain. Locate the inner marker as in the
previous baseline test. If the dictionary is empty only the R
marker occurs, at offset zero. Keep original hashes in the raw
log. Test each private build with the same cfg flags and rustc
--test on interval_correction_vectors, repeated_suffixes_keep_the_last_eight
and interval_totals_survive_ring_wrap. Vectors check reproducibility
within these builds. No public format, method or decoder changes.

## 5. Where the bits went

[0350](../../docs/rfcs/0350-suffix-cost.md) compares compact
with plain. Positive numbers mean plain saved bits. The four
decision columns show equivalent bytes from summed ideal costs.
Early and late show bits saved per 1,000 runs, splitting each
input after 65,536 runs. The last column counts actual bytes saved.

| Panel | Rank magnitude | Rank suffix | Length magnitude | Length suffix | Early | Late | Physical |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Development | 313.012 | 223.059 | 64.223 | 0 | 2.544 | 3.291 | 601 |
| Endpoints | 10.296 | 5.732 | 8.153 | 0 | 0.020 | 0.284 | 25 |
| Calgary | 17.175 | 9.689 | 11.204 | 0 | 0.256 | 0.272 | 39 |

Rank choices account for 89.3% of the estimated development gain.
The pooled later rate rose on each panel, but even the later
endpoint rate was only about one twelfth of the development
rate. The data also vary within windows. The middle window alone
contributed 59.16 of 62.51 early equivalent bytes. Phase and
content both change across the sorted column. This split cannot
establish a causal warm-up effect. The next experiment should
measure rank savings by number of matching successors available
before prediction. That can distinguish sparse coverage from weak
predictions when matches are plentiful.

All 46 physical hashes reproduced. Decision counts agreed between
models and both directions gave identical tallies. The absolute
difference between total estimated and physical savings was under
one byte on each panel. Use physical bytes for all milestones.

[Raw costs and measurements](../../benchmarks/reports/raw/2026-12-29-run-cost.tsv)
use the same timing convention. Local checks overlapped the
first development measurements. Do not rank speed from this run.

| Model | Set | Bytes | Seconds | MB/s | Peak KiB | CPU % | Model bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| compact | dev | 947046 | 7.511/6.722 | 0.799/0.893 | 27232/27112 | 82.5/89.3 | 4754664 |
| plain | dev | 946445 | 6.719/6.605 | 0.893/0.908 | 31848/31856 | 99.7/99.6 | 4763008 |
| compact | end | 520511 | 2.957/2.907 | 0.709/0.721 | 26068/25920 | 99.7/99.9 | 4754664 |
| plain | end | 520486 | 3.463/3.650 | 0.606/0.575 | 30564/30512 | 99.9/99.9 | 4763008 |
| compact | calgary | 785205 | 6.229/6.344 | 0.522/0.513 | 25192/25264 | 99.7/99.4 | 4754664 |
| plain | calgary | 785166 | 6.615/6.895 | 0.492/0.472 | 29784/29936 | 99.8/99.0 | 4763008 |

Apply the [0350 patch](2026-12-29-0350.patch) last to each
build. Add --cfg decision_cost and the method name as cfg.
Run compact then plain on development, endpoints and Calgary.
For each stream read eight stderr rows in each direction.
Use group number, decisions and summed negative log2 of the
observed frequency divided by 4096. Groups 0 through 3 follow
the table order. Groups 4 through 7 repeat it after 65,536
completed runs. Floating point is confined to reporting.
Independently count maximal equal-byte runs by running token-encode
then the same sort command on its body. Sum the first 65,536
runs or fewer per file for the early denominator and the rest
for the late denominator. Divide only after summing each panel.
