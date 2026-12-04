# RFC 0119. Switch between direct and calibrated frequencies

Two identical run-byte pairs can have different calibrated probabilities when the same decision family has just made repeated surprising predictions. Compare a tensor chain that switches between raw TKA5 and calibrated frequencies with a fixed mixture and a smoothed adaptive mixture. Test a dependency on preceding prediction errors, including errors at intervening byte pairs. The failed bigram factorization has no such history.

Use four decision families from RFC 0114. Let u=min(p,4096-p), the predicted frequency of the rarer outcome. When p=2048 treat zero as rarer. Record the last two rare-outcome indicators in each family, initially zero. Compute k=floor(log2(u)), and bin=2k+floor(2(u-2^k)/2^k). The calibration context is (family,bin,previous two indicators,front byte). Keep a coarse row for (family,bin) and a fine row for the full context.

Each row holds expected mass E and observed mass O in units of 1/4096, initially zero. For a supplied rare frequency x, define R(x)=clamp(floor((x(O+32768)+(E+32768)/2)/(E+32768)),1,4095), using integer division throughout. Apply the coarse row to u and the fine row to the coarse result. After coding, add u to coarse E and the coarse result to fine E. Add 4096 to each O on a rare outcome. Before either accumulator would exceed 4194304 after addition, halve both old accumulators, rounding down. Reflect the final frequency back to zero frequency when p>2048. These rows estimate the ratio of observed to predicted rare events.

Mix the resulting zero frequency with p using RFC 0116 arithmetic. Select a lane by family, confidence bin and the previous two indicators. Reserve 26 bins per family. Use index (26 family+bin)4+history, with 416 allocated lanes. TCF9 keeps equal weights, TCH9 propagates the two-state tensor posterior and TCS9 smooths it. Update history by shifting left, appending the rare indicator and taking the low two bits. Reset all state per block.

Measure Calgary, the frozen enwik9 windows, both Silesia groups, Canterbury and the Debian panel. Advance on smaller pooled Calgary and window sizes than TKA5. On a pass run full enwik9 and the smoothed control. Attribute only the difference against identical calibrated emissions to the latent-state update. Require exact restoration and under 1 GiB peak decoder RSS.

## Direct calibrated control

TCD9 codes at the calibrated frequency alone. Its calibration rows and history match the other three profiles. Measure this control on all screens and full enwik9 to distinguish the value of calibration from the value of switching.

## Conformance trace

Initialize empty state. For i from 0 through 4095, use family 1, front byte 65+floor(i/13) mod 2, and p from the repeating sequence [512,3584,768,3328,2048,1,4095,600]. Use bit one when (17i+floor(i/23)) mod 11 is below 4. Start digest D at hexadecimal cbf29ce484222325. For each predicted zero frequency M, replace D with (D XOR M) times hexadecimal 100000001b3 modulo 2^64. Hash the numerical frequency once per prediction. An independent integer evaluation gives the following final values.

| Mode | Digest (hex) |
|---|---|
| fixed | 70334d2e3af27c2a |
| direct | d99fa5957172c647 |
| smooth | 6bc59afa7d36f95d |
| chain | 0204de7d5f9499c1 |

## Screen outcome

TCH9 beat TKA5, equal weights, smoothed weights and direct calibration in all six pooled groups. The enwik9 windows used 6,789,182 bytes with TCH9, 6,791,392 with smoothed weights, 6,792,710 with equal weights and 6,793,360 with direct calibration. Each of the 39 inputs restored byte for byte.

[Per-input measurements](../../benchmarks/reports/raw/2026-12-03-calibration-transfer-screen.tsv)

## Decision

Retain TCH9 as the smallest verified full enwik9 profile. Preserve the controls for replication. On Calgary, TCH9 used 834,273 bytes against 836,550 for TKA5. On the two enwik9 windows it used 6,789,182 bytes against 6,802,173 for TKA5.

[Experiment and raw measurements](../../research/experiments/2026-12-03-calibration-transfer.md)
