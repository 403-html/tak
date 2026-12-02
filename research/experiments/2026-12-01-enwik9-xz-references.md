# Single-threaded xz references on full enwik9

Measure explicit single-threaded XZ Utils 5.8.1 on the same
1,000,000,000-byte enwik9 input as RFC 0096. Compare the stock
`-9` and `-9e` presets and a tuned run that increases the
`-9e` dictionary from 64 MiB to 512 MiB. Keep the default
CRC64 check. Charge the complete .xz file in each case.

| Configuration | Complete bytes | Encode s | Encode MB/s | Encode peak RSS KiB | Decode and compare s | Decode and compare MB/s | Decode peak RSS KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| `xz -9 -T1` | 213,370,900 | 1402.906 | 0.713 | 690,176 | 19.784 | 50.546 | 66,432 |
| `xz -9e -T1` | 211,776,220 | 1577.259 | 0.634 | 690,176 | 18.327 | 54.565 | 66,432 |
| `xz -T1`, 512 MiB dictionary with preset 9e | 199,435,536 | 1668.846 | 0.599 | 5,483,648 | 15.210 | 65.744 | 525,184 |

The smallest measured file uses preset `-9e` with a 512 MiB
dictionary. It uses 16,117,551 fewer bytes than the 215,553,087-byte
RFC 0096 TAK artifact and 12,340,684 fewer than stock `xz -9e -T1`.
The 197 MB M2 target is 2,435,536 bytes below the tuned xz
file and 18,553,087 bytes below the retained TAK artifact.

The earlier [recorded `xz -9` result](2026-11-22-enwik9-screen.md)
was 215,674,196 bytes. That command used XZ Utils 5.8.1 and
omitted an explicit thread flag. The historical comparison
and its size remain in the record. The three new runs each
produced a single .xz block and restored every input byte
exactly.

## Reproduction

Run from the repository root with XZ Utils 5.8.1 and Python
3.12.14. The input SHA-256 is
`159b85351e5f76e60cbe32e04c677847a9ecba3adc79addab6f4c6c7aa3744bc`.
Write each stream to a physical file in RAM-backed scratch.
Replace ARTIFACT with a private path on that filesystem.

```console
env -u XZ_DEFAULTS -u XZ_OPT LC_ALL=C xz -T1 --no-adjust -9 -c -- /tmp/enwik9 > ARTIFACT
env -u XZ_DEFAULTS -u XZ_OPT LC_ALL=C xz -T1 --no-adjust -9e -c -- /tmp/enwik9 > ARTIFACT
env -u XZ_DEFAULTS -u XZ_OPT LC_ALL=C xz -T1 --no-adjust --memlimit-compress=6GiB --lzma2=preset=9e,dict=512MiB -c -- /tmp/enwik9 > ARTIFACT
set -o pipefail
env -u XZ_DEFAULTS -u XZ_OPT LC_ALL=C xz -T1 -dc -- ARTIFACT | cmp -- /tmp/enwik9 -
```

Time the encode command and the full decode comparison pipeline
with `benchmarks/runners/measure.py --cpu-time`. The decode timing
includes `cmp`. Encode timings are for one command each.
The three encodes took a combined 4,649.011 s. Two ran in parallel,
so the sum differs from the elapsed time of the session.

Source `c9df2db`. Linux 6.18.57, Intel Xeon Platinum 8573C
x86-64, three visible logical CPUs, two-CPU quota and an 8 GiB
cgroup memory limit. The `-9` and tuned runs executed in sequence
on CPU 1. The stock `-9e` run used CPU 2 and overlapped other
runs. There was one run per setting. The timings are screening
data and do not support a controlled speed comparison against
RFC 0096. The configuration search covered these three settings.

[Raw measurements](../../benchmarks/reports/raw/2026-12-01-enwik9-xz-references.tsv)
[TAK RFC 0096 result](2026-12-01-twd9-dictionary-capacity.md)
