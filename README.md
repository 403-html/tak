# TAK Pack

<sub>For coding agents: <a href="AGENTS.md">project instructions</a>.</sub>

TAK Pack is a Rust research project for lossless compression. It tests classical
codecs and tensor-network models for smaller files, practical decode speeds, and
bounded memory.

**Experimental.** The CLI handles single files in the provisional `.takc`
format. The benchmark results below use separate research encoders. Keep the
original files when trying the CLI.

## enwik9 (1 GB)

![enwik9 size milestones in decimal MB. M1 322, M2 197, M3 130, M4 105–110, M5 89. TAK is at 212.70 MB between M1 and M2.](docs/enwik9-milestones.svg)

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
restored every byte exactly.

| Compressor | Calgary bytes | enwik9 bytes |
|---|---:|---:|
| **TAK** | **873,045** | **212,697,919** |
| xz -9 -T1 | 885,716 | 213,370,900 |
| xz -9e -T1 with 512 MiB dictionary | — | 199,435,536 |
| Zstandard -19 | 921,073 | 235,328,939 |
| gzip -9 | 1,059,335 | 322,591,988 |

- **Calgary.** TAK uses 12,671 fewer bytes than single-threaded xz -9. Selected
  encodes took 7.174 s at 0.453 MB/s with 126,328 KiB peak RSS. The full search
  took 163.508 s. Decode ran at 1.097 MB/s with 48,672 KiB peak RSS.
  [Calgary report](research/experiments/2026-11-30-raster-column-scan.md)
- **enwik9.** TAK uses 22,631,020 fewer bytes than Zstandard -19. It is
  672,981 bytes below `xz -9 -T1`, 13,262,383 bytes above the tuned xz result,
  and 15,697,919 bytes above M2. Encode ran at 0.706 MB/s
  with 287,036 KiB peak process RSS. Decode with byte comparison ran
  at 3.266 MB/s with 112,020 KiB peak process RSS.
  [enwik9 report](research/experiments/2026-12-02-twd9-dictionary-amortization.md) · [xz reference runs](research/experiments/2026-12-01-enwik9-xz-references.md)

## Research and development

- [Experiment reports](research/experiments/) document results, rejected approaches, and reproduction steps.
- [Benchmark methodology](benchmarks/methodology/phase-1.md) and [raw measurements](benchmarks/reports/raw/) document how the evidence was collected.
- [Project RFCs](docs/rfcs/) record design decisions. The [format specification](docs/standards/TAK-EXP-001.md) describes the experimental CLI stream.
- [Contributing](CONTRIBUTING.md) · [Security reporting](SECURITY.md)

## License

[Apache-2.0](LICENSE) · Copyright 2026 Tymoteusz "403-html" Stępień.
