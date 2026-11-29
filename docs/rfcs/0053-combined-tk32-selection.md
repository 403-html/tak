# RFC 0053: Combine TK32 row prediction and deeper match search

- Status: Corpus and full enwik9 validation complete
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

## 4. Follow-up trial protocol

Test the interaction of the 64-position chain with each of the
three existing row strides. A deeper chain may find longer matches
after row prediction changes the byte distribution.

Run the three new trials on each Calgary and independent Canterbury
file. Require the same input digests and exact restoration. Compare
against the frozen section 3 results and retain prior choices on ties.
Keep the new trials in the general selection only if they save at
least 0.10% on Calgary, save bytes in independent Canterbury, and
keep peak RSS below 1 GiB. If these gates pass, screen the row
predictor on the fixed enwik9 windows using the section 2 gate.

As a separate transfer check, test the two libtiff rasters prepared
for RFC 0039. Measure the combined selection with and without row
prediction, then add the new deep-chain row trials. Use the original
fixed strides. Compare complete artifacts and restore every trial.

## 5. Follow-up result

Pairing the deeper chain with row prediction saves four bytes
on Calgary pic and zero bytes on independent Canterbury. Both
corpus gates fail. Neither held-out raster selects a row predictor.
Keep the section 3 selection. All follow-up trials restore exactly.

## 6. Full enwik9 result

The sample-selected 64-position chain produces a 239,462,967-byte
TK32 artifact and restores all 1,000,000,000 bytes exactly.
It saves 772,720 bytes (0.322%) against RFC 0050 on the full input.
The 64-position chain is retained for enwik9.

[Experiment report](../../research/experiments/2026-11-29-combined-tk32-selection.md)
