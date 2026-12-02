# RFC 0109. Learn the weight of the two-run interaction

RFC 0108 found different effects of the two-run cross term across files.
Test a causal mixture of its tensor and additive predictions. The
older-run dependency and rank stay as specified in RFC 0108.
Use one posterior weight per block. Start at 32768 on a 65536 scale.
For zero frequencies a (additive) and t (tensor), code with the nearest
integer to ((65536-w)a + wt)/65536, rounding ties up. For the observed
outcome replace a and t with the frequencies of that outcome.
Update w to the nearest integer to 65536wt/((65536-w)a+wt), ties up,
and clamp to [1,65535]. Train both experts on the decoded bit.

Use magic TBM9 with TBR4 framing. Compare with the additive ablation
and TBR4 on the three RFC 0108 screening groups. If the mixture wins
on each group, verify full enwik9 and a fresh Silesia group (samba,
reymont, ooffice). Require exact restoration, smaller pooled artifacts
than the additive control and TBR4, and peak decoder RSS below 1 GiB.

## Short conformance vector

For the 32 ASCII bytes ABACABADABACABAEABACABADABACABAF, one valid
complete hexadecimal artifact is

```text
54424d39200000000000000020000000010000000d0000004e1495a2fc3bf0cfb77b60562cf842f722
```

A decoder must reject an output limit of 31 for this artifact. Local
checks also rejected a truncated payload, an altered CRC, and an unknown
magic value.

## Decision

Retain TBM9 as an experimental research profile. All validation groups passed. Full enwik9 saved 52,298 bytes against its additive ablation with exact restoration.

[Results and limitations](../../research/experiments/2026-12-02-conditional-run-tensor.md)
