# RFC 0249. Local rank mass under the xz time budget

NSLIM loses Calgary to bzip3 if pic is omitted. A live rank interval
can hold very different probability mass for different preceding
symbols. Test a reduced RFC 0171 predictor on SL04. Add three
recent frequency windows and the full front-to-successor counts.
Ablate conditional and recent evidence separately. Test boundary
ages if a feature appears redundant. Preserve other NSLIM routes.

Screen complete Calgary files against NSLIM. Aim below 782,131
bytes (historical PPMd) and below bzip3 without pic, with less
total encode time than xz -9. Check standard Canterbury and
independent text after freezing. Reserve the first MiB each of
bible.txt and world192.txt, and the first and last MiB of enwik9
as reused transfer data. Include fresh documentation files.
Stop on byte errors, a 1 GB address violation or a member above
1.25 times xz size. Confirm with one warm-up and five rounds.
No change to the public stream. Use disposable builds for pilots.

## 1. Decoder

NMASS uses the [NSLIM frame and router](0248-slim.md).
Replace only the sorted SL04 fallback with ASCII SM04. Keep its
primary index, extent checks, CRC, output limit and rejection rules.
Old streams retain their original semantics. The command is
`small-mass INPUT OUTPUT`. Decode with `small-unpack`. No
external state or new header fields. The 1 MiB maximum still applies.

Use the SL04 predictor with six extra inputs after the original six.
Initialize the extra weights to zero. Retain the same training rule.
The first four inputs use the following histograms of run symbols.

1. Count the last 16 completed runs.
2. Count the last 256 completed runs.
3. Count the last 4096 completed runs.
4. Count all completed transitions from the front symbol to each
   possible next symbol. Do not count a transition into the first run.

Start empty. Record one symbol per run regardless of byte length.
Update only after the entire run. In each window include all available
runs if fewer than its capacity have occurred.

Set the four inputs to zero on the first run and on length decisions.
Otherwise start each rank with interval [1,256) in the current
move-to-front order. Index zero cannot recur immediately.
For each decision calculate the following integers.

```text
mid = min(2 * lo, hi) for magnitude, floor((lo + hi) / 2) for residual
for each histogram in order:
    T = sum over symbols at positions [lo, hi)
    L = sum over symbols at positions [lo, mid)
    q = floor((4096 L + 2048) / (T + 1))
    input = truncate_toward_zero(S(q) / 2)
decode one bit using the complete twelve inputs
if one: lo = mid
if zero: hi = mid
```

S is the [RFC 0157](0157-run-mixing.md) log odds table. Empty
intervals have zero mass. Reject out-of-range ranks before indexing.
At most 2^20 − 1 transitions contribute, so the numerator fits u32.
The conditional table has 65,536 u32 entries. A ring of 4096 bytes
supplies all three evictions. Keep totals for the surviving side to
avoid rescanning the entire permutation.

For the last two inputs take a, b, age and size exactly as defined
in [RFC 0169](0169-rank-boundaries.md), including the first rank
adjustment and the length case. Append 128 times age(b) minus
128 times age(a), then 128 times size(a) minus 128 times size(b).
Use completed runs only. Both inputs have magnitude at most 2560.
The existing signed 64-bit dot product and 32-bit updates suffice.

## 2. Decision

Retain NMASS for small-file experiments. It clears the PPMd size
and xz time targets. The two comparison algorithms each retain speed
advantages. Read the [measurements](../../research/experiments/2026-12-17-mass.md)
for subset losses and transfer limits.
