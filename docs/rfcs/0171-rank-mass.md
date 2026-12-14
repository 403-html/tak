# RFC 0171. Evidence across the rank interval

RSJ1 exposes two boundary symbols to its correction layer. A frequent
symbol away from the boundary can change the odds. Its underlying
timescale mixture already uses local counts but the correction cannot
inspect the different timescales directly. Test log ratios of total
run counts on the two sides of each decision over multiple horizons.
Retain the joint predictor and sorting. This is a classical correction.

Screen three 2 MiB slices at offsets 100, 500 and 900 million in the
RFC 0170 sorted column. Compare exact RSJ1 payloads with the same
resets and no side information. These are development diagnostics.
Require 0.1% pooled savings to continue. Test additional corrections
separately before choosing a complete stream. Reserve /usr/bin/ld.bfd
and /usr/share/mime/packages/freedesktop.org.xml for transfer.
Reject any round-trip failure or transfer size above 1.25 times control.
Keep the 1 GiB process limit. M2f requires complete files below
161,713,452 and 731,722 bytes on enwik9 and Calgary respectively.

## 2. Decoder

RMA1 follows RFC 0170 RSJ4 framing, sort, limits, integrity checks and
error handling. Replace the magic by ASCII RMA1 and use the following
RMA0 payload model in each piece. AUTO7 follows AUTO6 and replaces RSJ4
only. No stable identifier or CLI change. No parameters travel separately.

Follow RFC 0169 RSJ1 with the following changes to the final correction.
Keep the first 20 inputs. Extend each weight vector with 32 zeros.
Use the rank magnitude level for groups 0 through 7. Use 8 plus the
number of lower bits still to come for rank residuals. Use groups
16 through 31 unchanged for length bits. Keep the RFC 0157 integer
score and gradient rules with all 52 inputs.

### 2.1. Twenty histograms over byte values

Reset all counts per piece. Observe one symbol per completed run.
Initialize the move-to-front list in byte order. The histograms are

1. Unconditional run symbols over the last 4, 16, 64, 256, 1024,
   4096, 16384 and 65536 completed runs.
2. Successors of the current front over the last 64, 1024, 32768
   and all completed transitions between consecutive runs. The first
   run has no incoming transition.
3. Eight conditional distributions over all completed runs. Initialize
   all keys to zero. First count the completed symbol s under the old
   keys, including on the first run. Before moving s, let f,o,t,u be
   the first four list bytes. Let r be the zero-based rank of s and
   l its run length. Set g to four times the capped level of max(1,r)
   plus the capped level of l, where level is floor of log base two
   and both caps are three. Set the eight new keys to f, o, t, u,
   16s+g, 16f+g, 16s+floor(f/16) and 16s+(f mod 16). Use a separate
   histogram per key and position.

For a rank after the first run, start with the half-open interval
[1,256) of list positions. For magnitude decisions the split is twice
the lower limit. For residuals use the floor of the midpoint. Clamp
the split to the upper limit to handle invalid prefixes safely.
For each histogram let n count visits to bytes in the interval and a
count visits in its left part. Append the RFC 0157 stretch of
floor((4096a+2048)/(n+1)) divided by two, truncating toward zero.
Keep the left part for zero and the right part for one. Reject any
out-of-range final rank. Use 20 zeros on the first rank and for all
length bits. No data from a pending run enters the counts.

### 2.2. Twelve recency inputs

At each decision use f,o,t from the RFC 0169 site, including the move
for length decisions. For rank decisions use boundary bytes a,b
from the same RFC. For lengths set a=f and b=o. Number completed runs
from one. Write Xk for floor(log2(1 + completed runs minus the run
number of the kth most recent X)), taking missing run numbers as zero.
Append the following differences, each multiplied by 128.

    b1-a1 b2-a2 b3-a3 b4-a4 t1-o1 f2-f1
    o2-o1 t2-t1 f4-f2 o4-o2 b2-b1 a2-a1

Counts fit u32 even at the runner limit of 200 million bytes. Evaluate
the frequency numerator and signed dot product in 64 bits. Inputs have
magnitude at most 3456. A gradient product is below 15 million.
The conditional table uses 8 × 4096 × 256 four-byte counts. The
transition table adds 4 × 256 × 256 four-byte counts. Both are bounded.

## 3. Selection

Prefer a smaller model over a new 256 MiB trigram table for a marginal
size change. Separate indicator, weight grouping, length and learning
rate trials are development screens. Preserve their losses as well as
their gains. Check the optimized implementation against the screening
payload hashes. Verify the large artifact and Calgary independently.

## 4. Decision

Retain as an experimental control. The complete enwik9 stream saved
1,399,633 bytes over RSJ4. The two transfer files shrank. The Calgary
streams were identical to AUTO6. This result misses M2f by 253,616
bytes and increases the cost of the entropy stage.
[Measurements](../../research/experiments/2026-12-13-rank-mass.md)
