# RFC 0119. Switch between direct and calibrated frequencies

Two identical run-byte pairs can have different calibrated probabilities when the same decision family has just made repeated surprising predictions. Compare a tensor chain that switches between raw TKA5 and calibrated frequencies with a fixed mixture and a smoothed adaptive mixture. Test a dependency on preceding prediction errors, including errors at intervening byte pairs. The failed bigram factorization has no such history.

Use four decision families from RFC 0114. Let u=min(p,4096-p), the predicted frequency of the rarer outcome. When p=2048 treat zero as rarer. Record the last two rare-outcome indicators in each family, initially zero. Compute k=floor(log2(u)), and bin=2k+floor(2(u-2^k)/2^k). The calibration context is (family,bin,previous two indicators,front byte). Keep a coarse row for (family,bin) and a fine row for the full context.

Each row holds expected mass E and observed mass O in units of 1/4096, initially zero. For a supplied rare frequency x, define R(x)=clamp(floor((x(O+32768)+(E+32768)/2)/(E+32768)),1,4095), using integer division throughout. Apply the coarse row to u and the fine row to the coarse result. After coding, add u to coarse E and the coarse result to fine E. Add 4096 to each O on a rare outcome. Before either accumulator would exceed 4194304 after addition, halve both old accumulators, rounding down. Reflect the final frequency back to zero frequency when p>2048. These rows estimate the ratio of observed to predicted rare events.

Mix the resulting zero frequency with p using RFC 0116 arithmetic. Select a lane by family, confidence bin and the previous two indicators. Reserve 26 bins per family. Use index (26 family+bin)4+history, with 416 allocated lanes. TCF9 keeps equal weights, TCH9 propagates the two-state tensor posterior and TCS9 smooths it. Update history by shifting left, appending the rare indicator and taking the low two bits. Reset all state per block.

Measure Calgary, the frozen enwik9 windows, both Silesia groups, Canterbury and the Debian panel. Advance on smaller pooled Calgary and window sizes than TKA5. On a pass run full enwik9 and the smoothed control. Attribute only the difference against identical calibrated emissions to the latent-state update. Require exact restoration and under 1 GiB peak decoder RSS.

## Direct calibrated control

TCD9 codes at the calibrated frequency alone. Its calibration rows and history match the other three profiles. Measure this control on all screens and full enwik9 to distinguish the value of calibration from the value of switching.
