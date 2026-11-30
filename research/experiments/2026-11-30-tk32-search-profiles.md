# TK32 encoder search budgets

[RFC 0056](../../docs/rfcs/0056-tk32-search-profiles.md) compares
a bounded general-purpose candidate with the maximum-effort
research profile. Both encode one identity TK32 stream per
input. Both use the same streaming decoder.

| Corpus and profile | Complete bytes | Encode s | Encode MB/s | Encode peak KiB | Decode s | Decode MB/s | Decode peak KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| Calgary, 16 positions and 1 MiB | 903,055 | 5.791 | 0.561 | 118,552 | 2.040 | 1.594 | 44,060 |
| Calgary, 64 positions and 8 MiB | 902,362 | 6.982 | 0.466 | 147,212 | 1.963 | 1.657 | 44,064 |
| Silesia reymont, 16 positions and 1 MiB | 1,363,213 | 10.033 | 0.661 | 145,700 | 2.302 | 2.879 | 59,828 |
| Silesia reymont, 64 positions and 8 MiB | 1,335,740 | 16.963 | 0.391 | 174,572 | 2.139 | 3.098 | 59,932 |
| enwik9, 16 positions and 1 MiB (RFC 0050) | 240,235,687 | 1,269.997 | 0.787 | 261,816 | 338.269 | 2.956 | 113,864 |
| enwik9, 64 positions and 8 MiB (RFC 0055) | 237,012,080 | 2,144.971 | 0.466 | 290,492 | 396.406 | 2.523 | 113,984 |

The new screen restores all 38 streams byte for byte. The
16-position profile is 0.077% larger on Calgary and 1.360%
larger on enwik9. It saves 40.9% encode time on Silesia reymont
and adds 7.6% to its decode time. The 2.057% size penalty on
reymont exceeds the pre-set 2% gate, so the general-purpose
candidate stays experimental. The existing commands reproduce
the profile. Neither path performs exhaustive selection.

The Calgary rows use only identity TK32 and exclude the raster
wrapper used by the best 873,045-byte Calgary selection. The
maximum-effort identity row is 16,646 bytes above the matched
885,716-byte xz -9 reference. The best verified enwik9 artifact
is 21,337,884 bytes above xz -9 and 40,012,080 bytes above the
197 MB M2 ceiling.

## Reproduction

```console
cargo build --release -p tak-tensor --bin tak-lz-stream
target/release/tak-lz-stream encode-variable-order-match-chain INPUT GENERAL
target/release/tak-lz-stream encode-variable-order-wide-chain INPUT MAX
target/release/tak-lz-stream decode-variable-order ARTIFACT RESTORED --max-output INPUT_BYTES
cmp INPUT RESTORED
```

For each Calgary file and Silesia reymont, time both encode and
decode with `benchmarks/runners/measure.py`. Verify each decoded
output. The table sums each corpus's wall times and uses its
maximum process RSS. The table excludes comparisons after decode
except in the historical enwik9 rows, which time streaming
comparison with decode. These are one-run screening measurements.

The release codec is from `5ad32eb763994ac64946a9a5ba0d25a96a44a7a4`.
In the raw screen, `general` and `max` are the trial labels for the
two encoder functions. Linux 6.18.57, Intel Xeon Platinum 8573C
(x86-64), three visible logical CPUs, two-CPU quota, 10,207,480 KiB
visible RAM, 8 GiB cgroup limit, Rust 1.85.0, Python 3.12.14,
and one codec thread.

- [Calgary and Silesia trials](../../benchmarks/reports/raw/2026-11-30-tk32-search-profiles.tsv)
- [Recorded enwik9 general candidate](../../benchmarks/reports/raw/2026-11-29-combined-tk32-selection-enwik9.tsv)
- [Recorded enwik9 maximum profile](../../benchmarks/reports/raw/2026-11-30-wider-tk32-match-chain-enwik9.tsv)

## Shared decoder screen

The original decoder clears every counter when a context is replaced.
The candidate clears only groups with nonzero totals. A group's total
is the sum of its 16 nonnegative counters. Skipping a zero group leaves
the model state equivalent.

| Input and profile | Complete bytes | Control median s | Control MB/s | Control peak KiB | Candidate median s | Candidate MB/s | Candidate peak KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| reymont, 16 positions | 1,363,213 | 2.234 | 2.967 | 60,012 | 1.994 | 3.324 | 60,016 |
| reymont, 64 positions | 1,335,740 | 2.091 | 3.170 | 59,908 | 1.776 | 3.731 | 60,016 |
| enwik9 window, 16 positions | 2,376,688 | 3.572 | 2.348 | 50,284 | 2.864 | 2.929 | 50,224 |
| enwik9 window, 64 positions | 2,358,044 | 3.505 | 2.393 | 50,284 | 2.787 | 3.010 | 50,156 |

The sum of medians improves by 12.8% on reymont and 20.2%
on the enwik9 window. All 48 runs, including warm-ups, restore
exactly. The candidate encoders also reproduce all four frozen
streams byte for byte. The decoder needs the same model and
history capacity for both profiles.

Build the original binary at `5ad32eb` and the candidate from
RFC 0056. Use the original binary to encode the reymont input
and the 8 MiB window starting at byte 124999680 in enwik9.
Use both encoder commands listed above for each input. For each
frozen stream, run both decoders using the command below. Use
`measure.py` to record the time and peak process RSS of the entire
decode and comparison pipeline. Run one warm-up and five timed
repetitions per decoder. Run the candidate first for repetitions
0, 2, and 4, and the control first for repetitions 1, 3, and 5.
Report median time and maximum measured RSS with warm-ups excluded.

```console
bash -o pipefail -c '"$1" decode-variable-order "$2" - --max-output "$3" | cmp "$4" -' tak DECODER ARTIFACT INPUT_BYTES INPUT
```

- [Paired decoder trials](../../benchmarks/reports/raw/2026-11-30-tk32-shared-decoder-screen.tsv)

## Full enwik9 decode verification

| Profile | Complete bytes | Candidate decode and compare s | Candidate MB/s | Candidate peak KiB |
|---|---:|---:|---:|---:|
| 16 positions and 1 MiB (RFC 0050) | 240,235,687 | 317.804 | 3.147 | 113,904 |
| 64 positions and 8 MiB (RFC 0055) | 237,012,080 | 285.904 | 3.498 | 113,968 |

The same optimized decoder restores all 1,000,000,000 bytes from
each frozen stream. The input and artifact digests match the
recorded full-file runs. The checksum and 1,000,000,000-byte
output limit remain active. The decoder uses less than 1 GiB.
Time each full verification once, including its streaming byte
comparison, with the pipeline from the paired screen. Use the
paired medians for comparative decoder timing.

The maximum-effort stream has the lower decode time in both
paired screens and in the full-file verification. Each profile
needs its own encode and decode measurements.

- [Full frozen-stream results](../../benchmarks/reports/raw/2026-11-30-tk32-shared-decoder-enwik9.tsv)
