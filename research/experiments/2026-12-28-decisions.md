# Where DH01 spends its bits

## 1. Full enwik9

[RFC 0304](../../docs/rfcs/0304-decision-cost.md) measured the final
probability of every coded outcome during a full decode. The
161,425,272-byte file contains 408 bytes outside the payloads.
The 356-byte token header, 20-byte inner header and eight four-byte
piece lengths account for all of them. Ideal costs sum to
161,424,860.01 bytes. The arithmetic payloads occupy 161,424,864 bytes.
The 3.99-byte difference includes finite precision and termination.

A run is a maximal group of equal bytes inside a sorted piece.
Rank identifies the next byte by recency. The level encodes magnitude
and the suffix identifies the exact value within that magnitude.
Rank coding took 69.25% of ideal cost (111.79 MB). The first length
bit alone took 24.46 MB. These costs include necessary information.
They do not measure how many bytes a different predictor could save.

| Piece | Actual bytes | Rank level | Rank suffix | Length level | Length suffix | Actual minus ideal |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 24305794 | 10697930 | 8216508 | 4132282 | 1259073 | 0.9286 |
| 1 | 40886907 | 18493823 | 14749296 | 6062848 | 1580940 | 0.1574 |
| 2 | 20051848 | 8164984 | 5713232 | 4457706 | 1715926 | 0.4787 |
| 3 | 20848596 | 8194957 | 5136195 | 5442230 | 2075213 | 0.4956 |
| 4 | 17603294 | 6615127 | 3906745 | 5032034 | 2049388 | 0.4452 |
| 5 | 15160625 | 5336814 | 2586056 | 5049316 | 2188438 | 0.5719 |
| 6 | 18314533 | 7080132 | 4061492 | 5157878 | 2015031 | 0.4038 |
| 7 | 4253267 | 1707697 | 1124316 | 1035726 | 385529 | 0.5084 |

Columns show ideal bytes rounded separately. Compute differences before
rounding. [Raw groups](../../benchmarks/reports/raw/2026-12-28-decisions.tsv)
repeat the actual piece size on each row. Count each size once.
The second piece alone costs 40.89 MB. Its ranks cost 81.31% of its
ideal total. In piece 5, ranks cost only 52.26%.

[Profiled decode](../../benchmarks/reports/raw/2026-12-28-decisions.txt)
took 724.861 s (1.380 MB/s, 827,988 KiB peak child RSS, 164.2% child
CPU), including 493.380 s for the entropy stage. Restored bytes,
the sorted digest and both checksums matched. The [uninstrumented
trial](2026-12-28-inplace.md) took 664.576 s including 452.805 s for
entropy. The 60.285 s difference includes session variation. We did
not repeat compression for the profile. The same file encoded at
0.725 MB/s and 937,968 KiB peak child RSS.

On enwik9, passing max6 still requires 19,172,668 fewer bytes and
M3 requires 31,425,273. [Calgary AUTO11](2026-12-17-lags.md) remains
54,455 bytes ahead of max6 at 660,063 bytes, 0.203/0.208 MB/s and
217,660/216,764 KiB. No model selection cost enters these forced trials.

## 2. Exact odds lookup

[RFC 0305](../../docs/rfcs/0305-count-reciprocals.md) compared a
4 KiB reciprocal table to the larger table from RFC 0193. The latter
replaces division and log lookup with one signed 16-bit value indexed
by the two counter bytes. This costs 128 KiB per live mixer. All
65,536 values fit without rounding. Initialization is per mixer.
The hashed context and order of updates stay identical.

[Sorted slices](../../benchmarks/reports/raw/2026-12-28-odds-speed.tsv)
are the three RFC 0296 inputs. Count entropy payloads only here.
In the following tables, paired columns give encode/decode. Use the
median of five sums of wall times after one warm-up, input decimal
MB divided by median time, highest individual RSS and total user
plus system time divided by total wall time as percent of one core.

| Arm | Set | Bytes | Seconds | MB/s | Peak KiB | CPU % |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| base | sorted | 952104 | 5.2233/5.0917 | 1.149/1.178 | 33216/33088 | 99.8/99.8 |
| recip | sorted | 952104 | 5.0768/5.0273 | 1.182/1.193 | 33196/33120 | 99.8/99.8 |
| table | sorted | 952104 | 4.8231/4.5885 | 1.244/1.308 | 33328/33216 | 99.9/99.8 |

The reciprocal arm saved 1.26% of median decode time and missed
the 2% gate. The odds table saved 9.88%. Repeat with the table
on [complete streams](../../benchmarks/reports/raw/2026-12-28-odds-streams.tsv)
including the sorter, dictionary, framing and process launches.
All 276 complete comparisons matched original bytes and prior hashes.

| Arm | Set | Bytes | Seconds | MB/s | Peak KiB | CPU % |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| base | dev | 949160 | 5.9946/5.7452 | 1.001/1.044 | 37804/37680 | 99.9/99.8 |
| base | end | 521577 | 3.2456/3.1401 | 0.646/0.668 | 35780/35648 | 99.8/99.8 |
| base | calgary | 786593 | 6.1886/5.8816 | 0.525/0.553 | 36808/36796 | 99.8/99.7 |
| table | dev | 949160 | 5.7353/5.4975 | 1.046/1.091 | 37956/37868 | 99.8/99.8 |
| table | end | 521577 | 2.9079/2.8957 | 0.721/0.724 | 35900/35780 | 99.8/99.8 |
| table | calgary | 786593 | 5.8620/5.8202 | 0.555/0.559 | 36932/36908 | 99.8/99.7 |

