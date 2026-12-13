# Packed prefix states on Calgary

[RFC 0165](../../docs/rfcs/0165-prefix-arithmetic.md) changes the in-memory
representation of PFX1. The model still learns from the same decoded
prefix. There is no serialized table, new profile or search.

## 1. Paired measurements

The packed build (tune) cut median decode plus comparison time by 19.1%
and peak decoder RSS by 22.3%. It decoded faster in all six pairs.
Median encode time fell 15.0%, with four wins in six pairs. Peak encoder
RSS fell 22.2%. The original build (base) was also slower here than in
the previous session. Compare builds within this experiment.

| Build | Bytes | Encode s | MB/s | Decode + cmp s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|---:|
| base | 677,023 | 31.342 | 0.104 | 33.308 | 0.098 | 138,316 / 137,548 |
| tune | 677,023 | 26.648 | 0.122 | 26.931 | 0.121 | 107,672 / 106,888 |

![Calgary size versus throughput and peak RSS](../../benchmarks/reports/2026-12-13-prefix-state-pareto.png)

Each row covers the same 18 separately encoded Calgary files. This is
development evidence. Both builds matched every artifact SHA-256 and
restored every input byte. The encoder and decoder use one thread each.
The times include process startup, policy selection and file I/O.
Decode time also includes comparison. Peak RSS is the largest child
high-water mark for each operation. The two workers shared a host, so
absolute throughput should not be compared to earlier sessions.

The [previous full enwik9 measurement](2026-12-12-prefix-experts.md)
still applies to the unchanged LMJ3 path. This experiment did not rerun
enwik9. M2d still needs 141,814 fewer bytes there. Calgary already beats
ZPAQ method 5 by 41,232 bytes.

## 2. Screening and transfer

| Build | Bytes | Encode s | MB/s | Decode + cmp s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|---:|
| base | 677,023 | 76.505 | 0.043 | 71.000 | 0.046 | 138,316 / 137,524 |
| fast | 677,023 | 65.658 | 0.050 | 77.387 | 0.042 | 138,176 / 137,500 |
| packed | 677,023 | 48.792 | 0.067 | 60.500 | 0.054 | 109,592 / 108,828 |
| tune | 677,023 | 91.413 | 0.036 | 100.870 | 0.032 | 107,664 / 106,904 |

The screens overlapped other jobs on the same host and ran once.
Use them only to check artifact identity and resource bounds.
Start with base at e2e748f. For fast, apply only the dot-product and
gradient changes. For packed, also use the state table but keep usize
copy positions and skip the zero state before reading its features.
For tune, narrow positions to u32 and read zero features directly.
The screens cannot isolate a speed gain from any one change.

| Build | Bytes | Encode s | MB/s | Decode + cmp s | MB/s | Peak KiB encode / decode |
|---|---:|---:|---:|---:|---:|---:|
| base | 165,938 | 18.216 | 0.022 | 20.383 | 0.019 | 137,388 / 137,036 |
| tune | 165,938 | 10.752 | 0.037 | 11.908 | 0.033 | 106,888 / 106,392 |

These single runs used /usr/bin/strings, /usr/share/common-licenses/GPL-2
and /usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf. They were reserved
for this comparison. All three complete artifacts matched and restored
exactly. These files do not establish performance across all formats.

## 3. Reproduction

Use Linux 6.18.64, AMD EPYC 9V74, a two-CPU quota, 8 GiB cgroup,
Rust 1.85.0 and Python 3.12.14. Follow the [AUTO4 procedure](2026-12-12-prefix-experts.md#5-reproduction)
for build flags, datasets, tmpfs, command arguments, process timing and
the 1 GiB per-process virtual address cap. Use the same sorter and
libsais for both builds. Include every header, checksum and payload.
Exclude executables on both sides. The model executable was 518,624
bytes in both releases. The sorter and shared library were unchanged.

[Raw measurements](../../benchmarks/reports/raw/2026-12-13-prefix-state.tsv)
include user and system CPU seconds. Divide their sum by elapsed seconds
for CPU utilization. Run one worker on each of CPUs 0 and 1. CPU 0 takes
even round IDs and CPU 1 odd IDs. Run base first in rounds 0, 3, 4 and 7,
and tune first otherwise. Each worker finishes a corpus before switching
builds. Discard warm-ups 0 and 1 from the summary. Sum seconds across
files per round, then take the median over rounds 2 through 7. Divide
3.251493 MB by those medians. Report maximum RSS over measured rounds.

Use [PR 90](https://github.com/403-html/tak/pull/90) revision
5c48b738 for tune. Its executable SHA-256 was
`9bf070fc1c8524abb3d0f9bcec2ffa21b995981e1583a078eed8b9171c106a4b`.
The base executable SHA-256 was
`ce260d4643e89a7e3e3b2775063871f6e0dded2661e4d661a067a5e2ca310d7e`.
Revision f06da9be added comments and tests only. It checks every
reachable transition and all 4,096 values in each of 15 positions.
Seven additional PFX1 cases restored exactly with the measured build,
including an input crossing the block limit. All 57 malformed or
over-limit attempts failed. CRC detects accidental corruption only.
