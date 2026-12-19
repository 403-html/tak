# Closing the last lrzip gap in the small-file speed profile

## 1. Decision

Keep NRETAIN as a research option. It beats lrzip with ZPAQ on
**all 29 individual files** of Calgary and standard Canterbury.
The [previous profile](2026-12-19-cache.md) won 28. The narrowest
margin is 73 bytes on plrabn12.txt. Calgary totals 678,879 bytes,
51,447 below lrzip and 35,639 below the [max6 laptop result](../../benchmarks/reports/2026-12-14-max6.md).
Canterbury totals 347,872 bytes, 33,099 below lrzip. All 18
Calgary files remain below max6. Compare max6 sizes only because
the hosts and memory limits differ. No Canterbury max6 result
is available. These are preliminary development results.

The new profile retains twice as many prefix trees on large
folded text. All six affected files improved. The remaining 23
artifacts match NPROSE by SHA-256. Calgary pic and Canterbury
ptt5 share a digest. The new selector performs one coding pass
with no trial search. Each file includes its own complete
header, CRC, line restoration bits and compressed payload.
There are no external parameters or dictionaries. Exclude
executables for all methods. The Rust benchmark binary with
multiple profiles occupies 4,514,344 bytes.

| Changed file | Complete bytes | Saved vs NPROSE | Saved vs lrzip |
| --- | ---: | ---: | ---: |
| book1 | 194,679 | 1,258 | 4,937 |
| book2 | 125,611 | 549 | 4,778 |
| news | 94,491 | 295 | 4,557 |
| alice29.txt | 36,410 | 36 | 835 |
| lcet10.txt | 87,938 | 438 | 2,399 |
| plrabn12.txt | 126,024 | 618 | 73 |

## 2. Performance and cost

[Measured rounds](../../benchmarks/reports/raw/2026-12-19-retention-measured.tsv)
include hashes, byte lengths and per-process costs. Read pairs
in encode/decode order. Discard round zero. For five rotated
rounds take the median of summed wall seconds, decimal MB per
median second and maximum individual RSS across those rounds.
CPU is the median of summed user plus system time divided by
summed wall time per round as a percentage of one logical CPU.
Include startup, selection, file I/O and checksums. Time with
the monotonic clock and collect Linux wait4 results. Compare
restored bytes with cmp outside the timer. All children exited
successfully. A fresh build reproduced all 29 NRETAIN artifact
hashes and decoded each file exactly. NPROSE reproduced its
previous hashes. All files passed the 1.25 times xz size guard
against the previous identical inputs.

### Calgary

| Profile | Bytes | % input | Seconds | MB/s | Peak KiB | CPU % |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| NRETAIN | 678,879 | 20.88 | 3.521/3.671 | 0.923/0.886 | 72488/71720 | 99.8/99.6 |
| NPROSE | 680,981 | 20.94 | 3.560/3.549 | 0.913/0.916 | 39744/38944 | 99.7/99.7 |
| lrzip | 730,326 | 22.46 | 8.532/7.929 | 0.381/0.410 | 230072/228024 | 99.3/99.7 |

### Canterbury

| Profile | Bytes | % input | Seconds | MB/s | Peak KiB | CPU % |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| NRETAIN | 347,872 | 12.38 | 2.430/2.676 | 1.157/1.051 | 71848/71336 | 99.7/99.7 |
| NPROSE | 348,964 | 12.42 | 2.521/2.539 | 1.115/1.107 | 39992/38948 | 99.6/99.7 |
| lrzip | 380,971 | 13.55 | 6.358/5.755 | 0.442/0.488 | 259952/227028 | 99.5/99.8 |

![Complete size versus throughput and peak memory](../../benchmarks/reports/2026-12-19-retention.svg)

On Calgary the added 32 MiB of tree storage saves 2,102 bytes.
On Canterbury it saves 1,092. NRETAIN uses less than half the
lrzip time in both directions on both corpora. Against NPROSE
it adds 0.122 and 0.137 seconds of median decode time. Keep
NPROSE available for smaller memory budgets. These are aggregate
time comparisons. Individual files can differ.

## 3. Screening results

[Raw screens](../../benchmarks/reports/raw/2026-12-19-retention-screens.tsv)
include all pilots and the transfer panel. These are single runs.
Some pilots shared the host with other builds. Use the five-round
results for speed comparisons.

[RFC 0260](../../docs/rfcs/0260-folded-words.md) tests two new
word contexts on the 481,861-byte plrabn12.txt input. Both changes
cost bytes. The existing NMIX12 path uses FW12 on this input
and beats lrzip. [RFC 0261](../../docs/rfcs/0261-folded-retention.md)
keeps the original ten keys and changes only the maximum number
of trees from 2^20 to 2^21 or 2^22. The smaller successful cap
saves 618 bytes. The next doubling saves another 247 at a cost
of about 64 MiB more tree storage. Keep the smaller cap.
Temporary builds used the prior NPROSE selector with matching
private CW10 decoders. Only the final CW11 label is reusable.

