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

[EX12](research/experiments/2026-12-17-targets.md) beat ZPAQ method 5 and xz -9
on the Debian x86-64 Python executable and libcrypto shared library.

FAST12 [restored enwik9 within a 1 GB process budget](research/experiments/2026-12-16-bounded-pipeline.md)
and [beat all seven size comparisons on every Calgary file](research/experiments/2026-12-15-calibration.md).
[AUTO10](research/experiments/2026-12-14-nested.md) retains the smallest Calgary total.
[MIX12](research/experiments/2026-12-16-mixed.md) beat ZPAQ method 5 on each Canterbury file and both mixed sequences.

- [Experiment reports](research/experiments/) document results, rejected approaches, and reproduction steps.
- [Benchmark methodology](benchmarks/methodology/phase-1.md) and [raw measurements](benchmarks/reports/raw/) document how the evidence was collected.
- [Project RFCs](docs/rfcs/) record design decisions. The [format specification](docs/standards/TAK-EXP-001.md) describes the experimental CLI stream.
- [Contributing](CONTRIBUTING.md) · [Security reporting](SECURITY.md)

## License

[Apache-2.0](LICENSE) · Copyright 2026 Tymoteusz "403-html" Stępień.
