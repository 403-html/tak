# RFC 0053: Combine TK32 row prediction and deeper match search

- Status: Calgary and Canterbury selection retained
- Date: 2026-11-29
- Scope: Research encoder selection
- Format change: None

## 1. Hypothesis

RFC 0051 saved bytes on Calgary's fax image. RFC 0052 saved
bytes across several other files. The combined selection can
reduce the RFC 0050 Calgary artifact size by at least 0.20% and
save bytes on independent Canterbury.

## 2. Trial protocol

Re-run the RFC 0050 trials and add the RFC 0051 row predictor
and RFC 0052 depth-64 search trials. Test these two additions
separately for each file. Select the smallest complete artifact.
Keep the earliest trial on ties. Retain all wrapper bytes and
decoder metadata in the size. Exclude decoder executables from
both TAK and xz sizes.

Reproduce input and artifact sizes and SHA-256 digests from
RFCs 0050, 0051, and 0052. Restore every artifact byte for byte.
Run Calgary first and independent Canterbury second. Exclude
Canterbury ptt5 after verifying that it duplicates Calgary pic.
Require a positive saving in independent Canterbury and at least
0.20% in Calgary relative to RFC 0050. Require peak RSS below
1 GiB for each measured operation. Retain the selected profile
for research only if the gates pass.

Test the 64-position search against the retained 16-position
search at width zero on the four fixed RFC 0038 enwik9 windows.
Advance to full enwik9 only if one encoder improves the sum of
the four complete artifacts by at least 0.25%. A failed sample
gate ends the corresponding full-file trial.

Measure one run per configuration. Record per-file sizes,
timing, memory, digests, and restoration for every trial.

## 3. Screening result

The combined selection saves 2,121 bytes on Calgary and 169 bytes
on independent Canterbury. Both gates pass and all 400 trials
restore exactly. The 64-position chain saves 3,091 bytes across
the enwik9 windows. All 20 window trials restore exactly and the
0.25% window gate passes.

[Experiment report](../../research/experiments/2026-11-29-combined-tk32-selection.md)
