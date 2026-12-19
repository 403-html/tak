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

[AUTO11](research/experiments/2026-12-17-lags.md) is the smallest
measured TAK profile on Calgary and standard Canterbury. It reduces
file sizes at the cost of slower coding. Its large-file path keeps
the [existing enwik9 result under 1 GB](research/experiments/2026-12-16-bounded-pipeline.md).

For files up to 1 MiB, [NRETAIN](research/experiments/2026-12-19-retention.md)
beat lrzip with ZPAQ on all 29 Calgary and Canterbury file sizes.
It took less than half the total time in each direction on both
corpora. [NPROSE](research/experiments/2026-12-19-cache.md) used
about 32 MiB less memory and decoded faster. [NMASS](research/experiments/2026-12-17-mass.md)
trades larger files for faster coding. It beat 7-Zip PPMd on total
size and xz -9 on encode time on both corpora.

- [Experiment reports](research/experiments/) document results, rejected approaches, and reproduction steps.
- [Benchmark methodology](benchmarks/methodology/phase-1.md) and [raw measurements](benchmarks/reports/raw/) document how the evidence was collected.
- [Project RFCs](docs/rfcs/) record design decisions. The [format specification](docs/standards/TAK-EXP-001.md) describes the experimental CLI stream.
- [Contributing](CONTRIBUTING.md) · [Security reporting](SECURITY.md)

## License

[Apache-2.0](LICENSE) · Copyright 2026 Tymoteusz "403-html" Stępień.
