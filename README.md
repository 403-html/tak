# TAK Pack

<sub>For coding agents: <a href="AGENTS.md">project instructions</a>.</sub>

TAK is an experimental, lossless compression project written in Rust. It explores classical and **tensor-network-based** compression methods, with a focus on compression ratio, speed, and memory efficiency.

TAK beats xz -9, Zstandard-19, and gzip -9 on independent Calgary files. It also beats Zstandard-19 and gzip -9 on enwik9.

**Status**: _Experimental_. The best-performing model is not yet integrated into the main CLI. Formats are unstable and should not be used for long-term storage.

## Benchmarks

### Calgary (independent files)

| Compressor | Compressed bytes |
|---|---:|
| **TAK** | **873,045** |
| xz -9 (1 thread) | 885,716 |
| Zstandard -19 | 921,073 |
| gzip -9 | 1,059,335 |

The RFC 0054 selection is 12,671 bytes below single-threaded xz -9.
Every trial restored exactly. Encoding the selected streams took 7.174 s
(0.453 MB/s, 126,328 KiB peak RSS). The full search took 163.508 s.
Selected streams decoded at 1.097 MB/s with 48,672 KiB peak RSS.
[Benchmark results](research/experiments/2026-11-30-raster-column-scan.md)

### enwik9 (1 GB)

![enwik9 size milestones in decimal MB. M1 322, M2 197, M3 130, M4 105–110, M5 89. TAK is at 229.78 MB between M1 and M2.](docs/enwik9-milestones.svg)

<sub><strong>M1</strong> Smaller than gzip archives · <strong>M2</strong> Smaller than xz archives · <strong>M3</strong> Cut storage costs further · <strong>M4</strong> Approach specialist compressor sizes · <strong>M5</strong> Challenge the smallest archives</sub>

| Compressor | Compressed size |
|---|---:|
| xz -9 | 215.67 MB |
| **TAK** | **229.78 MB** |
| Zstandard -19 | 235.33 MB |
| gzip -9 | 322.59 MB |

The RFC 0091 word dictionary and TK32 encode ran at 0.84 MB/s with
274,752 KiB peak process RSS. The decoder restored and compared every byte
at 3.78 MB/s with 106,144 KiB peak process RSS. The artifact is
5,551,540 bytes below Zstandard -19, 14,103,203 bytes above
xz -9, and 32,777,399 bytes above M2.

[Benchmark results](research/experiments/2026-12-01-twd7-larger-training-budget.md)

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

