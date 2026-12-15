# FAST12 closes the last Calgary gap below 32 MiB

## 1. Decision

FAST12 produced smaller complete artifacts than each of seven
external profiles on each of the 18 Calgary files. This is the
first such result here under 32 MiB peak process RSS for both
operations. Calgary is development data. The earlier size-first
profiles already cleared the size comparisons with more memory.

The [member audit](../../benchmarks/reports/raw/2026-12-15-fast12-audit.tsv)
pairs by input SHA-256. It uses the [six earlier controls](../../benchmarks/reports/raw/2026-12-03-general-purpose-checkpoints.tsv)
and [ZPAQ max6](../../benchmarks/reports/raw/2026-12-14-max6.tsv).
The closest result was book2 at 126,941 bytes against 127,112
for max6. [LEAN12](2026-12-14-lean.md) had missed that one by
267 bytes. The external runs have different resource limits.
Only the method 5 control below ran alongside FAST12.

[Matched trial](../../benchmarks/reports/raw/2026-12-15-fast12.tsv)
on 3,251,493 input bytes. Pairs give encode then decode.
Ratio is output divided by input. All 338 round trips passed cmp.

| Arm | Bytes | Ratio | Encode / decode s | MB/s | Peak RSS KiB | CPU s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| AUTO9 | 671,409 | 0.20649 | 8.114 / 8.072 | 0.401 / 0.403 | 107,844 / 106,892 | 8.072 / 8.037 |
| FAST12 | 675,541 | 0.20776 | 6.420 / 6.633 | 0.506 / 0.490 | 30,908 / 30,020 | 6.397 / 6.605 |
| zpaq5 | 718,255 | 0.22090 | 7.999 / 8.283 | 0.406 / 0.393 | 93,084 / 92,872 | 7.974 / 8.230 |

![Calgary totals and resource tradeoffs](../../benchmarks/reports/2026-12-15-fast12.svg)

FAST12 saved 42,714 bytes versus method 5. Median wall time fell
19.75% for encoding and 19.92% for decoding. FAST12 decoded each
file faster by median time. On trans it encoded 11.743 ms slower.
The observed frontier contains AUTO9 and FAST12. FAST12 costs
4,132 bytes over AUTO9 and saves 2,259 bytes over historical
LEAN12. LEAN12 ran at 0.617 / 0.619 MB/s with 56,628 / 55,732 KiB
in its earlier trial. [AUTO10](2026-12-14-nested.md) retains the
size record by 11,418 bytes at 0.227 / 0.222 MB/s and
217,640 / 216,736 KiB in its own run. No dashboard leader changed.

## 2. Transfer and limits

Round six uses seven system files once. The last two were reserved
for this experiment. They share the same toolchain family as prior
tests. Treat the other five as regression data. No file grew by
1% against AUTO9. The XML database and linker used unchanged LMJ2.
The 32 MiB observation applies to these tests. The enforced limit
is 1,000,000,000 bytes of address space per process.

| File | AUTO9 → FAST12 bytes | FAST12 s | MB/s | Peak RSS KiB |
| --- | ---: | ---: | ---: | ---: |
| x86_64-linux-gnu-as | 232,275 → 234,547 | 1.681 / 1.622 | 0.473 / 0.490 | 30,928 / 29,884 |
| freedesktop.org.xml | 188,565 → 188,565 | 0.686 / 0.652 | 3.627 / 3.815 | 22,992 / 23,732 |
| x86_64-linux-gnu-ld.bfd | 230,935 → 230,935 | 1.062 / 0.957 | 1.753 / 1.946 | 19,992 / 20,696 |
| x86_64-linux-gnu-readelf | 216,185 → 217,269 | 1.649 / 1.645 | 0.472 / 0.473 | 30,908 / 29,904 |
| x86_64-linux-gnu-objdump | 123,524 → 124,130 | 0.846 / 0.904 | 0.468 / 0.438 | 29,960 / 29,488 |
| x86_64-linux-gnu-strip | 54,036 → 54,262 | 0.384 / 0.402 | 0.416 / 0.397 | 29,208 / 29,196 |
| x86_64-linux-gnu-nm | 14,436 → 14,547 | 0.121 / 0.131 | 0.374 / 0.344 | 19,360 / 19,524 |

