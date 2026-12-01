# Batch inverse dictionary token replacement

[RFC 0094](../../docs/rfcs/0094-batch-word-dictionary-decode.md)
tests replacing the Python inverse transform's marker loop with
one compiled substitution pass per input block. The test reuses
the complete RFC 0091 TWD7 artifacts and the same inner decoder.

| Input | Complete bytes | Control median s | Candidate median s | Time difference | Candidate MB/s | Control peak process KiB | Candidate peak process KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| enwik9-124999680-16MiB | 4,478,609 | 5.615 | 5.458 | -2.80% | 3.074 | 49,952 | 49,988 |
| enwik9-624951296-16MiB | 4,281,689 | 5.078 | 5.467 | +7.65% | 3.069 | 49,572 | 49,604 |
| dickens | 2,674,001 | 3.706 | 3.541 | -4.45% | 2.878 | 38,720 | 38,724 |
| samba | 4,311,120 | 5.383 | 5.158 | -4.17% | 4.189 | 64,804 | 64,836 |

The sum of per-file median times is 19.782 s for
the control and 19.623 s for the candidate.
The measured reduction is 0.80%. The maximum peak process
RSS increase on any file is 36 KiB. All 48 decode and
compare commands pass. The second enwik9 window exceeds the per-file
slowdown limit. Keep the existing decoder.

Candidate preparation and search are outside the timed interval.
Each file uses one warm-up pair and five measured pairs. The
test alternates pair order and keeps artifact digests identical.
Peak memory is the maximum child process RSS across measured
runs. The raw rows include wall and CPU time and RSS.

## Reproduction

Build the release `tak-lz-stream` executable. Reproduce the four
[RFC 0091 artifacts](2026-12-01-twd7-larger-training-budget.md)
with the original 96-code palette and verify their complete
digests with the RFC 0091 raw screen. Compare the control and
candidate versions of `word_dictionary.py decode` on each
artifact. Pipe restoration into `cmp` with `pipefail` set.
Use the exact original input length as `--max-output`.
Measure the pipeline with `measure.py --cpu-time`. Set
`LC_ALL=C` and pin a single codec thread to CPU 1.

Use source `ba42941` for the control. Apply the
[candidate patch](2026-12-01-batch-word-dictionary-decode.patch)
to a copy of the runner for the other arm.
Host, Python and Rust versions, CPU affinity and memory cap
match the RFC 0088 measurements.

[Raw trials](../../benchmarks/reports/raw/2026-12-01-batch-word-dictionary-decode.tsv)

## Decoder CPU attribution

| Input | Python wrapper CPU s | TK32 process CPU s |
|---|---:|---:|
| enwik9-124999680-16MiB | 0.443467 | 4.729616 |
| enwik9-624951296-16MiB | 0.452765 | 4.704467 |

TK32 accounted for 91.3% of the combined wrapper and TK32
CPU time on these two windows. The measurements exclude
`cmp` from the CPU share. Both decodes restore exactly.
These single-run CPU shares apply to the two test windows.
They do not estimate full enwik9 wall time.

To reproduce the attribution, call the control's `decode`
and flush its output in one Python process. Take the
`time.process_time()` difference around those calls. Record
user plus system CPU seconds from
`resource.getrusage(resource.RUSAGE_CHILDREN)` after the
TK32 subprocess exits. Pipe restored bytes into `cmp`
as in the paired trials.

[Raw CPU attribution](../../benchmarks/reports/raw/2026-12-01-batch-word-dictionary-decode-components.tsv)
