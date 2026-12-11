# RFC 0139. Adapt the local-alphabet share inside one stream

Use the passing RFC 0138 smoothed hot marginal (ATS1) and an immediate-update ablation (ATC1). Compare exact artifacts against MSC1 on RFC 0138 panels before running full enwik9. Keep both windows, BWT, priors, base model, transition and entropy coder fixed. Require ATS1 to beat MSC1 on every pooled panel with byte-exact decoding. Compare the complete Calgary portfolio separately.

Follow RFC 0135 framing and conditional branch updates. Store an additional Q16 hot weight h=32768 for each front byte, with Q=65536. For an active rank compute rate=floor(3h/4) and initial masses a=floor(rate*(Q−w)/Q), b=floor(rate*w/Q). At the end of the rank use its final masses a,b. Let c=Q−a−b. Compute the long posterior as in RFC 0135. For the hot posterior use a+b+floor(c*floor(Q*h/(4Q−3h))/Q). Apply 128+floor(65280*posterior/Q) to both marginals. Store the transitioned long weight. For ATS1 store floor((31h+transitioned_hot+16)/32), and for ATC1 store transitioned_hot. Use unsigned 64-bit intermediates. Skip both weight updates for inactive ranks. Both profiles share the existing inverse transform and decode loop.

Use the independent RFC 0135 trace of 512 ranks. Expected hexadecimal digests are f130bf9ab70cbe9e (ATC1) and 18fd447a9b0c6469 (ATS1).

## Decision

Retain ATS1 as a research profile. The complete enwik9 stream measures 182,632,197 bytes. [Measurements and limitations](../../research/experiments/2026-12-11-alphabet-trust.md)
