# TAK Pack

<sub>For coding agents: <a href="AGENTS.md">project instructions</a>.</sub>

TAK Pack is a Rust research project for lossless compression. It tests classical
codecs and tensor-network models for smaller files, practical decode speeds, and
bounded memory.

**Experimental.** The CLI handles single files in the provisional `.takc`
format. The benchmark results below use separate research encoders. Keep the
original files when trying the CLI.

## enwik9 (1 GB)

![enwik9 size milestones in decimal MB. M1 322, M2 197, M3 130, M4 105–110, M5 89. TAK is at 168.73 MB between M2 and M3.](docs/enwik9-milestones.svg)

<sub><strong>M1</strong> Smaller than gzip archives · <strong>M2</strong> Smaller than xz archives · <strong>M3</strong> Cut storage costs further · <strong>M4</strong> Approach specialist compressor sizes · <strong>M5</strong> Challenge the smallest archives</sub>

## Quick start

Use Rust 1.85 or newer. Run the example from the repository root with a file
named `input.txt`.

```console
cargo run --release -p tak-cli -- compress input.txt -o input.takc
cargo run --release -p tak-cli -- verify input.takc
cargo run --release -p tak-cli -- decompress input.takc -o restored.txt
```

## Benchmarks

Sizes include stream headers and required metadata. Calgary totals 18
independently compressed files. enwik9 is one 1 GB file. Both TAK results
restored every byte exactly. Measured compressors are ordered by enwik9 size, smallest first.

| Compressor | Calgary bytes | enwik9 bytes |
|---|---:|---:|
| M2f · Kanzi TPAQX | 731,722 | 161,713,452 |
| M2e · libbsc / bsc | 805,814 | 164,205,798 |
| M2d · ZPAQ method 5 | 718,255 | 168,590,741 |
| **TAK** | **677,023** | **168,732,554** |
| M2c · lrzip + ZPAQ | 730,326 | 169,690,184 |
| M2b · bzip3 | 802,791 | 169,990,721 |
| M2a · 7-Zip PPMd | 782,131 | 178,828,757 |
| xz -9e -T1 with 512 MiB dictionary | — | 199,435,536 |
| xz -9 -T1 | 885,716 | 213,370,900 |
| Zstandard -19 | 921,073 | 235,328,939 |
| gzip -9 | 1,059,335 | 322,591,988 |
| M2g · ZPAQ custom max6 | Unmeasured | Unmeasured |
| M3a · PAQ8PX | Unmeasured | Unmeasured |
| Raw input (uncompressed) | 3,251,493 | 1,000,000,000 |

M2a–M2g and M3a require smaller verified artifacts on **both** Calgary and enwik9. **M2c reached.** AUTO4 beat lrzip + ZPAQ by 53,303 bytes on Calgary and 957,630 on enwik9. Unmeasured cells await a higher-memory run. [Checkpoint profiles, availability, RAM and timings](benchmarks/reports/2026-12-03-general-purpose-checkpoints.md)

- **Calgary.** AUTO4 used 208,693 fewer bytes than single-threaded xz -9.
  On a shared host, median encoding over six paired rounds ran at 0.122 MB/s with 107,672 KiB peak RSS.
  Decoding with byte comparison ran at 0.121 MB/s with 106,888 KiB peak RSS.
  Decode time fell 19.1% against the same-session control. [Calgary report](research/experiments/2026-12-13-prefix-state.md)
- **enwik9.** TAK uses 66,596,385 fewer bytes than Zstandard -19.
  It is 44,638,346 bytes below `xz -9 -T1`, 30,702,982 bytes below tuned xz,
  and 28,267,446 bytes below M2. On a shared host, AUTO4 encoded at 1.406 MB/s with
  958,496 KiB peak RSS. Decode with byte comparison ran
  at 1.283 MB/s with 880,804 KiB peak RSS.
  [enwik9 report](research/experiments/2026-12-12-prefix-experts.md) · [xz reference runs](research/experiments/2026-12-01-enwik9-xz-references.md)

## Research and development

- [Experiment reports](research/experiments/) document results, rejected approaches, and reproduction steps.
- [Benchmark methodology](benchmarks/methodology/phase-1.md) and [raw measurements](benchmarks/reports/raw/) document how the evidence was collected.
- [Project RFCs](docs/rfcs/) record design decisions. The [format specification](docs/standards/TAK-EXP-001.md) describes the experimental CLI stream.
- [Contributing](CONTRIBUTING.md) · [Security reporting](SECURITY.md)

## License

[Apache-2.0](LICENSE) · Copyright 2026 Tymoteusz "403-html" Stępień.