FAST12 is 38,977 bytes below the historical 714,518-byte Calgary
max6 total (0.049 / 0.051 MB/s, 11,053,592 / 11,054,020 KiB).
The selector still uses RMG1 for enwik9. The last complete
161,628,789-byte run measured 0.620 / 0.602 MB/s with
1,026,844 / 860,832 KiB. That encoder exceeded one decimal GB.
Only the [transform stages](2026-12-14-lean.md) have since
passed that cap at full scale. No new enwik9 run occurred here.
Beating max6 at 142,252,605 bytes (0.296 / 0.267 MB/s,
15,713,704 / 14,737,360 KiB) still requires 19,376,185 bytes.
M3 needs 31,628,790. These comparisons use historical hosts.

## 3. Evidence and rejected alternatives

[Single-pass screens](../../benchmarks/reports/raw/2026-12-15-calibration-screen.tsv)
include full headers and exact restoration. Timings are exploratory
and include concurrent load. Do not compare speeds across arms.

| Arm | Bytes | Ratio | Encode / decode s | MB/s | Peak RSS KiB | CPU s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0202-0 | 677,800 | 0.20846 | 6.220 / 6.295 | 0.523 / 0.517 | 56,484 / 55,752 | 6.161 / 6.225 |
| 0202-1 | 677,353 | 0.20832 | 5.533 / 5.551 | 0.588 / 0.586 | 57,304 / 57,000 | 5.438 / 5.511 |
| 0202-2 | 677,103 | 0.20824 | 6.362 / 6.312 | 0.511 / 0.515 | 56,584 / 55,616 | 6.337 / 6.238 |
| 0202-3 | 677,489 | 0.20836 | 5.543 / 5.403 | 0.587 / 0.602 | 56,652 / 55,588 | 5.477 / 5.371 |
| 0203-interp | 674,688 | 0.20750 | 6.466 / 6.350 | 0.503 / 0.512 | 63,924 / 62,908 | 6.440 / 6.339 |
| 0203-3 | 674,176 | 0.20734 | 7.388 / 7.507 | 0.440 / 0.433 | 63,924 / 62,856 | 7.314 / 7.442 |
| 0203-5 | 676,021 | 0.20791 | 5.741 / 6.024 | 0.566 / 0.540 | 63,796 / 63,028 | 5.731 / 6.003 |
| 0203-4 | 676,384 | 0.20802 | 6.241 / 6.366 | 0.521 / 0.511 | 63,804 / 62,916 | 6.165 / 6.327 |
| 0204-tree | 675,027 | 0.20761 | 6.513 / 6.676 | 0.499 / 0.487 | 38,332 / 37,272 | 6.453 / 6.637 |
| 0204-tiny | 675,168 | 0.20765 | 6.350 / 6.547 | 0.512 / 0.497 | 33,880 / 33,064 | 6.319 / 6.527 |
| 0205-high | 675,201 | 0.20766 | 6.496 / 6.574 | 0.501 / 0.495 | 33,960 / 33,224 | 6.446 / 6.450 |
| 0205-frac | 675,541 | 0.20776 | 6.194 / 6.272 | 0.525 / 0.518 | 30,800 / 29,860 | 6.152 / 6.246 |

- [0202](../../docs/rfcs/0202-history-calibration.md) compares zero,
  dense, additive and rank-two corrections as arms 0 through 3.
  The same prefix, odds and error history were available to all
  corrections. Rank two saved 311 bytes. Additive saved 697.
  All missed book2. This rejects the tested factorization.
- [0203](../../docs/rfcs/0203-lean-interpolation.md) compares all
  seven interpolated rows (interp), three interactions (3), four
  local rows (4) and three local rows plus error history (5).
  Only interp and 3 passed all size comparisons. The interactions
  alone gave the smallest sum. Several features changed from 0202,
  so this does not isolate the effect of interpolation.
