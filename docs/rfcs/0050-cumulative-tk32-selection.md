# RFC 0050: Evaluate cumulative TK32 encoder selection

- Status: Corpus stages and full enwik9 verified
- Date: 2026-11-29
- Scope: Research encoder selection
- Format change: None

## 1. Hypothesis

RFC 0038's byte shuffle and RFC 0046's match chain address different
sources of redundancy. The chain may retain its gains when paired
with the shuffle. RFC 0049 also found an independent Canterbury gain
on kennedy.xls from literal run pricing. Test how much of each gain
survives when the methods compete on complete files.

## 2. Staged trials

1. Reproduce RFC 0038 by encoding widths 0, 2, 4, and 8 with the
   RFC 0034 encoder. Select the smallest complete file, preferring
   the smaller width on ties. Then try RFC 0046 at width 0 and at
   the selected width. Run one trial if these widths are the same.
2. Keep all choices from stage 1. Also try RFC 0042 and RFC 0049,
   each at width 0 and the width selected by RFC 0038. Run one trial
   per encoder when these widths are the same.

Choose the smallest complete artifact. On ties keep the earliest
choice in the trial order. Encoders write existing TK32 streams.
A nonzero width uses the unchanged RFC 0038 wrapper. The decoder
infers the inverse transform from that existing wrapper and never
needs to identify the selected parser.

## 3. Measurement

Measure stages in order on Calgary and independent Canterbury.
Exclude the verified duplicate ptt5. Retain all trial sizes,
SHA-256 digests, time and peak RSS. Restore every trial byte for
byte. Reproduce the RFC 0038 control digests. Report the cost of
all encodes as well as the cost of decoding selected artifacts.
Use one repetition for the initial screens.

Treat a cumulative saving of at least 0.25% over RFC 0038 on both
corpora as a meaningful gain if all trials restore and peak RSS
stays below 1 GiB. Compare the retained selection with the same
independent-file xz -9 accounting. The result of stage 2 is measured
even if stage 1 falls below its target.

For long inputs, use the four fixed 1 MiB enwik9 samples from RFC 0038
to compare all four encoders at width 0. RFC 0038 already found
that the shuffled widths lose on these samples. Choose one encoder
by the sum of its four complete sample sizes, with the same tie
order as the corpus trials. A follow-up full run requires
at least 0.25% aggregate sample savings relative to the ordinary
unwrapped RFC 0034 profile. Keep the original selected profile if
that threshold fails. Measure only complete artifacts and verify
the full restored stream for any new enwik9 claim.

## 4. Stage 1 result

The match chain reduces the byte-shuffle selection to 890,575 bytes
on Calgary and 578,735 on independent Canterbury. Every trial
restores exactly. The raw rows and methodology are in the
[experiment report](../../research/experiments/2026-11-29-cumulative-tk32-selection.md).


## 5. Stage 2 and enwik9 sample screen

The cumulative selection is 890,567 bytes on Calgary and 559,926
on independent Canterbury. It saves 3,422 and 24,522 bytes over
RFC 0038. All 202 trials restore exactly. Both corpora pass.

The enwik9 samples choose the RFC 0046 parser at width zero. Its
complete streams total 997,063 bytes, 11,743 below the RFC 0034
control. All 16 sample trials restore exactly. The sample gate
passes for a complete enwik9 trial.

## 6. Full enwik9 result

The selected RFC 0046 encoder produces a complete 240,235,687-byte
TK32 artifact. Streaming comparison confirms that all 1,000,000,000
bytes restore exactly. The artifact is 24,561,491 bytes above xz -9.
