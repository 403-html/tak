# RFC 0311. Reduce inverse index memory per digit

The inverse sorter sets the full decoder memory peak. Each four-way
rank page stores four u32 cumulative counts and W words of 32 digits.
Test W=8, 14 and 16 against W=6. Larger pages amortize counters
but may read more cache lines. Powers of two simplify indexing.
Keep the existing 40-word fallback, index budget and stored format.

Check the RFC 0291 first 32 MiB enwik9 prefix with one warm-up and
five measured rounds in alternating order. Also force inverse-split
on every Calgary file. Require exact restoration, at least 5% lower
prefix peak RSS and median prefix time within 15% of parent. Advance
the smallest RSS passing candidate to full DH01. Require at least 5%
lower full peak child RSS, full decode time within 10% of the 656.973 s
RFC 0305 trial, exact cmp and both digests. Check the same 1 GB budget.
Keep the current fast path if the lower memory path trades away speed.

## Decision

Retain 16 words as an opt-in research build. Compile compact_sort.rs
with --cfg dense_index. The ordinary build keeps six words. Both use
the same input and output and fall back to 40 words when the selected
index exceeds the budget. The denser layout can use more memory when
the ordinary build would already have selected 40 words. This is a
measured tradeoff on enwik9, not a universal memory guarantee.

The candidate passed the historical clock limit of 722.670 s, but
the fresh parent was faster. Peak child RSS fell 15.6%. See the
[report](../../research/experiments/2026-12-28-density.md).
