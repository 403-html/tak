# RFC 0101: Code runs in block-sorted data

- Status: Verified and retained in the Calgary selection
- Date: 2026-12-02
- Scope: Maximum-compression encoder research
- Format change: Experimental TBR1 wrapper

Use a Burrows–Wheeler transform to group suffix contexts. Code
maximal runs by their move-to-front rank and length. Condition
the rank on the previous rank and run length. Condition the length
on the selected byte and rank. Use independent adaptive binary
distributions for magnitude and residual bits. This tests a TAK
entropy model with the external libsais transform. No external
entropy coder contributes to the candidate.

Use 64 MiB blocks, the two RFC 0097 enwik9 windows, and all 18
independent Calgary files. Charge every header and all entropy
bytes. Verify every restoration with byte comparison. On Calgary
select the smaller verified candidate or RFC 0054 artifact per
file and report both the unselected and selected totals. Advance
to full enwik9 if the two windows together save at least 5% over
the RFC 0097 artifacts, the selected Calgary aggregate is
smaller, and encode and decode peak process RSS stay below
1 GiB. Keep the RFC 0054 choice on ties. Compare the full result
with tuned xz at 199,435,536 bytes.

## Decoder

TBR1 begins with ASCII TBR1 and an unsigned 64-bit little-endian
original length. The maximum length is 2^32 minus one. The
rest consists of blocks in input order. Each block contains
four unsigned 32-bit little-endian fields followed by its
arithmetic code bytes.

| Block offset | Field |
|---:|---|
| 0 | Original block length |
| 4 | One-based libsais primary index |
| 8 | Arithmetic payload length |
| 12 | CRC-32/ISO-HDLC of the original block |
| 16 | Arithmetic payload |

Each block except the last holds exactly 64 MiB. The last
contains the remaining original bytes. An empty stream has
no blocks. The primary index is in 1 through the block length.
The payload length is between 1 and twice the block extent
plus eight. Reject excess bytes after the last block and
require a caller-supplied output limit.

Reset the move-to-front order to bytes 0 through 255 and
reset the previous rank and length magnitudes to zero at the
start of each block. Decode maximal runs until the transformed
block extent is reached. The first run codes its zero-based
rank plus one. Later runs code their zero-based rank directly,
so their rank is at least one. After decoding each rank move
the selected byte to the front. Reject an index outside the
list.

To decode a positive integer, read bits until a zero or the
magnitude cap. The number of initial ones is the magnitude.
Then read that many residual bits, most significant first.
The integer is two to the magnitude plus the residual.
The rank cap is eight. Index each rank magnitude probability
by the previous rank magnitude, the previous length magnitude
clamped to seven, and the unary bit index. Rank residual
probabilities use the same context and the binary prefix
including the implicit leading one. The length cap is 26.
Each length magnitude probability uses the selected byte,
current rank magnitude, previous length magnitude clamped
to three, and unary bit index. Each length residual probability
uses the byte, current rank magnitude, length magnitude, and
bit position. Update the retained magnitudes after their
integer is decoded. Reject a run exceeding the remaining extent.

Each probability estimates zero in units of 1/4096 and starts
at 2048. For one, subtract the greater of one and the probability
divided by 32 with integer truncation. For zero, add the greater
of one and the complement divided by 32 with integer truncation.
Clamp the resulting probability to 1 through 4095.

The arithmetic coder uses an inclusive unsigned 32-bit interval.
Split at low plus the truncated product of interval width and
zero probability divided by 4096. Zero selects the interval below
the split. One selects the interval from the split upward. Use
ordinary half-range and middle-half arithmetic renormalization,
consuming bits most significant first. Initialize the code value
from 32 bits. The decoder may read at most 30 virtual zero bits
after the payload.

To reverse the transform, insert a sentinel smaller than every
byte at zero-based index equal to the primary field. Call this
column L. Sort L into column F with stable ordering for ties.
The map sends each position in L to the position of that same
occurrence in F. Start at the sentinel position in L. Follow
the map once for each output byte and take the byte in L at the
resulting position. Write these bytes in reverse order. A valid
cycle visits all original bytes before returning to the sentinel.
Check the original block CRC before writing the block. Reject
invalid fields, truncation and checksum errors. This format has
no TAK-C identifier.

## Build and verification

Use the libsais implementation from libbsc source
`6542faafd0c235975e77e219c77f8227f770fe91`. Build libsais and
the bundled allocator as a shared library. Libbsc entropy and
match predictors are unused.

```console
gcc -O3 -march=native -fPIC -c LIBBSC/libbsc/bwt/libsais/libsais.c -o libsais.o
g++ -std=c++17 -O3 -march=native -fPIC -shared libsais.o LIBBSC/libbsc/platform/platform.cpp -o libsais.so
rustc --edition 2024 -C opt-level=3 -C strip=symbols benchmarks/runners/block_run_model.rs -o block-run-model
python3 benchmarks/runners/block_runs.py encode ./libsais.so ./block-run-model INPUT ARTIFACT
python3 benchmarks/runners/block_runs.py decode ./libsais.so ./block-run-model ARTIFACT RESTORED BYTES
cmp INPUT RESTORED
```

## Result

The pooled enwik9 windows save 1,752,176 complete bytes
(5.438%). The Calgary selection saves 25,731 bytes across
11 of the 18 inputs using the existing choices as fallback.
All candidates restore exactly. The verified full enwik9
artifact uses 202,605,093 bytes and remains 3,169,557 bytes
above tuned xz.

[Experiment report](../../research/experiments/2026-12-02-adaptive-bwt-runs.md)
