# Search the full TK32 match window

The candidate uses 64 MiB chain. The control uses 8 MiB chain.
The complete artifacts include their dictionaries and wrapper metadata.

| Input | Control bytes | Candidate bytes | Size difference | Candidate encode MB/s | Encode peak process KiB | Candidate decode and compare MB/s | Decode peak process KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| enwik9-124999680-64MiB | 16,531,274 | 16,530,236 | -1,038 | 0.673 | 418,880 | 1.668 | 85,132 |
| enwik9-624951296-64MiB | 15,940,237 | 15,939,405 | -832 | 0.653 | 419,652 | 1.767 | 86,176 |
| silesia-four | 8,775,250 | 8,775,173 | -77 | 0.340 | 416,604 | 1.991 | 78,732 |

The candidate changes pooled enwik9 size by -1,870
bytes (-0.006%). All streams restore
exactly. Keep the control at the screen gate.

## Reproduction

Use the [RFC 0096 pipeline](2026-12-01-twd9-dictionary-capacity.md).
Take 67,108,864 bytes at each recorded enwik9 offset in the
table and concatenate the Silesia Dickens, Reymont, Samba
and XML files for the transfer input. The raw rows identify
each exact input by digest. Use `--banks 32` in both arms. Replace
`encode-variable-order-wide-chain` with
`encode-variable-order-full-chain` for the candidate.
Decode both with the RFC 0096 release decoder.

Source `65d9386` plus the applicable experimental encoder patch.
Use Linux 6.18.57, Intel Xeon Platinum 8573C, a two-CPU quota,
8 GiB cgroup memory, Rust 1.85.0 and Python 3.12.14. Run one
codec thread for each command. Pin the first window and transfer input to CPU 1 and the second window to CPU 2.
The tests overlap on separate cores. Treat timings as
descriptive single-run screens.

[Raw screening rows](../../benchmarks/reports/raw/2026-12-02-tk32-full-match-chain-screen.tsv)

Apply the [experimental encoder patch](2026-12-02-tk32-full-match-chain.patch)
to source `65d9386` with `git apply --unidiff-zero`, then build
`tak-lz-stream` in release mode. Keep a copy of the original
binary for the control encode and both decodes.
