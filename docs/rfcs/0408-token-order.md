# RFC 0408. Order the substituted symbols

Can a permutation of only the selected dictionary assignments
preserve more common prefixes or endings in sorted neighborhoods?
RFC 0283 changed the whole alphabet. Here retain every literal,
the selected words, their total coverage, the set of assigned
codes, all DT04 predictors and the original decoder.

Compare ordinary gain order with lexical order, reverse spelling
order (compare words from the last byte), decreasing occurrence
count and reversed gain order. The last controls for changing
assignments without grouping similar spellings. Use ascending
vacant codes. The dictionary already transmits the mapping.
Count it in every file. No public format change or search.

Use RFC 0404 complete development and transfer panels with
the 1 GB limit. Require exact restoration, at least 0.05%
smaller pooled development size than DT04, two window wins
and a win over reversed gain. Advance only the smallest
qualifying order. Require both transfer sums to shrink and
median decode time within 10% on each panel before full scale.

## Decision

Reject lexical order. It saved 573 development bytes and 284 on
Calgary but added 45 across the endpoints.
See the [report](../../research/experiments/2026-12-31-order.md).
