# RFC 0177. Parallel prefix histories with normalized separators

A phrase broken by a newline and the same phrase on one line give
different PFX1 byte contexts. Its word keys discard punctuation but
lose the ends of words at a separator. Test parallel prediction keys
that normalize case and whitespace. The arithmetic coder continues to
encode each original bit. Neither a case map nor a separator stream
is required. Test the folded contexts separately from longer word
histories. Keep the RFC 0175 panel, caps and gates. Use offsets 100
and 900 million as additional development checks before considering
a larger direct block. Do not select by input name.

## Decision

Reject. Eight additional contexts did not close the gap on book1.
For c-D-I use divisor 2^D. Fold ASCII capitals to lowercase and
ASCII whitespace to space. I=0 uses suffixes of length 2,3,4,5,6,8
plus the current word with the previous byte and with two previous
words. I=1 uses four skipped words at offsets three through six
with the current word, two preceding words, previous word lengths,
previous byte and class history. I=2 uses folded suffixes 3,4,6,8
and word offsets three and four, two preceding words and previous
byte. I=3 adds length two instead of the previous byte.
[Measurements](../../research/experiments/2026-12-14-wrap.md)
