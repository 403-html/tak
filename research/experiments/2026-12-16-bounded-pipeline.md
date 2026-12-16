# A complete enwik9 round trip within 1 GB

## 1. Result

[FAST12](2026-12-15-calibration.md) selected RMG1 automatically.
The complete file was **161,628,789 bytes**, or 0.161629 of the
original. It matched the [RFC 0174](2026-12-13-rank-mass.md)
artifact byte for byte. The decoder restored all 1,000,000,000
input bytes. Both comparisons used cmp. This is the first full
validation here with a shared decimal GB budget for the controller
and codec processes. It confirms M2f under that limit. The earlier
encoder alone peaked at 1,026,844 KiB.

[Complete run](../../benchmarks/reports/raw/2026-12-16-global-measured.tsv).
One engineering trial. Wall times include process startup, selection,
sorting, all disk staging, coding and codec checks. The external
monitor polls every 100 ms, so the final interval can include polling
delay. Input and output SHA-256 and external cmp are outside timing.

| Operation | Wall s | MB/s | CPU % | Largest process KiB | Sampled group KiB | Scratch bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Encode | 1,365.800 | 0.732 | 127.84 | 938,520 | 949,248 | 1,999,899,136 |
| Decode | 851.637 | 1.174 | 144.40 | 860,960 | 871,828 | 2,000,000,000 |

The group peaks were 972,029,952 and 892,751,872 bytes. These
are sampled sums of resident memory. Sampling can miss transient
peaks and double-count shared pages. Linux wait4 reports the
largest individual process. CPU percent uses user plus system
seconds divided by elapsed time. Scratch is the sampled sum of
logical temporary file lengths. Allow at least 2 GB of disk scratch
in addition to source and output. File cache and the independent
measurement process are outside the process budget.

### Resource enforcement

The controller has a 28,000,000-byte soft address-space limit.
A wrapper sets the sorter's hard and soft limits to 972,000,000.
During coding, at most two workers each have 486,000,000 bytes.
Each worker replaces its wrapper with exec. These phases do not
overlap. The controller starts with a hard limit of 1,000,000,000
so its children can raise their inherited soft limit. This policy
bounds the participating programs in this experiment. It does
not measure total machine RAM or prevent a hostile program from
changing a soft limit. The benchmark checks the process group
and the peak of individual processes separately.

## 2. Distance to the targets

The exact stream includes 12 header bytes, 8 bytes for the primary
index and CRC, eight four-byte lengths and 161,628,737 payload
bytes. No learned parameters or dictionaries accompany the file.
The Rust model executable was 4,262,784 bytes and the sorter
4,083,568 bytes. Executables, libraries and Python are excluded
from all file sizes.

| enwik9 method | Bytes | Encode / decode MB/s | Peak KiB, largest process |
| --- | ---: | ---: | ---: |
| ZPAQ max6 | 142,252,605 | 0.296 / 0.267 | 15,713,704 / 14,737,360 |
| FAST12 | 161,628,789 | 0.732 / 1.174 | 938,520 / 860,960 |
| Kanzi TPAQX | 161,713,452 | 1.909 / 1.874 | 3,375,976 / 3,016,728 |

[Kanzi](../../benchmarks/reports/raw/2026-12-03-general-purpose-checkpoints.tsv)
and [max6](../../benchmarks/reports/raw/2026-12-14-max6.tsv)
are historical records under different hardware or resource rules.
Only the complete sizes are compared. FAST12 is 84,663 bytes
smaller than Kanzi. Beating max6 requires saving 19,376,185 bytes.
M3 needs 31,628,790 bytes. There is no new size record or tensor
claim. The next size experiment should isolate residual loss by
piece before adding a new predictor.

## 3. Controlled worker test

Use the first 4,000,000 enwik9 bytes, sorted once. Fix eight
500,000-byte pieces. Measure staging and entropy coding on the
same input, with one warm-up and five measured runs per option.
Alternate order each round. Each coded payload with lengths was
932,995 bytes with identical SHA-256 and exact restoration.
This excludes the sort, inverse, CRC and outer header.

| Workers | Encode / decode median s | MB/s |
| --- | ---: | ---: |
| 1 | 4.922 / 4.822 | 0.813 / 0.830 |
| 2 | 2.729 / 2.797 | 1.466 / 1.430 |

[Raw pairs](../../benchmarks/reports/raw/2026-12-16-global-small.tsv)
include child CPU time and cumulative maximum child RSS, which
reached 37,312 KiB across the trial. It cannot distinguish memory
by arm. These timing gains apply only to the entropy stage.
The full trial has no matched one-worker timing.

### Regression and transfer

[Automatic Calgary and forced transfer](../../benchmarks/reports/raw/2026-12-16-global-transfer.tsv)
matched all 18 earlier FAST12 artifact hashes. The Calgary total
was 675,541 bytes in 5.622 / 6.067 s at 0.578 / 0.536 MB/s and
30,752 / 29,868 KiB maximum individual RSS. These files bypass
the worker queue. The full result remains 38,977 bytes below
the [earlier max6](2026-12-15-calibration.md) Calgary total.

Forced RMG1 on readelf and the MIME XML database produced identical
serial and paired artifacts with default extents and with
[250,000-byte pieces](../../benchmarks/reports/raw/2026-12-16-global-multi.tsv).
All outputs passed cmp. These are reused regression inputs.
The short tests used CPU 0 alongside other work. Paired readelf
was slower on one CPU. Do not infer a general speedup. Additional
tests cover a truncated second length, excess length, missing
payload, cross-decoding and odd final pieces.

## 4. Reproduction and limitations

Base 7b7db6a plus this patch. AMD EPYC 9V74, Linux 6.18.64,
x86-64, two logical CPUs, Rust 1.85.0, system Python 3.13.5 for
the controller and Python 3.12.14 for the external monitor.
Use the same enwik9 and libsais as RFC 0201. The transfer checks
and test suite overlapped part of the final serial sort.
Use an empty working directory on disk for global_bench.py.

~~~sh
cd benchmarks/runners
runners=$PWD
rustc --edition 2024 -O -C target-cpu=native compact_sort.rs -o /tmp/sort
rustc --edition 2024 -O -C target-cpu=native block_run_model.rs -o /tmp/model
cd "$(mktemp -d)"
python3 "$runners/global_bench.py" ENWIK9 LIBSAIS /tmp/model /tmp/sort >full.tsv
cmp encoded REFERENCE_RMG1
head -c 4000000 ENWIK9 >prefix
./limit-sort sort prefix ordered
sed s/486000000/476000000/g limit-model >small-model
chmod +x small-model
prlimit --as=48000000:1000000000 /usr/bin/python3 "$runners/piece_bench.py" "$PWD/small-model" ordered >pairs.tsv
~~~

For Calgary use the two generated wrappers with wide_runs.py and
the controller limit above. Set TAK_WIDE_WORKERS=2. Run encode
with FAST12 then decode with the original length. For transfer
repeat with RMG1 using one and two workers and both piece limits.
Use a disposable copy for the smaller PIECE value. It is not
compatible with production research extents.

### Failed measurements

The bundled Python runtime exceeded the controller budget at
startup. The system interpreter passed the codec smoke test.
The separate piece harness needed 48 MB, so each worker there
received 476 MB. The first full encode matched the reference
but the monitor failed while opening a missing procfs children
file. The [next replay](../../benchmarks/reports/raw/2026-12-16-global-repeat.tsv)
passed both byte comparisons. Its children count was zero because
this kernel omits that file. Discard its sampled sum and count.
The final monitor creates a separate session, samples process
group members and requires two concurrent children to be observed.
