# Test block sorting after the word transform

[RFC 0100](../../docs/rfcs/0100-block-sorting-baseline.md) tests
the 64-bank word transform with an external block sorter and
entropy coder.

| Inputs | TAK control bytes | Bare libbsc bytes | TWD9 plus libbsc bytes |
|---|---:|---:|---:|
| Two 64 MiB enwik9 windows | 32,220,908 | 27,843,474 | 28,136,651 |
| Calgary, 18 independent files | 873,045 | 805,814 | 923,598 |

The hybrid adds 293,177
bytes across the enwik9 windows. No Calgary hybrid file beats
its bare libbsc control. Every artifact restores exactly.
The hybrid misses its gate. Bare libbsc remains an external
reference and motivates the independent run model in RFC 0101.

## Reproduction

Use the [RFC 0097 inputs](2026-12-02-twd9-dictionary-amortization.md)
and all 18 RFC 0054 Calgary files. Build libbsc at
`6542faafd0c235975e77e219c77f8227f770fe91` in release mode
without OpenMP or CUDA. This run uses GCC/G++ 14.2.0 with
`-O3 -march=native`. Run `bsc e INPUT OUTPUT -b64 -e2` and
`bsc d OUTPUT RESTORED`. For the hybrid prepare the input
with `banked_dictionary.py prepare --banks 64` and run the
same libbsc command on the transformed bytes. The hybrid
artifact consists of ASCII TWB1, the complete dictionary
header and the libbsc file. Read the dictionary header,
decode the remaining bytes with libbsc, apply the TWD9 inverse
transform and compare with the original input. Bound the libbsc
child to 1 GiB address space and cap its decode output at the
original length for bare streams and twice that for the hybrid.

Each stage ran once and peak process RSS for the stage includes
its subprocess. Encode and decode wall times exclude the final
byte comparison. Use Linux 6.18.57, Xeon Platinum 8573C, a two-CPU
quota and 8 GiB cgroup memory. Pin the enwik9 tests to CPU 1
and the Calgary tests to CPU 2. Source `71312d4`.

[Raw results](../../benchmarks/reports/raw/2026-12-02-block-sorting-baseline-screen.tsv)
