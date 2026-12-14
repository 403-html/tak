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

[LEAN12](research/experiments/2026-12-14-lean.md) beat ZPAQ method 5
on size and median encode and decode time for all 18 Calgary files.
[AUTO10](research/experiments/2026-12-14-nested.md) still produces the
smallest Calgary total. Both research profiles use the same large-file method.

- [Experiment reports](research/experiments/) document results, rejected approaches, and reproduction steps.
- [Benchmark methodology](benchmarks/methodology/phase-1.md) and [raw measurements](benchmarks/reports/raw/) document how the evidence was collected.
- [Project RFCs](docs/rfcs/) record design decisions. The [format specification](docs/standards/TAK-EXP-001.md) describes the experimental CLI stream.
- [Contributing](CONTRIBUTING.md) · [Security reporting](SECURITY.md)

## License

[Apache-2.0](LICENSE) · Copyright 2026 Tymoteusz "403-html" Stępień.
