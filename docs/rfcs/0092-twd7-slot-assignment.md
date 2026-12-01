# RFC 0092: Optimize TWD7 dictionary slot assignment

- Status: Rejected at the pooled enwik9 size gate
- Date: 2026-12-01
- Scope: Maximum-compression encoder research
- Format change: None

RFC 0091 ranks one-byte codes by total savings relative to a
literal word. For a dictionary word that can use either code
width, promotion from two bytes to one saves one byte per
occurrence. The current ranking can give a scarce one-byte
slot to a long, less frequent word.

Compare two deterministic assignments against RFC 0091.
Use the same counting, palette, 16 MiB training budget,
legal word lengths, decoder and wide-chain TK32 encoder.

1. Keep the existing dictionary membership. Keep three-byte
   words in short slots. Promote eligible words by frequency.
   Preserve the original order within each code width.
2. Select membership and code width jointly. Score a word of
   length L and count C as C × (L − width) − (L + 1).
   The last term charges for the serialized entry. Keep the
   baseline slot counts on inputs with enough words. Use the
   baseline on other inputs.

For each width keep the best 255 legal candidates by score.
An omitted word can be replaced by an unused better candidate
for that width because the dictionary contains at most 255
entries. Put the short-only words first. Order the rest by
descending count. In an optimal assignment, any inverted
pair of flexible words can exchange widths without losing
savings. Try every split in that order. Take the highest
short scores in the prefix and long scores in the suffix.
Break all ranking ties by bytewise word order and retain the
first split on a score tie.

These objectives model transformed bytes. TK32 can change
the result through context coding. Screen each candidate
using complete artifacts on the two frozen enwik9 windows
and the two RFC 0091 held-out files. Advance at most the
best candidate if it saves at least 0.10% on pooled enwik9
windows against RFC 0091 and improves at least one held-out
file. Require byte-for-byte restoration and peak process
RSS under 1 GiB for each artifact. Run full enwik9 only
after the screen passes.

## Result

Frequency ranking saves 341 complete bytes on the pooled
enwik9 windows. Joint assignment saves 2,855 bytes (0.033%).
The joint arm also saves 1,713 bytes on Dickens and 4,101
on Samba. All eight streams restore exactly and meet the
memory limit. Both arms fall short of the enwik9 size gate.

[Experiment report](../../research/experiments/2026-12-01-twd7-slot-assignment.md)
