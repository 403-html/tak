# RFC 0103: Condition run ranks on the front byte

- Status: Verified and retained in the Calgary selection
- Date: 2026-12-02
- Scope: Maximum-compression encoder research
- Format change: Experimental TBR3 entropy profile

The previous run byte is known before decoding the next
move-to-front rank. Test whether that byte explains rank
probabilities beyond the preceding rank and length categories.
For each rank bit, add a specialized binary model keyed by the
front byte. Blend it with the original context using a weight
that rises from zero to one half over 32 visits. Update both
models after every bit. Keep run-length modeling and all other
settings fixed.

Compare with TBR1 on both enwik9 windows and all 18 Calgary
files. Require at least 0.4% pooled enwik9 savings and a smaller
Calgary aggregate after per-file selection. Include every byte
and verify all restorations with byte comparison. Require under
1 GiB peak process RSS for encode and decode. If both gates pass,
verify full enwik9 before selection.

## Decoding differences

Use the TBR1 layout and 64 MiB block limit with magic TBR3.
Read the current front byte before decoding the rank. Index each
specific probability by that byte and the corresponding original
rank context. Reset every specific probability to 2048 and its
visit count to zero at the block boundary. Compute the probability
as `(general * (64 - visits) + specific * visits) / 64` with
integer truncation. Use this probability for arithmetic coding.
Update both probabilities using the TBR1 rule. Increment the visit
count up to 32. The original length model and frame checks apply.

Use the [RFC 0101 build commands](0101-adaptive-bwt-runs.md).
Append `TBR3` to the wrapper encode command. The wrapper reads
the magic to select the decoder model.

## Screening result

Front conditioning saves 130,076 bytes (0.427%) across the two
enwik9 windows. Allowing it in Calgary selection saves 1,979
bytes. Exact restoration and both memory gates pass.

[Experiment report](../../research/experiments/2026-12-02-bwt-front-conditioned-ranks.md)

## Full enwik9 result

TBR3 uses 201,712,477 bytes and restores the full input exactly.
It saves 892,616 bytes over TBR1. RFC 0104 produces the smaller
full artifact. Keep TBR3 where it wins on independent Calgary
files.
