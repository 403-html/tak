# Deeper bounded match chain

RFC 0052 tests a 64-position chain against the 16-position
chain in RFC 0050. Each file selects by complete artifact size.
All 232 trials restore byte for byte, and all RFC 0050 inputs
and artifacts reproduce their sizes and SHA-256 digests.

| Corpus and selection | Complete bytes | Search s | Search MB/s | Peak encoder KiB | Selected decode s | Decode MB/s | Peak decoder KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| Calgary RFC 0050 | 890,567 | 43.195 | 0.075 | 126,464 | 2.724 | 1.194 | 48,692 |
| Calgary expanded | 889,908 | 50.583 | 0.064 | 126,464 | 2.657 | 1.224 | 48,584 |
| Canterbury RFC 0050 | 559,926 | 28.224 | 0.081 | 171,616 | 1.581 | 1.454 | 38,540 |
| Canterbury expanded | 559,757 | 33.532 | 0.069 | 171,728 | 1.540 | 1.492 | 38,540 |

Calgary saves 659 bytes (0.074%) across ten files. Book2 and
news contribute 471 bytes. Independent Canterbury saves 169 bytes
(0.030%) across five files. Lcet10.txt contributes 133 bytes.
The gains fall below the pre-set 0.25% thresholds. The experiment
ends before the enwik9 sample and full-file runs.

The expanded Calgary screen remains 4,048 bytes above xz -9.
The retained RFC 0050 profile is 4,707 bytes above xz -9.
The retained enwik9 artifact is 240,235,687 bytes, 24,561,491
above xz -9 and 43,235,687 above nominal M2.

Search timings sum all encoding trials. Decode timings sum the
selected trials. Peak RSS is the maximum among the corresponding
operations. These single-run timings include process startup and
file I/O and exclude the comparison after decode.

## Reproduction

```console
cargo build --release -p tak-tensor --bin tak-lz-stream
python3 benchmarks/runners/tk32_selection.py target/release/tak-lz-stream DATASET --literal-runs --deep-chain
```

Use independent files. Exclude Canterbury ptt5 after verifying byte
identity with Calgary pic. Source is 61b0204 plus RFC 0052. Linux
6.18.57 on Intel Xeon Platinum 8573C, x86-64, three visible logical
CPUs, 10,207,480 KiB visible RAM, and an 8 GiB cgroup limit. Rust
1.85.0 release build and Python 3.12.14. One codec thread.

- [Raw Calgary trials](../../benchmarks/reports/raw/2026-11-29-deeper-match-chain-calgary.tsv)
- [Raw Canterbury trials](../../benchmarks/reports/raw/2026-11-29-deeper-match-chain-canterbury.tsv)