- [0204](../../docs/rfcs/0204-small-calibration.md) halved the tree
  cap (tree), then pooled byte histories (tiny). Both missed 32 MiB.
- [0205](../../docs/rfcs/0205-fractional-tree.md) switched to high
  product indexing (high), then reduced the cap by an eighth
  (frac). The last step cost 340 bytes. It cleared the memory gate.

The [repeated three-row trial](../../benchmarks/reports/raw/2026-12-15-cal12.tsv)
tested CAL12 before reducing memory. All 338 round trips passed.
The extra 1,365 bytes for FAST12 allow a much smaller table.
Only FAST12 is retained from these experiments.

| Arm | Bytes | Ratio | Encode / decode s | MB/s | Peak RSS KiB | CPU s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| AUTO9 | 671,409 | 0.20649 | 8.336 / 8.285 | 0.390 / 0.392 | 107,844 / 106,948 | 8.188 / 8.226 |
| CAL12 | 674,176 | 0.20734 | 6.288 / 6.476 | 0.517 / 0.502 | 63,932 / 63,044 | 6.245 / 6.411 |
| zpaq5 | 718,255 | 0.22090 | 8.013 / 8.184 | 0.406 / 0.397 | 93,020 / 92,872 | 7.962 / 8.121 |

## 4. Reproduction

Base f8f015b3d2d77aa743685c0ae2b94440dfc80449 with the accompanying
research patch. Linux 6.18.64 x86-64, AMD EPYC 9V74, two CPU quota,
Rust 1.85.0, Python 3.12.14. Use the same libraries, Debian ZPAQ
7.15 binary and Calgary inputs as [RFC 0201](2026-12-14-lean.md).
Pin each job to one CPU. CPU 0 ran CAL12 and CPU 1 ran FAST12.
Independent experiments and checks overlapped. Rotate the three
profiles, with warm-up zero and five measured rounds. Sum seconds
over members before taking each median. Report maximum measured
process RSS per direction via Linux wait4. CPU utilization for
each raw record is 100 times user plus system seconds divided by
wall seconds. Timing includes startup, selection, all model work,
I/O and integrity checks. External cmp and SHA-256 are separate.
No trial encodes. The 28 bytes of per-member framing are counted.
No external model is required. Executables are excluded on both
sides. The multi-method model binary measured 4,262,784 bytes.

~~~sh
cd benchmarks/runners
rustc --edition 2024 -O -C target-cpu=native block_run_model.rs -o /tmp/model
rustc --edition 2024 -O -C target-cpu=native compact_sort.rs -o /tmp/sort
taskset -c 1 python3 lean_bench.py CALGARY LIBSAIS /tmp/model /tmp/sort ZPAQ \
  /usr/bin/as /usr/share/mime/packages/freedesktop.org.xml \
  /usr/bin/ld /usr/bin/readelf /usr/bin/objdump /usr/bin/strip /usr/bin/nm \
  --candidate FAST12 >results.tsv
python3 calibration_audit.py results.tsv FAST12
~~~

For screens use a disposable copy of LEAN12 and the operations
in each RFC. Keep the 0201 selector. Run one sorted Calgary pass
per arm. Use CPU 0 for 0202 arms 0 and 1 and 0203 interp, 3 and
5. Use CPU 1 elsewhere. For CAL12 restore the LEAN12 tree limit
and mask, use the three original interaction indices and map
FC12 and FW12 to CA12 and CW12. Screen builds used LA12 and
LW12 for 0202 and 0203 and CA12 and CW12 for 0204 and 0205.
These disposable payloads are incompatible with normal decoders.
The two integrated trials matched their respective screen hashes
on all members after replacing only the four method bytes.

A next tensor experiment could test whether the three interaction
rows contain a shared residual after interpolation. It needs a new
hypothesis and identical classical features before any format change.
