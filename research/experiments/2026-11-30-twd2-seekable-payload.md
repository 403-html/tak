# TWD2 direct payload decode

[RFC 0080](../../docs/rfcs/0080-twd2-seekable-payload.md) presents
the embedded TK32 stream as an offset-relative view. The default
Python decoder passes the validated dictionary's end offset to
the Rust decoder. The `--scratch DIRECTORY` option measures the
previous copy-based process with the same codec binary.

| Frozen input | Mode | Complete bytes | Median wall s | Median CPU s | Peak process KiB |
|---|---|---:|---:|---:|---:|
| Silesia dickens | Copy | 2,720,777 | 3.581 | 3.574 | 39,456 |
| Silesia dickens | Direct | 2,720,777 | 3.500 | 3.497 | 39,484 |
| Silesia reymont | Copy | 1,335,918 | 1.667 | 1.661 | 51,908 |
| Silesia reymont | Direct | 1,335,918 | 1.687 | 1.685 | 51,880 |

These are the wrapped arms from RFC 0079, including the reymont
arm that lost selection to plain TK32. Both decoders restore all
bytes exactly in all 24 trials. The sum of median times falls
by 1.16%. Direct decoding removes a scratch allocation equal
to the embedded artifact's length.

## Reproduction

Use the frozen RFC 0079 physical wrappers. Confirm file digests
against the raw rows. Build release `tak-lz-stream`. Measure the
pipeline below with `benchmarks/runners/measure.py --cpu-time`,
including the byte comparison. For copy trials, add
`--scratch DIRECTORY` after the output limit. Use one warm-up
and five measured repetitions per arm. Run direct first on
even repetition numbers and copy first on odd. Exclude both
warm-ups from medians and the maximum measured process RSS.

```console
bash -o pipefail -c 'python3 benchmarks/runners/word_dictionary.py decode target/release/tak-lz-stream "$1" --max-output "$2" | cmp -- "$3" -' tak ARTIFACT INPUT_BYTES INPUT
```

Source `972172d` plus RFC 0080. Linux 6.18.57, Intel Xeon
Platinum 8573C (x86-64), three visible logical CPUs, two-CPU
quota, 10,207,480 KiB visible RAM, and an 8 GiB cgroup limit.
Rust 1.85.0, Python 3.12.14, one codec thread, pinned to CPU 1.

- [Raw paired results](../../benchmarks/reports/raw/2026-11-30-twd2-seekable-payload-screen.tsv)