| Pilot | Bytes | Seconds | MB/s | Peak KiB |
| --- | ---: | ---: | ---: | ---: |
| NMIX12 | 125,283 | 5.058/2.147 | 0.095/0.224 | 30160/29632 |
| NPROSE | 126,642 | 1.115/0.585 | 0.432/0.823 | 38824/38504 |
| lrzip | 126,097 | 1.229/1.043 | 0.392/0.462 | 226868/226964 |
| add | 126,948 | 0.798/0.890 | 0.604/0.541 | 39016/38580 |
| swap | 126,952 | 1.186/1.302 | 0.406/0.370 | 38824/38568 |
| cap21 | 126,024 | 0.640/0.618 | 0.753/0.779 | 71656/71144 |
| cap22 | 125,777 | 0.674/0.662 | 0.715/0.728 | 137192/136616 |

### Transfer screen

Use the first MiB of world192.txt and bible.txt, the two
enwik9 endpoints and the mixed tar from the previous study.
Only Project Gutenberg ebook 84, Frankenstein, is new to this
experiment. The larger cache saved 487 bytes on the novel
and 2,017 on world192.txt. The remaining four files kept
their previous sizes. All six beat lrzip and xz. These results
do not establish a general advantage across binary formats.

The novel crossed the target independently. NPROSE lost to
lrzip by 244 bytes and NRETAIN won by 243. After observing
that result, repeat the frozen comparison with one warm-up
and five timed rounds. This checks repeatability on the same
file. It supplies no additional independent input.

| Profile | Bytes | % input | Seconds | MB/s | Peak KiB | CPU % |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| NRETAIN | 1,187,695 | 23.51 | 6.202/6.664 | 0.815/0.758 | 73128/71848 | 99.8/99.7 |
| NPROSE | 1,190,199 | 23.56 | 6.090/6.435 | 0.830/0.785 | 40360/39208 | 99.8/99.5 |
| lrzip | 1,238,480 | 24.51 | 11.248/11.254 | 0.449/0.449 | 260356/228392 | 99.7/99.8 |
| xz | 1,482,352 | 29.34 | 2.064/0.060 | 2.448/83.757 | 70528/11708 | 99.8/95.9 |

### Repeated comparison on Frankenstein

| Profile | Bytes | % input | Seconds | MB/s | Peak KiB | CPU % |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| NRETAIN | 107,608 | 23.97 | 0.557/0.596 | 0.806/0.754 | 71736/71224 | 99.9/99.9 |
| NPROSE | 108,095 | 24.08 | 0.524/0.541 | 0.856/0.830 | 38976/38460 | 99.9/99.9 |
| lrzip | 107,851 | 24.03 | 1.053/1.011 | 0.426/0.444 | 227080/227000 | 99.6/99.9 |

## 4. Scope and next experiment

This is an improvement to a speed profile. The smallest measured
[TAK artifacts](2026-12-17-lags.md) still total 660,063 and
337,783 bytes. A new record requires 18,817 and 10,090 fewer
bytes respectively. This experiment handles files up to 1 MiB.
The [full enwik9 result](2026-12-16-bounded-pipeline.md) remains
161,628,789 bytes at 0.732/1.174 MB/s and 938,520/860,960 KiB
peak RSS. It beats xz -9 by 51,742,111 bytes. Beating max6
requires 19,376,185 fewer bytes. M3 requires 31,628,790 fewer.
Do not extrapolate the endpoint screens to a billion bytes.

Next, compare a smaller table with a different replacement
policy at fixed key count. The current experiment changes the
mask and capacity together. It cannot isolate collision frequency
from the choice of which histories survive. Measure evictions
and require a win on independent prose before adding complexity.

## 5. Reproduction

UTC 2026-12-19. Base fdb8338 plus this change. AMD EPYC 9V74
x86-64, three logical CPUs, two CPU quota, 10,207,456 KiB
reported RAM, 8 GiB cgroup. Debian 13, Linux 6.18.64,
Rust 1.85.0, Python 3.12.14, lrzip 0.651-3, liblzo2 2.10-3+b1,
xz 5.8.1. Use one worker and RLIMIT_AS 1,000,000,000 bytes.
Use the [previous input preparation](2026-12-19-cache.md)
including the deterministic mixed tar. Use a fresh directory
for outputs. From benchmarks/runners in Bash run

```sh
rustc --edition 2024 -O -C target-cpu=native block_run_model.rs -o /tmp/model
bench_retain() {
  taskset -c 0 python3 target_bench.py . /tmp/model . . "$@"
}
bench_retain --profiles NRETAIN,NPROSE,lrzip "$CALGARY"/*
bench_retain --profiles NRETAIN,NPROSE,lrzip "$CANTERBURY"/*
curl -fsSL https://www.gutenberg.org/cache/epub/84/pg84.txt -o frankenstein.txt
bench_retain --screen --profiles NRETAIN,NPROSE,lrzip,xz frankenstein.txt world bible start end batch.tar
bench_retain --profiles NRETAIN,NPROSE,lrzip frankenstein.txt
```

The Gutenberg SHA-256 is
`2b97b7f8aad508649481d8dd4f6b54f9b965ddb3ba634e9151c815f537b49e42`. The remote edition
may change. The external comparator uses lrzip -z -L 9 -p 1 -m 40
-Q with LRZIP=NOCONFIG and OMP_NUM_THREADS=1. See the
[runner](../../benchmarks/runners/checkpoint_baselines.py) for
the exact archive and extraction arguments. For fw use the prior
build with --screen --profiles NMIX12,NPROSE,lrzip on plrabn12.txt.
For each temporary variant use the prior build with only the
specified predictor change and --screen --profiles NPROSE.
Pin add and cap22 to CPU 1, the others to CPU 0.
