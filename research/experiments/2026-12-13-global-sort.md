# One billion bytes in one suffix sort

## 1. M2e

[RFC 0170](../../docs/rfcs/0170-global-sort.md) kept the rank predictor
and all eight entropy resets fixed. It removed the sort boundary at
500 million bytes. The full enwik9 artifact shrank by 5,176,834
bytes. AUTO6 reproduced the 18 Calgary hashes and the raster panel.
Every decoded file matched its input.

| Trial | Bytes | Encode s | MB/s | Decode + cmp s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|---:|
| AUTO5 historical enwik9 | 168,543,534 | 1856.807 | 0.539 | 1946.143 | 0.514 | 958,496 / 880,928 |
| AUTO6 enwik9 | 163,366,700 | 1002.425 | 0.998 | 969.859 | 1.031 | 1,026,720 / 860,960 |
| AUTO6 Calgary | 677,023 | 17.907 | 0.182 | 17.326 | 0.188 | 107,556 / 106,676 |
| AUTO6 pic and two fax images | 70,872 | 0.550 | 1.790 | 0.552 | 1.784 | 13,624 / 13,164 |

These are single runs on a shared host. Compare sizes across revisions.
The timings do not establish a speed change. The Calgary and enwik9
figures include automatic selection and one encoding pass. The raster
panel overlaps Calgary. Keep it separate.

Against the [local bsc checkpoint](../../benchmarks/reports/2026-12-03-general-purpose-checkpoints.md)
AUTO6 saved 839,098 bytes on enwik9 and 128,791 on Calgary.
Both comparisons count complete files and exclude executables.
The bsc run used more memory and took much less time. TAK decode times
include byte comparison. The separate published bsc size is 163,884,462
bytes. Use the local measurement for M2e.

Calgary is already 54,699 bytes below Kanzi TPAQX. To reach M2f,
enwik9 needs 1,653,249 fewer bytes. M3 needs 33,366,701.
The larger sort changes no tensor parameters. It is an experimental
maximum-compression option and has no stable stream identifier.

## 2. Scaled transfer measurements

| Trial | Bytes | Encode s | MB/s | Decode + cmp s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|---:|
| RSJ3 | 733,066 | 3.447 | 1.099 | 3.706 | 1.022 | 18,396 / 18,236 |
| RSJ4 | 733,560 | 3.427 | 1.105 | 3.599 | 1.052 | 18,240 / 18,280 |

Use CPU 1 and the shell executable and XML pair. Alternate build order
with RSJ3 first in even rounds. Discard round zero as warm-up. Take
median summed seconds over rounds 1 to 5 and maximum measured RSS.
The full enwik9 job shared the machine. These forced profiles test
the model on smaller inputs where AUTO6 would select LMJ2.
[Paired records](../../benchmarks/reports/raw/2026-12-13-global-sort-paired.tsv)

![Transfer size versus speed and decoder peak](../../benchmarks/reports/2026-12-13-global-sort-pareto.png)

The larger sort shrank freedesktop.org.xml from 205,749 to 197,596
bytes. It grew bash from 527,317 to 535,964 bytes. The combined size
increased by 494 bytes. Scaling down the boundaries tests correctness
and sensitivity. This gives no evidence that one global sort will
improve arbitrary large binary files. Test that separately before
changing general-purpose defaults.

## 3. Accounting and reproduction

Use [PR 92](https://github.com/403-html/tak/pull/92) revision d195fec6.
Use the [AUTO4 commands and inputs](2026-12-12-prefix-experts.md#5-reproduction)
with AUTO6 and the original size as the decode cap. Use Rust 1.85.0,
Python 3.12.14, Linux 6.18.64 and AMD EPYC 9V74. Use one thread per
operation, the 1 GiB virtual limit per process, a two-CPU quota and an
8 GiB cgroup. Temporary files on tmpfs and page cache are outside the
process cap. The full artifact and restored output were on the workspace
filesystem under /tmp. Use CPU 0 for full encode and decode, CPU 1
for panels and the repeat encode. Collect monotonic elapsed seconds
including startup and file I/O and wait4 maximum child RSS. CPU use
is user plus system seconds divided by elapsed time.
[Raw measurements](../../benchmarks/reports/raw/2026-12-13-global-sort-measurements.tsv)

The full file has 52 framing bytes. The primary index is 250,532,595.
The eight RSJ1 payload sizes are 34,711,982, 32,392,010, 17,849,547,
18,754,049, 14,305,736, 14,271,169, 16,002,179 and 15,079,976 bytes.
The decoder uses the unchanged 522,720-byte model and a 424,416-byte
sorter. The 169,744-byte libsais library is used only for smaller blocks.

The first encode used the 412,128-byte sorter before adding the inverse
index and extracting the batch helper. Its SHA-256 was
`d1b8f871481365adafe99790ade579fcebbf5f0145c728b27dbee586859d9c78`.
The decoder and repeat encode used the checked sorter with SHA-256
`cf9f445079055bc7b91648c6da7d45ed35a0cb6376bd11f68dacc2ed3d08b8dd`.
The [repeat encode](../../benchmarks/reports/raw/2026-12-13-global-sort-repeat.tsv) reproduced the entire first artifact, verified by cmp.
It took 1033.158 s (0.968 MB/s), peak 1,026,848 KiB, user 1021.480518 s
and system 7.970918 s. It overlapped the decode. The same decoded
output passed both cmp and SHA-256. No independent second decode was run.

For section 2 use /usr/bin/bash and /usr/share/mime/packages/freedesktop.org.xml
in that order. In a separate build set BLOCK to 2^20, GLOBAL_BLOCK to
2^21 and PIECE to 2^18. Change the inverse dispatch threshold from
500,000,000 to 2^20. Run the forced RSJ3 and RSJ4 options. These
scaled artifacts are incompatible with normal block limits. Keep them
private. Use the same build and runner for both sides.

The encoder can reject a three-byte suffix bucket over its position
budget. Long common prefixes can slow sorting. Large scratch files
and latency remain limitations. The next test should measure a bounded
selection rule on independent large files before extending this policy.

## 4. Integrity checks

Seven forced RSJ4 inputs restored exactly. Use empty input, a single
255 byte, 103 zero bytes, the full byte alphabet repeated three times,
`abcabc` repeated 40 times, 4,097 bytes from Python
`random.Random(163).randbytes(4097)` and bytes 0 through 250 repeated
31 times. All 51 negative cases failed. For each artifact append a
zero, remove the last byte or replace the magic with `BAD!` in separate
tests. For nonempty inputs also flip bit 7 at byte offsets 15, 16, 23
and 24 individually, and try a limit one byte below the original size.
CRC detects accidental corruption only.