Summing all 23 files within each round before taking medians gives
15.479/15.057 s for the parent and 14.643/14.186 s for the table.
That saves 5.4%/5.8%. The Calgary decode difference alone is about
1%. These are repeated measurements on familiar small inputs forced
through DH01. They do not measure the AUTO11 dispatch or establish
that this optimization benefits every other user of the run mixer.

### Full enwik9 confirmation

Use the same previously encoded DH01 artifact in both runs. First
decode with the integrated lookup build, then repeat with the parent.
[Full logs](../../benchmarks/reports/raw/2026-12-28-decisions.txt)
include the file digests. Both sorted hashes, both internal checksums
and full cmp passed. Peak logical output plus scratch was 1,000,280,960
bytes in both runs.

| Build | Bytes | Decode s | MB/s | Entropy s | Peak child KiB | CPU % |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Table | 161425272 | 656.973 | 1.522 | 440.447 | 827820 | 163.0 |
| Parent | 161425272 | 710.923 | 1.407 | 485.855 | 828048 | 164.2 |

The observed difference was 53.950 s (7.59%). The entropy stage
accounted for 45.408 s. Even the unchanged remaining stages varied
by 8.542 s. Treat this one pair as a screen. The previous parent
run took 664.576 s. No full-file encode speedup is claimed.

## 3. Size tests

[RFC 0306](../../docs/rfcs/0306-rank-threshold.md) changed which
rank comparisons share evidence. [RFC 0307](../../docs/rfcs/0307-rank-surprise.md)
tested rank surprise as a predictor of a singleton. The best setting
saved 82 bytes and missed the 950-byte gate. No endpoint, Calgary
or full trial for these models. Keep their changes out of the codec.
These [single observations](../../benchmarks/reports/raw/2026-12-28-decision-models.tsv)
are preliminary. All 21 complete streams restored every input byte.

| Arm | Set | Bytes | Seconds | MB/s | Peak KiB | CPU % | Executable bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| base | dev | 949160 | 6.384/6.290 | 0.940/0.954 | 37820/37680 | 99.8/99.8 | 4711040 |
| mid | dev | 949163 | 6.645/6.764 | 0.903/0.887 | 37688/37468 | 99.8/99.9 | 4711056 |
| depth | dev | 949247 | 6.274/6.226 | 0.956/0.964 | 37724/37680 | 99.8/99.8 | 4711128 |
| partial | dev | 949175 | 6.876/6.128 | 0.873/0.979 | 37668/37676 | 99.9/99.8 | 4711096 |
| linear | dev | 949078 | 7.064/7.171 | 0.849/0.837 | 37712/37680 | 99.7/99.7 | 4710536 |
| surprise | dev | 949119 | 6.197/5.746 | 0.968/1.044 | 37980/37812 | 99.8/99.9 | 4714896 |
| magnitude | dev | 949118 | 6.201/5.949 | 0.968/1.009 | 37936/37956 | 99.8/99.9 | 4711440 |

## 4. Reproduction

Parent 8d0b935. AMD EPYC 9V74, two CPU quota, Linux 6.18.64
x86-64, Rust 1.85.0, Python 3.12.14 for the small screens and
Python 3.13.5 for full decode. Build in benchmarks/runners.
Use the parent for base and this revision for table. The timing build
of table predates the exhaustive test and diagnostic flag. Model
executables are 4,711,040 bytes for base, 4,715,048 for recip,
4,711,224 for table and 4,711,208 for the integrated table build.
Exclude executables for all arms.

```bash
rustc --edition 2024 -O -C target-cpu=native block_run_model.rs -o model
rustc --edition 2024 -O compact_sort.rs -o sort
./model encode "$sorted" "$payload" RMG0
./model decode "$payload" "$output" 2000000 RMG0
cmp "$sorted" "$output"
```

For recip apply [the reciprocal patch](2026-12-28-0305.patch)
to the parent. Use the same sorted input hashes as RFC 0296.
For each round use w1, w5 and w9 in sequence per arm. Use B for
base, R for recip and T for table. The order is BRT for warm-up,
then TRB, RTB, BTR, TBR and RBT. Compare payload hashes across
arms. For complete streams follow the [RFC 0300 launcher](2026-12-28-successors.md)
using DH01 for both speed arms. Force split threshold zero,
one worker and 1 GB per process. Time process launch through exit by
monotonic clock and wait4, excluding external checks. Visit the three
development windows, first and last MiB, then 18 Calgary files in
name order. Run both arms per panel. Start with base on warm-up and
alternate order each round.

For size screens apply the [threshold](2026-12-28-0306.patch) or
[surprise](2026-12-28-0307.patch) patch separately to a disposable
parent tree. Use the arm name as the Rust cfg flag. Use the RFC 0300
private replacements before compiling. The suffix is the lowercase
first letter of the arm followed by 36 for mid, depth and partial or
37 for linear, surprise and magnitude. Use each complete development
window once per arm.

For full decode follow [RFC 0298](2026-12-28-inplace.md) with two
480 MB workers, one 960 MB sorter or join and a 40 MB controller.
Use native CPU compilation for the sorter. For the diagnostic add
--cfg decision_cost to the model build. The original profile used
the same counters inserted in the parent switch. Redirect stderr
of each decode-rmg-slice worker separately by payload offset. Time
wide_decode including a sorted SHA-256 scan, excluding final cmp and
file hashes. Record maximum individual child RSS. The original
eight payloads use the same coder and estimated frequencies with
or without reporting. No floating point enters a coding decision.
