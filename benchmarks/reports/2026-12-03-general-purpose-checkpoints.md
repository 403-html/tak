# General-purpose compressor checkpoints

A checkpoint requires strictly fewer complete bytes on **both** Calgary
and enwik9, with exact restoration on each. Calgary sums 18 independent
single-file artifacts. enwik9 uses one artifact. Evaluate the same candidate
settings or the same general-purpose selection policy on both, including
all metadata and reporting selection costs. Record both corpus results
even when only one passes. The existing M1–M5 thresholds use decimal MB
on enwik9. ZPAQ max6 (M2g) is the last locally measured comparator.
See the [laptop results](2026-12-14-max6.md) for both corpora.

PAQ8PX (formerly M3a) and later specialist compressors are published
references only. Keep them outside local rankings and checkpoint decisions.
Cite the original source, corpus, version, settings, accounting convention
and available time and memory data. Mark missing measurements explicitly.
Never infer Calgary results or a speed advantage from published enwik9 sizes.

Checkpoint identifiers follow the historical enwik9 reference order.
Use our local verified bytes for head-to-head comparisons. The historical
sizes below count the compressed file column. The source also publishes
a separate executable-inclusive accounting convention. The historical
7-Zip run included an SFX stub. Our 7-Zip run uses a plain archive.
Versions, archive metadata, implementations and settings can affect size.
The availability descriptions are qualitative. Historical RAM values are
approximate and refer to the published profiles.

| Checkpoint | Compressor | Historical enwik9 bytes | Approx. reference RAM, GB | Availability | Profile used or requested |
|---|---|---:|---:|---|---|
| M2a | 7-Zip PPMd | 178,965,454 | 1.63 | Widely distributed | 25.01, order 10 and 1,630 MiB, plain 7z |
| M2b | bzip3 | 169,990,721 | 3.7 | Linux packages and cross-platform CLI | 1.5.1, 511 MiB blocks |
| M2c | lrzip + ZPAQ | 169,318,794 | 2.7 | Specialist archiving CLI | 0.651, -z -L 9 -p 1 -m 40 |
| M2d | ZPAQ method 5 | 168,590,741 | 3.4 | Established niche | 7.15, method 5 |
| M2e | libbsc / bsc | 163,884,462 | 5 | Specialist library and CLI | 3.4.1, -b1000 -e2 |
| M2f | Kanzi TPAQX | 161,690,495 | 3.1 | Cross-platform CLI | Kanzi C++ 2.6.0, 1024M, RLT+TEXT+UTF and TPAQX |
| M2g | ZPAQ custom max6 | 142,252,605 | 14 | Specialist configuration | 6.42, s10.0.5fmax6 |

## Published specialist references

The Large Text Compression Benchmark lists PAQ8PX v206fix1 with
`-12L` at 124,696,410 compressed bytes on enwik9 and approximately
28.15 GB of RAM. This historical file size excludes the executable.
There are no verified local Calgary, throughput or memory measurements
for this profile. See the source for its timing conditions.

[Published profiles and accounting](https://mattmahoney.net/dc/text.html)

## Local measurements

One run per file, pinned to one logical CPU. Sum times across Calgary
members and use the highest peak RSS. Decode timing ends before the
separate byte comparison. All listed outputs passed cmp. Times are
single-run screening measurements. RAM is peak process RSS in KiB.
TAK and comparator reports that include comparison in timing identify it
explicitly. Use the complete artifact bytes for the checkpoint decision.

| Compressor | Corpus | Bytes | Encode / decode s | Encode / decode MB/s | Encode / decode peak KiB |
|---|---|---:|---:|---:|---:|
| 7-Zip PPMd | calgary | 782,131 | 0.557 / 0.546 | 5.835 / 5.953 | 17,768 / 17,068 |
| 7-Zip PPMd | enwik9 | 178,828,757 | 354.787 / 372.296 | 2.819 / 2.686 | 1,674,540 / 1,673,548 |
| bzip3 | calgary | 802,791 | 30.162 / 34.241 | 0.108 / 0.095 | 2,138,240 / 2,138,160 |
| bzip3 | enwik9 | 169,990,721 | 142.033 / 191.114 | 7.041 / 5.232 | 3,183,232 / 3,183,668 |
| lrzip + ZPAQ | calgary | 730,326 | 15.378 / 13.479 | 0.211 / 0.241 | 230,068 / 227,908 |
| lrzip + ZPAQ | enwik9 | 169,690,184 | 2298.965 / 2335.130 | 0.435 / 0.428 | 1,964,216 / 991,824 |
| ZPAQ method 5 | calgary | 718,255 | 9.984 / 9.666 | 0.326 / 0.336 | 92,972 / 92,868 |
| ZPAQ method 5 | enwik9 | 168,590,741 | 3409.451 / 3457.710 | 0.293 / 0.289 | 1,022,136 / 944,152 |
| libbsc / bsc | calgary | 805,814 | 0.325 / 0.316 | 10.010 / 10.289 | 11,904 / 11,904 |
| libbsc / bsc | enwik9 | 164,205,798 | 133.010 / 63.359 | 7.518 / 15.783 | 4,666,372 / 4,614,032 |
| Kanzi TPAQX | calgary | 731,722 | 41.549 / 38.298 | 0.078 / 0.085 | 1,205,196 / 1,203,772 |
| Kanzi TPAQX | enwik9 | 161,713,452 | 523.922 / 533.717 | 1.909 / 1.874 | 3,375,976 / 3,016,728 |

[All raw rows, digests and CPU times](raw/2026-12-03-general-purpose-checkpoints.tsv)

## Reproduction and limits

Use Debian 13, Linux 6.18.57, Xeon Platinum 8573C, a two-CPU quota
and an 8 GiB cgroup. The runner sets a 7 GiB process address-space limit.
Pin each run with taskset -c 1. Stage executables as shown in the profile
table. Use fresh scratch space for each operation. ZPAQ may write
timestamp metadata. Independent runs can have different archive hashes.

```console
taskset -c 1 python3 benchmarks/runners/checkpoint_baselines.py ppmd /path/to/7zz /path/to/calgary/*
taskset -c 1 python3 benchmarks/runners/checkpoint_baselines.py ppmd /path/to/7zz /path/to/enwik9
```

Use the profile keys ppmd, bzip3, lrzip, zpaq5, bsc or kanzi with the
corresponding executable. The runner contains the exact CLI options for
both directions. Build bsc from libbsc commit
6542faafd0c235975e77e219c77f8227f770fe91. Both high-memory profiles failed the initial
7 GiB screen. Max6 ran out of memory. PAQ8PX reported out of memory
and its partial artifact failed byte comparison. Neither attempt qualified.
The later [max6 run](2026-12-14-max6.md) used a 16 GiB cap and passed.
Keep the earlier failure for the record.

The historical PAQ8PX profile used v206fix1 with an LSTM. TAK retains
its neural-network-free, CPU-only decoder and existing research limits.

[ZPAQ 6.42](https://mattmahoney.net/dc/zpaq642.zip) · [max6 configuration](https://mattmahoney.net/dc/max6.cfg) · [PAQ8PX source](https://github.com/hxim/paq8px/tree/c3650cee148f1b9a4357efcdc7d7de01914642a4)
