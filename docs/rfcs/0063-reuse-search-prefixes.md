# RFC 0063: Reuse row prefixes during literal symbol search

- Status: Rejected at the paired speed gate
- Date: 2026-11-30
- Scope: Shared TK32 decoder
- Format change: None

The decoder evaluates eight cumulative boundaries during a backed-off
literal search. Each row currently sums from byte zero at every boundary.
Keep each active row's prefix at the current lower bound. At a midpoint,
add the counts between that bound and the midpoint. Commit the new
prefixes only when the lower bound advances. The first four steps use
whole 16-byte groups. The last four use counts within one group.

Keep the original baseline prefix, adaptive counts, row order, blend
formula, and rounding. Compute each midpoint before updating the lower
bound. The temporary search prefixes hold four counts, each at most
4,096. They reset for each symbol.

Use RFC 0061 as control and the four frozen RFC 0056 streams.
Alternate one warm-up and five paired decode-and-compare runs per stream.
Require positive savings in the sum of medians on each input, at least
2% savings overall, no individual stream more than 2% slower, less than
1 GiB peak process RSS, and exact restoration. Require reproduced encoder
artifacts. If the screen passes, verify full enwik9 with the candidate.

## Result

The sum of decode medians falls 0.424% on reymont and rises
3.285% on the enwik9 window. The 16-probe enwik9 stream
also exceeds the individual slowdown cap. Every pair restores
exactly and each candidate encoder reproduces its frozen stream.
Reject the prefix reuse.

[Experiment report](../../research/experiments/2026-11-30-reuse-search-prefixes.md)
