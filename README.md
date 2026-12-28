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
file sizes at the cost of slower coding.
[DH01](research/experiments/2026-12-21-collation.md) saved 203,517 bytes
on full enwik9 by replacing frequent tokens before sorting. The
staged trial restored every byte under a 1 GB codec budget.
[Batch processing](research/experiments/2026-12-25-token-speed.md)
halved the time spent substituting and expanding tokens on enwik9.
An optional [interleaved inverse sort](research/experiments/2026-12-27-inverse.md)
cut that stage from 391 to 189 seconds in one full enwik9 comparison.
[Reusing the sorted block](research/experiments/2026-12-28-scratch.md)
reduced peak temporary space for that path from 2.71 GB to 904 MB
on enwik9, excluding the restored file.

For files up to 1 MiB, [NRETAIN](research/experiments/2026-12-19-retention.md)
beat lrzip with ZPAQ on all 29 Calgary and Canterbury file sizes.
It took less than half the total time in each direction on both
corpora. [NMEDIUM](research/experiments/2026-12-20-medium.md)
extends that profile through 8 MiB. It beat ZPAQ method 5 on
all three Canterbury Large file sizes and total time in both
directions, with higher peak memory.
[NASSOC](research/experiments/2026-12-20-tiny.md) beat ZPAQ max6 on
Calgary total size with less than 16 MiB peak RSS in both directions.

The [full enwik9 replay](research/experiments/2026-12-21-regime.md) measures the limit of
selecting among the three existing predictors in RMG1.

- [Experiment reports](research/experiments/) document results, rejected approaches, and reproduction steps.
- [Benchmark methodology](benchmarks/methodology/phase-1.md) and [raw measurements](benchmarks/reports/raw/) document how the evidence was collected.
- [Project RFCs](docs/rfcs/) record design decisions. The [format specification](docs/standards/TAK-EXP-001.md) describes the experimental CLI stream.
- [Contributing](CONTRIBUTING.md) · [Security reporting](SECURITY.md)

## License

[Apache-2.0](LICENSE) · Copyright 2026 Tymoteusz "403-html" Stępień.
