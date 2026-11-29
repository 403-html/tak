# Combined TK32 row prediction and deeper match search

[RFC 0053](../../docs/rfcs/0053-combined-tk32-selection.md) combines
two encoder trial sets on the same independent files. Each selected
size includes the complete TK32 stream and any transform wrapper.
The decoder executable is excluded for both TAK and xz.

## Calgary and independent Canterbury

| Corpus and profile | Complete bytes | Search s | Search MB/s | Peak encoder KiB | Selected decode s | Decode MB/s | Peak decoder KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| Calgary RFC 0050 | 890,567 | 44.759 | 0.073 | 126,456 | 2.800 | 1.161 | 48,664 |
| Calgary combined | 888,446 | 94.745 | 0.034 | 156,600 | 2.777 | 1.171 | 48,680 |
| Canterbury RFC 0050 | 559,926 | 29.777 | 0.077 | 171,624 | 1.704 | 1.348 | 38,552 |
| Canterbury combined | 559,757 | 63.999 | 0.036 | 171,748 | 1.623 | 1.415 | 38,552 |

Calgary saves 2,121 bytes (0.238%) over RFC 0050. Pic contributes
1,474 bytes with the 216-byte stride and 16-position match chain.
The 64-position chain saves a further 647 bytes across nine files.
This closes 45.1% of the previous gap. The selection remains
2,586 bytes (0.292%) above xz -9. Obj2 and pic account for
15,139 and 8,367 bytes above their individual xz -9 sizes.
Book1 and book2 together save 20,660 bytes against xz -9.

Independent Canterbury saves 169 bytes (0.030%) across five files.
Each new winner uses the 64-position chain. Both size gates pass.
All 400 corpus trials restore exactly and reproduce the corresponding
prior digests. The combined Calgary search more than doubles encode
time, while selected-stream decode time is similar in this screen.

## enwik9 window screen

| Encoder, width zero | Complete bytes | Encode s | Encode MB/s | Peak encoder KiB | Decode s | Decode MB/s | Peak decoder KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| Repriced | 1,008,806 | 6.223 | 0.674 | 109,372 | 2.252 | 1.862 | 40,368 |
| 16-position chain | 997,063 | 5.928 | 0.707 | 113,488 | 2.466 | 1.701 | 40,488 |
| Literal run | 1,009,477 | 5.571 | 0.753 | 109,264 | 1.919 | 2.186 | 40,360 |
| Exact runs | 1,008,919 | 6.105 | 0.687 | 110,256 | 1.849 | 2.269 | 40,400 |
| 64-position chain | 993,972 | 8.281 | 0.506 | 113,508 | 2.326 | 1.804 | 40,368 |

The 64-position chain saves 3,091 bytes (0.310%) against the
16-position chain across the four windows. All 20 trials restore
exactly and the prior artifact digests match. The 64-position chain
passes the 0.25% window gate for a full-file trial. The retained
full-file result is 240,235,687 bytes, 24,561,491 above xz -9
and 43,235,687 above nominal M2.

## Reproduction

Use Calgary's 18 files and Canterbury's 10 independent files. Verify
that Canterbury ptt5 duplicates Calgary pic before excluding it. For
enwik9, use four 1 MiB windows starting at byte offsets 0, 249954304,
499974144, and 749993984, as in RFC 0038.

```console
cargo build --release -p tak-tensor --bin tak-lz-stream
LC_ALL=C python3 benchmarks/runners/tk32_selection.py target/release/tak-lz-stream CALGARY --literal-runs --row-prediction --deep-chain
LC_ALL=C python3 benchmarks/runners/tk32_selection.py target/release/tak-lz-stream CANTERBURY_INDEPENDENT --literal-runs --row-prediction --deep-chain
LC_ALL=C python3 benchmarks/runners/tk32_selection.py target/release/tak-lz-stream ENWIK9_WINDOWS --literal-runs --identity-only --deep-chain
```

Encoder source is `2c49adc8a488cb7adea68ebcc40bd8afa725d1a5`.
Linux 6.18.57, Intel Xeon Platinum 8573C, x86-64, three visible
logical CPUs, 10,207,480 KiB visible RAM, an 8 GiB cgroup limit, and a two-CPU quota.
Rust 1.85.0 release build, Python 3.12.14, one codec thread.
The xz -9 (XZ Utils 5.8.1) comparison uses the retained independent-file and
full-file reference sizes from RFC 0050.

Search time sums the encode wall times. Decode time sums the
wall times of selected artifacts. Peak RSS is the maximum of
the corresponding operations. Timings include startup and file
I/O and exclude the comparison after decode. These figures use
one run per trial and are screening data.

- [Calgary trials](../../benchmarks/reports/raw/2026-11-29-combined-tk32-selection-calgary.tsv)
- [Canterbury trials](../../benchmarks/reports/raw/2026-11-29-combined-tk32-selection-canterbury.tsv)
- [enwik9 window trials](../../benchmarks/reports/raw/2026-11-29-combined-tk32-selection-enwik9-samples.tsv)
