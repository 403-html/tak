# TAK Pack

<sub>For coding agents: <a href="AGENTS.md">project instructions</a>.</sub>

TAK Pack is a Rust research project for lossless compression. It tests classical
codecs and tensor-network models for smaller files, practical decode speeds, and
bounded memory.

[**Explore benchmarks and milestones →**](https://403-html.github.io/tak/)

**Experimental.** The CLI handles single files in the provisional `.takc`
format. The benchmarks use separate research encoders. Keep the
original files when trying the CLI.

## Quick start

Use Rust 1.85 or newer. Run the example from the repository root with a file
named `input.txt`.

```console
cargo run --release -p tak-cli -- compress input.txt -o input.takc
cargo run --release -p tak-cli -- verify input.takc
cargo run --release -p tak-cli -- decompress input.takc -o restored.txt
```

## Research and development

[Column sorting](research/experiments/2026-12-17-columns.md) produced
smaller totals and encoded faster than xz -9 on Calgary and Canterbury.
xz decoded faster. [Native MIX12](research/experiments/2026-12-17-native.md)
beat ZPAQ method 5 on size, time and memory on both corpora.

Other tests cover [structured files](research/experiments/2026-12-17-records.md),
[Large Corpus speed](research/experiments/2026-12-17-field-budget.md)
and [Large Corpus size](research/experiments/2026-12-17-large.md).

Earlier results cover [enwik9 under 1 GB](research/experiments/2026-12-16-bounded-pipeline.md),
[Calgary](research/experiments/2026-12-15-calibration.md),
[the smallest Calgary total](research/experiments/2026-12-14-nested.md),
[standard Canterbury](research/experiments/2026-12-16-mixed.md)
and [Debian executables](research/experiments/2026-12-17-targets.md).

- [Experiment reports](research/experiments/) document results, rejected approaches, and reproduction steps.
- [Benchmark methodology](benchmarks/methodology/phase-1.md) and [raw measurements](benchmarks/reports/raw/) document how the evidence was collected.
- [Project RFCs](docs/rfcs/) record design decisions. The [format specification](docs/standards/TAK-EXP-001.md) describes the experimental CLI stream.
- [Contributing](CONTRIBUTING.md) · [Security reporting](SECURITY.md)

## License

[Apache-2.0](LICENSE) · Copyright 2026 Tymoteusz "403-html" Stępień.
