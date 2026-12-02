# TAK Pack

<sub>For coding agents: <a href="AGENTS.md">project instructions</a>.</sub>

TAK Pack is a Rust research project for lossless compression. It tests classical
codecs and tensor-network models for smaller files, practical decode speeds, and
bounded memory.

**Experimental.** The CLI handles single files in the provisional `.takc`
format. The benchmark results below use separate research encoders. Keep the
original files when trying the CLI.

## enwik9 (1 GB)

![enwik9 size milestones in decimal MB. M1 322, M2 197, M3 130, M4 105–110, M5 89. TAK is at 195.47 MB between M2 and M3.](docs/enwik9-milestones.svg)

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
| **TAK** | **844,620** | **195,474,552** |
| xz -9e -T1 with 512 MiB dictionary | — | 199,435,536 |
| xz -9 -T1 | 885,716 | 213,370,900 |
| Zstandard -19 | 921,073 | 235,328,939 |
| gzip -9 | 1,059,335 | 322,591,988 |

- **Calgary.** TAK uses 41,096 fewer bytes than single-threaded xz -9.
  The selection uses the smallest complete verified artifact per file.
  Selected encodes ran at 0.929 MB/s with 126,328 KiB peak RSS.
  Recorded decode times give 2.069 MB/s with 48,672 KiB peak RSS.
  [Calgary report](research/experiments/2026-12-02-conditional-run-tensor.md)
- **enwik9.** TAK uses 39,854,387 fewer bytes than Zstandard -19.
  It is 17,896,348 bytes below `xz -9 -T1`, 3,960,984 bytes below tuned xz,
  and 1,525,448 bytes below M2. Encode ran at 8.367 MB/s with
  714,832 KiB peak RSS. Decode with byte comparison ran
  at 7.426 MB/s with 694,624 KiB peak RSS.
  [enwik9 report](research/experiments/2026-12-02-conditional-run-tensor.md) · [xz reference runs](research/experiments/2026-12-01-enwik9-xz-references.md)

## Research and development

- [Experiment reports](research/experiments/) document results, rejected approaches, and reproduction steps.
- [Benchmark methodology](benchmarks/methodology/phase-1.md) and [raw measurements](benchmarks/reports/raw/) document how the evidence was collected.
- [Project RFCs](docs/rfcs/) record design decisions. The [format specification](docs/standards/TAK-EXP-001.md) describes the experimental CLI stream.
- [Contributing](CONTRIBUTING.md) · [Security reporting](SECURITY.md)

## License

[Apache-2.0](LICENSE) · Copyright 2026 Tymoteusz "403-html" Stępień.
