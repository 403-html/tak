# The boundary between two candidate ranks

## 1. Decision

The rank boundary model passed the screening gates. The hash stride
alone added four bytes on the three windows. With the new features
the total fell by 3,247 bytes relative to LMJ3. The features changed
the result even with the hash stride held fixed.

These are single-run screens on a shared host. All sizes include
headers, checksums and required model data. Executables are excluded.
Timings include file I/O and process startup. Decode includes byte
comparison. All files restored exactly. Jobs overlapped, so these
times do not establish comparative speed.

## 2. Three enwik9 windows

| Trial | Bytes | Encode s | MB/s | Decode + cmp s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|---:|
| LMJ3 | 1,921,657 | 22.655 | 0.555 | 26.862 | 0.468 | 22,824 / 22,680 |
| 0166 symbol | 1,923,049 | 19.736 | 0.638 | 21.330 | 0.590 | 23,568 / 23,432 |
| 0166 history | 1,921,450 | 21.798 | 0.577 | 27.152 | 0.463 | 23,560 / 23,344 |
| 0166 confidence | 1,922,632 | 23.976 | 0.525 | 23.407 | 0.538 | 23,556 / 23,340 |
| 0166 geometry | 1,921,146 | 56.905 | 0.221 | 76.369 | 0.165 | 23,488 / 23,324 |
| 0167 keys | 1,921,112 | 33.198 | 0.379 | 32.504 | 0.387 | 22,808 / 22,680 |
| 0167 signs | 1,921,560 | 27.466 | 0.458 | 31.152 | 0.404 | 22,736 / 22,580 |
| 0167 both | 1,921,037 | 38.884 | 0.324 | 44.448 | 0.283 | 22,788 / 22,680 |
| 0168 reverse | 1,939,346 | 68.463 | 0.184 | 68.209 | 0.184 | 22,800 / 22,672 |
| 0168 case | 1,920,805 | 14.051 | 0.895 | 18.854 | 0.667 | 70,400 / 72,480 |
| 0168 both | 1,925,409 | 22.086 | 0.570 | 19.434 | 0.647 | 70,400 / 72,928 |
| 0169 stride only | 1,921,661 | 21.388 | 0.588 | 18.602 | 0.676 | 22,872 / 22,720 |
| 0169 prototype | 1,918,410 | 27.969 | 0.450 | 24.864 | 0.506 | 22,720 / 22,672 |
| 0169 RSJ3 | 1,918,410 | 18.397 | 0.684 | 21.986 | 0.572 | 22,660 / 22,700 |
| LMJ3 compatibility | 1,921,657 | 16.935 | 0.743 | 19.558 | 0.643 | 22,840 / 22,696 |

[Weight rows](../../docs/rfcs/0166-run-weights.md),
[recurrence](../../docs/rfcs/0167-run-recurrence.md)
and [sort direction](../../docs/rfcs/0168-sort-direction.md) missed the
0.1% gate. Only [rank boundaries](../../docs/rfcs/0169-rank-boundaries.md)
advanced. The compatibility build reproduced all original LMJ3 hashes.

## 3. Linker and schema

| Trial | Bytes | Encode s | MB/s | Decode + cmp s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|---:|
| LMJ3 | 231,779 | 2.898 | 0.645 | 2.861 | 0.653 | 19,884 / 19,760 |
| 0166 symbol | 231,946 | 3.645 | 0.512 | 3.486 | 0.536 | 20,756 / 20,508 |
| 0166 history | 231,881 | 6.182 | 0.302 | 3.134 | 0.596 | 20,744 / 20,544 |
| 0166 confidence | 231,930 | 5.057 | 0.369 | 3.151 | 0.593 | 20,636 / 20,532 |
| 0166 geometry | 231,781 | 8.193 | 0.228 | 7.350 | 0.254 | 20,672 / 20,628 |
| 0167 keys | 231,698 | 4.404 | 0.424 | 2.910 | 0.642 | 19,904 / 19,760 |
| 0167 signs | 231,761 | 5.592 | 0.334 | 7.049 | 0.265 | 19,868 / 19,764 |
| 0167 both | 231,683 | 6.202 | 0.301 | 4.397 | 0.425 | 19,904 / 19,792 |
| 0168 reverse | 231,324 | 6.319 | 0.296 | 3.230 | 0.578 | 19,840 / 19,772 |
| 0168 case | 234,665 | 14.979 | 0.125 | 6.668 | 0.280 | 50,944 / 51,304 |
| 0168 both | 234,240 | 5.720 | 0.327 | 3.353 | 0.557 | 50,944 / 52,028 |
| 0169 stride only | 231,767 | 2.805 | 0.666 | 2.858 | 0.653 | 20,000 / 19,912 |
| 0169 prototype | 231,438 | 5.988 | 0.312 | 3.447 | 0.542 | 19,976 / 19,864 |
| 0169 RSJ3 | 231,438 | 4.639 | 0.403 | 3.221 | 0.580 | 19,844 / 19,880 |

