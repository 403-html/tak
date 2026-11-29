# Row prediction with the bounded match chain

RFC 0051 adds six trials to each RFC 0050 selection. Each of the
three RFC 0039 strides runs with both RFC 0034 and RFC 0046.
The decoder restores the complete TK32 or TRX1 artifacts. All
370 streams restore byte for byte. Each RFC 0050 trial reproduces
the input and artifact sizes and SHA-256 digests.

| Corpus and selection | Complete bytes | Search s | Search MB/s | Peak encoder KiB | Selected decode s | Decode MB/s | Peak selected decoder KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| Calgary RFC 0050 | 890,567 | 43.545 | 0.075 | 126,464 | 2.894 | 1.124 | 48,664 |
| Calgary expanded | 889,093 | 86.141 | 0.038 | 156,584 | 2.933 | 1.108 | 48,664 |
| Canterbury RFC 0050 | 559,926 | 31.268 | 0.073 | 171,648 | 1.648 | 1.394 | 38,552 |
| Canterbury expanded | 559,926 | 59.884 | 0.038 | 171,648 | 1.648 | 1.394 | 38,552 |

Only Calgary pic selects a row predictor. At stride 216 the
match chain produces 50,367 bytes, 11 below the same transform
with the RFC 0034 parser and 1,474 below RFC 0050's choice.
The Calgary saving of 0.166% and zero saving on held-out
Canterbury both miss the pre-set 0.25% threshold. The Canterbury
comparison covers the independent files and contains no matching
fax image once the duplicate ptt5 is removed.

The expanded Calgary screen is 3,233 bytes above xz -9. The
retained Calgary profile remains 4,707 bytes above xz -9.
The retained full enwik9 artifact stays at 240,235,687 bytes,
24,561,491 above xz -9 and 43,235,687 above nominal M2. The
expanded profile did not run on enwik9.

Search time sums all encoding trials and excludes trial decoding
and runner overhead. Decode time sums selected trials. Peak RSS is
the maximum of the corresponding per-trial values. Times are
single-run screening data.

## Reproduction

```console
cargo build --release -p tak-tensor --bin tak-lz-stream
python3 benchmarks/runners/tk32_selection.py target/release/tak-lz-stream DATASET --literal-runs --row-prediction
```

Use independent files and exclude Canterbury ptt5 after comparison
with Calgary pic. Source is c3d8147 plus RFC 0051. Linux 6.18.57,
Intel Xeon Platinum 8573C, three visible logical CPUs, x86-64,
10,207,480 KiB visible RAM, and an 8 GiB cgroup limit. Rust 1.85.0
release build, Python 3.12.14, and one codec thread.

- [Raw Calgary trials](../../benchmarks/reports/raw/2026-11-29-row-prediction-with-match-chain-calgary.tsv)
- [Raw Canterbury trials](../../benchmarks/reports/raw/2026-11-29-row-prediction-with-match-chain-canterbury.tsv)
