# Wider TK32 match-chain window

[RFC 0055](../../docs/rfcs/0055-wider-match-chain.md) compares the
retained 1 MiB chain with an 8 MiB chain. Both use 64 probes
and produce existing TK32 streams. The encoder's fixed link
ring uses 28 MiB more memory. The decoder receives the same
stream syntax and uses its existing bounded match history.

## Window and transfer screen

| Input and window | Complete bytes | Encode s | Encode MB/s | Encoder peak KiB | Decode s | Decode MB/s | Decoder peak KiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| enwik9 at 124999680, 1 MiB | 2,372,362 | 12.861 | 0.652 | 125,948 | 3.610 | 2.324 | 50,216 |
| enwik9 at 124999680, 8 MiB | 2,358,044 | 14.357 | 0.584 | 154,576 | 3.672 | 2.284 | 50,208 |
| enwik9 at 624951296, 1 MiB | 2,227,207 | 13.238 | 0.634 | 125,252 | 3.272 | 2.564 | 49,952 |
| enwik9 at 624951296, 8 MiB | 2,214,419 | 16.692 | 0.503 | 153,756 | 3.540 | 2.370 | 49,824 |
| Silesia reymont, 1 MiB | 1,350,529 | 12.916 | 0.513 | 145,896 | 2.184 | 3.035 | 59,828 |
| Silesia reymont, 8 MiB | 1,335,740 | 15.831 | 0.419 | 174,572 | 1.969 | 3.365 | 59,808 |

The two enwik9 windows save 27,106 bytes (0.589%) from the
4,599,569-byte control. The held-out Silesia text saves 14,789
bytes (1.095%). All six streams restore exactly. The control also
reproduces RFC 0053's artifact hash on the first 1 MiB of enwik9.
The wider chain advances to full enwik9. The timings are
single-run screening data.

## Reproduction

Use the full enwik9 input from RFC 0053. Extract two 8 MiB
windows at the listed offsets. Use the unchanged Silesia reymont
file as the transfer check. Confirm all input digests against
the raw data.

```console
cargo build --release -p tak-tensor --bin tak-lz-stream
dd if=enwik9 of=enwik9-124999680 bs=1M iflag=skip_bytes skip=124999680 count=8
dd if=enwik9 of=enwik9-624951296 bs=1M iflag=skip_bytes skip=624951296 count=8
target/release/tak-lz-stream encode-variable-order-deep-chain INPUT ARTIFACT
target/release/tak-lz-stream encode-variable-order-wide-chain INPUT ARTIFACT
target/release/tak-lz-stream decode-variable-order ARTIFACT RESTORED --max-output INPUT_BYTES
cmp INPUT RESTORED
```

Run each encoder in order, using separate artifact paths, and
decode each output before the next trial. Time the encoder and
decoder with `benchmarks/runners/measure.py`. Times include
process startup and file I/O. The byte comparison follows the
timed decode. The experiment uses one run per profile and input.

Encoder source is `eee5fba2a4add9826f79b0164f477e4cca137ca1`
plus RFC 0055. The system uses Linux 6.18.57 on an Intel Xeon
Platinum 8573C (x86-64) with three visible logical CPUs and
10,207,480 KiB visible RAM. The cgroup limits memory to 8 GiB
and limits CPU time to two logical CPUs. The codec uses one
thread. Rust 1.85.0 release build and Python 3.12.14.

- [Window and Silesia trials](../../benchmarks/reports/raw/2026-11-30-wider-tk32-match-chain-screen.tsv)