## 4. Transfer and Calgary

| Trial | Bytes | Encode s | MB/s | Decode + cmp s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|---:|
| LMJ3 | 300,452 | 6.204 | 0.129 | 6.587 | 0.122 | 18,960 / 18,892 |
| RSJ3 | 300,034 | 8.052 | 0.100 | 8.319 | 0.096 | 19,020 / 18,868 |
| AUTO5 Calgary | 677,023 | 31.653 | 0.103 | 30.396 | 0.107 | 107,536 / 106,780 |
| AUTO5 rasters | 70,872 | 2.946 | 0.334 | 2.699 | 0.365 | 13,608 / 13,108 |

The reserved binary and XML files each shrank. They are reserved
for this iteration only. Calgary is development data. AUTO5 reproduced
all 18 AUTO4 artifacts byte for byte. The raster panel includes pic
again and both independent RFC 0158 fax images. Keep these panels
separate. AUTO5 performs one encode without candidate search.

## 5. Reproduction

Use the [previous full-file procedure](2026-12-12-prefix-experts.md#5-reproduction)
with Rust 1.85.0, Python 3.12.14, Linux 6.18.64 and AMD EPYC 9V74.
Use one thread per operation, a two-CPU quota, 8 GiB cgroup and
1 GiB virtual limit per process. Temporary storage is separate.
Time with a monotonic clock and wait4. Divide summed user and system
seconds by wall time for CPU utilization. Report the maximum child
RSS per operation across files and sum wall times per panel.

Start with 20829ee and use the exact RFC changes for the prototype
trials. Each used a private LMJ3 build except the RFC 0168 wrappers.
Do not interchange those streams. The trial column identifies the
required model. The research runner assigns RSJ3 its own
magic. For the stride-only control change the LMJ3 hash stride from
16 to 32 without adding keys. Use the same three 4 MiB windows and
linker/schema files as RFC 0164. The transfer pair is /usr/bin/as
and /usr/share/gdal/gml_registry.xml. Use CPU 1 for 0166, 0168,
stride-only, LMJ3 compatibility, RSJ3 linker/schema, Calgary and
rasters. Use CPU 0 otherwise.

[Screen data](../../benchmarks/reports/raw/2026-12-13-rank-boundaries-screen.tsv) ·
[Transfer data](../../benchmarks/reports/raw/2026-12-13-rank-boundaries-transfer.tsv)

## 6. Repeated transfer measurements

| Trial | Bytes | Encode s | MB/s | Decode + cmp s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|---:|
| LMJ3 | 300,452 | 5.256 | 0.153 | 5.927 | 0.135 | 19,020 / 18,884 |
| RSJ3 | 300,034 | 4.713 | 0.170 | 3.517 | 0.228 | 19,016 / 18,892 |

Use CPU 1 and the same assembler and XML pair. Alternate build order
with LMJ3 first in even rounds. Discard round zero as warm-up. Take
median summed seconds over rounds 1 to 5 and maximum measured RSS.
The full enwik9 job shared the machine. These forced profiles test
the model on smaller inputs where AUTO5 would select PFX1.
[Paired records](../../benchmarks/reports/raw/2026-12-13-rank-boundaries-paired.tsv)

![Transfer size versus speed and decoder peak](../../benchmarks/reports/2026-12-13-rank-boundaries-pareto.png)

## 7. Full enwik9 and M2d

| Trial | Bytes | Encode s | MB/s | Decode + cmp s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|---:|
| AUTO4 historical | 168,732,554 | 711.024 | 1.406 | 779.640 | 1.283 | 958,496 / 880,804 |
| AUTO5 | 168,543,534 | 1856.807 | 0.539 | 1946.143 | 0.514 | 958,496 / 880,928 |

AUTO5 saved 189,020 bytes over AUTO4. It beat ZPAQ method 5 by
47,207 bytes on enwik9 and 41,232 bytes on Calgary.
Both results include the complete artifact and exclude the executable.
Use the [checkpoint report](../../benchmarks/reports/2026-12-03-general-purpose-checkpoints.md)
for comparator settings and costs. For M2e, Calgary already beats bsc
by 128,791 bytes. A strict enwik9 win requires 4,337,737 fewer bytes.
M3 requires 38,543,535 fewer bytes.

This is one full run on CPU 0. The earlier AUTO4 run used a different
session. Do not infer a speed change. The exact byte comparison passed.
Use [PR 91](https://github.com/403-html/tak/pull/91) revision 2daac723,
the AUTO5 option and the commands in section 5. The 522,720-byte model
executable had SHA-256 ba1e820868eaf02fada7ad4f43c6ea2085ed5810fc063ddb2bd522a96031a5d9.
The sorter and library are unchanged. Process limits exclude tmpfs.
The existing sort bucket limit still applies. This is an experimental
research profile. No new tensor model was tested.

[Full record](../../benchmarks/reports/raw/2026-12-13-rank-boundaries-full.tsv)
