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
The optional [split path](research/experiments/2026-12-28-inplace.md)
reuses work files. For DH01 on enwik9, scratch and destination together peaked
at 904.14 MB during compression and 1,000.28 MB during decompression
in sampled file lengths, excluding the existing source. The destination needs hard links.
[Precomputed odds](research/experiments/2026-12-28-decisions.md)
reduced median decode time by 5.8% on 23 small DH01 inputs.
An [optional inverse index](research/experiments/2026-12-28-density.md)
reduced peak child memory on full enwik9 from 848 to 716 MB.
The default decoded faster in that trial (642 versus 717 seconds).

[Dp78](research/experiments/2026-12-29-support.md#5-full-enwik9)
uses a rank-two model to predict when a sequence of runs will repeat.
It compressed enwik9 to **161,154,235 bytes**, saving 35,216 bytes
over [Dg58](research/experiments/2026-12-29-history.md#3-full-enwik9).
It encoded at 0.713 MB/s and restored every byte at 1.293 MB/s
within the 1 GB budget. Decoding took 6.2% longer in this trial.

On smaller samples, [separating copy predictions from history counts](research/experiments/2026-12-30-sharing.md)
saved 109 compressed bytes across three enwik9 windows and three
across the Calgary pilots compared with [micro](research/experiments/2026-12-29-allocation.md).
A separate memory profile cut history storage from 312 to 130 KiB
per model. A [follow-up](research/experiments/2026-12-30-admission.md)
saved over 2 MiB per pilot decoder but added 6,385 bytes on full enwik9.
[Expanding the five-run history](research/experiments/2026-12-30-capacity.md)
recovered 5,704 of those bytes. Dp78 still leads by 681 bytes.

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
