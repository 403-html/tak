# RFC 0081: Rank dictionary words by block coverage

- Status: Rejected at the enwik9 window size gate
- Date: 2026-12-01
- Scope: Maximum-compression encoder research
- Format change: None

Words repeated within one 64 KiB block can already be cheap for
TK32 to encode as local matches. A fixed dictionary may save more
space by substituting words that recur across blocks. Test block
coverage as the dictionary score's frequency term. The control is
RFC 0079's count of every occurrence. The candidate counts a word
at most once per 64 KiB training block. Both multiply their counts
by word length minus two, then break ties by bytewise word order.

Keep the same 8 MiB training prefix, 255-entry limit, word alphabet,
token encoding, wrapper, and wide-chain TK32 encoder. The scoring
mode is an encoder decision. A TWD2 decoder reads either dictionary.

Compare physical artifacts on the two RFC 0078 enwik9 windows.
Test transfer on Silesia dickens and reymont. Count every header
and payload byte. Restore all bytes exactly. Record prepare,
encode, assembly, and decode wall time and peak process RSS for
one screening run per arm. Advance only if the new score saves
at least 0.25% on the pooled enwik9 windows, improves at least
one Silesia file against the original complete-size selection,
and uses less than 1 GiB peak process RSS. On held-out files,
keep the existing selection on a tie or regression.

## Result

Block coverage adds 25,754 complete bytes across the two
enwik9 windows and loses on dickens. It saves 460 bytes
against the previous plain selection on reymont. Stop before
a full encode. Keep occurrence-count scoring as the default.

[Experiment report](../../research/experiments/2026-12-01-twd2-word-coverage.md)
