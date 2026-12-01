# RFC 0094: Batch inverse dictionary token replacement

- Status: Rejected at the decode time gate
- Date: 2026-12-01
- Scope: Experimental dictionary decoding
- Format change: None

The dictionary decoder searches for one marker at a time
and copies intervening literals from Python. Test a compiled
substitution pass per 64 KiB input block. Match a bare palette
byte or a complete FF escape as one token. A terminal FF
starts the next block if the scan did not consume it as
part of an escape. Preserve exact length and CRC checks.

Compare both implementations on the same physical TWD7
artifacts over the two frozen enwik9 windows and Silesia
Dickens and Samba. Run a warm-up and five paired measured
iterations. Alternate pair order. Time direct wrapper decode
through exact comparison. Report the process RSS and CPU
seconds. Prepare each artifact once outside the timed run.
Charge no new metadata and verify identical artifact digests
for both arms. Reject the change if the sum of per-file median
time saves less than 5%, any file's median time regresses by
more than 2%, any decode fails, or a candidate adds over
8 MiB peak process RSS relative to the control on its input.

Also measure the control wrapper and its TK32 subprocess
CPU time on one extra decode of each enwik9 window. Flush
wrapper output before stopping its CPU clock. Treat this
component attribution as screening data and exclude it from
the promotion decision.

If the screen passes, verify one paired decode of the retained
complete full enwik9 artifact, with identical input digest and
all original bytes compared. Use the same decoder for all
profiles and keep the format grammar and output cap unchanged.

## Result

The candidate reduces summed median time by 0.80%.
The second enwik9 window regresses by 7.65%.
All 48 restorations are exact, and the largest increase
in peak process RSS is 36 KiB. Keep the existing decoder.
TK32 accounts for 91.3% of wrapper and TK32 CPU time
in the two attribution runs.

[Experiment report](../../research/experiments/2026-12-01-batch-word-dictionary-decode.md)
