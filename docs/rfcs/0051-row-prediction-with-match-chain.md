# RFC 0051: Test row prediction with the bounded match chain

- Status: Rejected at complete-artifact gate
- Date: 2026-11-29
- Scope: Research encoder selection
- Format change: None

RFC 0039 found a 1,608-byte improvement on Calgary pic with
row prediction and the RFC 0034 parser. RFC 0050 found that
byte shuffle can complement the bounded match chain. Test
whether row prediction also exposes matches that the chain
can recover.

Keep the complete RFC 0050 corpus selection as the control.
Try each existing RFC 0039 stride with both the RFC 0034
parser and RFC 0046 match chain. Use the existing TRX1 wrapper
and count every byte. Keep the smallest complete file, with
the RFC 0050 choice winning ties. Record sizes, hashes, wall
time, and peak RSS. Verify each restoration byte for byte.

Run Calgary, then independent Canterbury excluding ptt5.
Advance only if the expanded selection saves at least 0.25%
on both corpora with peak RSS below 1 GiB. The held-out corpus
is measured even if Calgary falls short. These are single-run
screens. If the size gate fails, preserve the experiment and
retain the existing enwik9 profile.

## Result

The expanded selection saves 1,474 bytes (0.166%) on Calgary.
The gain comes from pic. Independent Canterbury selects the same
artifacts as RFC 0050. All 370 streams restore exactly. The size
gate fails on both corpora. Stop before enwik9.

[Experiment report](../../research/experiments/2026-11-29-row-prediction-with-match-chain.md)
