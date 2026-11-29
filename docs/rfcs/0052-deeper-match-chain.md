# RFC 0052: Test a deeper bounded match chain

- Status: Rejected at complete-artifact gate
- Date: 2026-11-29
- Scope: Encoder search
- Format change: None

RFC 0046 limits a match chain to 16 positions, including the
two ordinary candidates. RFC 0050 found independent gains from
this chain. Test a 64-position cap to determine whether deeper
history supplies useful longer matches. Keep the 1 MiB window,
ordinary candidates, first-longest selection, early stop, and
all parser and decoder rules.

Extend the RFC 0050 trial list with the deeper chain at width
zero and at the RFC 0038 selected shuffle width. Skip duplicate
widths. Compare complete files and keep prior choices on ties.
Reproduce RFC 0050 sizes and hashes. Test Calgary and independent
Canterbury, excluding ptt5. Record size, timing, peak RSS and
byte-for-byte restoration for all trials. Advance to the four
fixed enwik9 windows only if both corpora save at least 0.25%
and peak RSS stays below 1 GiB. Advance to a full enwik9 run only
if samples also save at least 0.25% against the RFC 0046 chain.

## Result

The 64-position variant saves 659 bytes on Calgary and 169
bytes on independent Canterbury. All 232 trials restore exactly.
The size gates fail and enwik9 is unmeasured for this variant.

[Experiment report](../../research/experiments/2026-11-29-deeper-match-chain.md)
