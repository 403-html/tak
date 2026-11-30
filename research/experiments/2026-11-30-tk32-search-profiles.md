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
