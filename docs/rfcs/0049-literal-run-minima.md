# RFC 0049: Minimize frozen literal run costs within a segment

- Status: Rejected at Calgary complete-artifact gate
- Date: 2026-11-25
- Scope: Classical encoder search
- Format change: None

## 1. Hypothesis

RFC 0042 tracked one best literal path at each position. A path with
a different run start can become cheaper when one run crosses a
length bucket. Find the cheapest literal run ending at each position
without discarding any legal run start.

Shortest-path LZ parsing is described by Ferragina, Nitto, and
Venturini. Libdeflate also minimizes estimated costs over a bounded
block. This RFC derives a separate recurrence for TAK's grouped
literals and retains the existing TK32 match graph.

- [Bit-Optimal Lempel-Ziv Compression](https://arxiv.org/abs/0802.0835)
- [Libdeflate near-optimal parser](https://github.com/ebiggers/libdeflate/blob/master/lib/deflate_compress.c)

## 2. Recurrence

Let P[j] be the prefix sum of estimated literal byte prices,
M[i] the best path cost ending in a match at i, T the literal
type price, and B[L] the frozen literal length price including
its raw remainder width. An open run ending at j can start at
any reachable match boundary i < j. Its cost is

```text
P[j] + T + min_{0 <= i < j} (M[i] - P[i] + B[j-i]).
```

For a given length bucket, B is constant. Maintain a deque of
increasing reduced costs M[i] - P[i] over its moving interval
of legal starts. Add the new start, remove expired starts, and
use the minimum at the front. Keep the earliest start on ties.
Check buckets from shortest to longest. For an open run carried
into the segment with length c, also consider
P[j] + B[c+j] - B[c], with priority on ties. Carrying a run
forbids starting another literal block at position zero.
The solver backtracks the winning source boundary.

Keep RFC 0034's match candidates, match length set, prices, forced
matches, segment boundaries, and TK32 decoder. The recurrence
minimizes the frozen segment cost over these legal edges, subject to
floating-point rounding. It does not optimize the adaptive coder's
actual output size. Each deque entry enters and leaves at most once
per bucket. Literal relaxation takes O(n log n) time and O(n) space
over the segment because the length intervals are disjoint.

## 3. Gates

Compare complete RFC 0034, RFC 0042, and RFC 0049 streams on all
18 independent Calgary files, then on ten independent Canterbury
files. Exclude ptt5 because it duplicates Calgary pic. Run both
corpora regardless of the first result. Verify every restoration.
Record physical lengths and hashes, wall time, throughput, and RSS.
Only advance to byte-shuffle and full enwik9 evaluation if both
corpora save at least 0.25% over RFC 0034 with peak RSS below 1 GiB.
The initial one-run timing is a screen.

## 4. Result

The exact-run profile is 906,789 bytes on Calgary. It saves 710
bytes against the RFC 0042 approximation and grows by 340 against
RFC 0034. Independent Canterbury falls from 590,818 to 573,234
bytes, driven by kennedy.xls. RFC 0042 reaches 561,074 bytes there.
All 84 streams restore exactly. The Calgary gate fails. Stop
before transform selection and full enwik9.

[Experiment report](../../research/experiments/2026-11-25-literal-run-minima.md)
