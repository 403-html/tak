# TAK Pack

<sub>For coding agents: <a href="AGENTS.md">project instructions</a>.</sub>

TAK is an experimental, lossless compression project written in Rust. It explores classical and **tensor-network-based** compression methods, with a focus on compression ratio, speed, and memory efficiency.

TAK beats gzip -9 on Calgary and enwik9 and beats Zstandard-19 on Calgary.

**Status**: _Experimental_. The best-performing model is not yet integrated into the main CLI. Formats are unstable and should not be used for long-term storage.

## Benchmarks

### Calgary (independent files)

| Compressor | Compressed bytes |
|---|---:|
| xz -9 | 885,860 |
| **TAK (TK32 with parser and byte-shuffle selection, RFC 0050 screen)** | **890,567** |
| TAK (TK32 with optional byte shuffle, RFC 0038 screen) | 893,989 |
| TAK (TK32, RFC 0034 parser) | 906,449 |
| Zstandard -19 | 921,073 |
| gzip -9 | 1,059,335 |

RFC 0050 saves 3,422 bytes over RFC 0038 and leaves Calgary 4,707 bytes
above xz. Every trial restored exactly. The single-run search encoded at
0.074 MB/s with 126,316 KiB peak RSS. The selected streams decoded at
1.166 MB/s with 48,672 KiB peak RSS.
[Benchmark results](research/experiments/2026-11-29-cumulative-tk32-selection.md)


### enwik9 (1 GB)

| Compressor | Compressed size |
|---|---:|
| xz -9 | 215.67 MB |
| Zstandard -19 | 235.33 MB |
| **TAK (TK32 match chain, RFC 0050 screen)** | **240.24 MB** |
| TAK (TK32, RFC 0034 parser) | 243.40 MB |
| gzip -9 | 322.59 MB |

The single-run screen encoded at 0.79 MB/s with 261,816 KiB peak RSS.
The decoder restored and compared every byte at 2.96 MB/s with
113,864 KiB peak RSS. The new artifact is 24,561,491 bytes above xz
and 43,235,687 bytes above M2.

[Benchmark results](research/experiments/2026-11-29-cumulative-tk32-selection.md)

## Build

```console
cargo build --release
cargo test --workspace
```

## Use

```console
cargo run --release -p tak-cli -- compress input.txt -o input.takc
cargo run --release -p tak-cli -- decompress input.takc -o restored.txt
cargo run --release -p tak-cli -- verify input.takc
cargo run --release -p tak-cli -- benchmark input.txt
```

`compress` tests each implemented method and stores the smallest valid frame.
Use `--method raw`, `--method order-0`, or `--method order-1` to run a controlled
experiment.

## Scope

This is a research foundation, not a stable codec or archive application.
The `.takp` archive container, production tensor model, FFI, and stable format
specification will be added only after measurements justify them.

## Research

- [Experiment reports](research/experiments/) cover results, limitations, and reproduction steps.
- [Project RFCs](docs/rfcs/) record proposals and decisions.
- [Benchmark methodology](benchmarks/methodology/phase-1.md) and [raw results](benchmarks/reports/raw/) document how measurements were made.

## License

Licensed under Apache-2.0.

Copyright 2026 Tymoteusz "403-html" Stępień.

