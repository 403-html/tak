# RFC 0120. Offline disagreement probe

When the three TKA5 context orders disagree, the predictor that was most accurate on the previous decision of the same family may carry information about the next bit. Two identical byte pairs can have different previous winners and error histories. Test this longer-context dependency on the frozen TCH9 predictions. Score one decision at a time before updating state. No stream identifier is assigned.

Use two emissions. The first is the final TCH9 frequency. The second is the current frequency of the predictor that assigned the greatest likelihood to the previous observed bit in the same family (shallowest wins ties, initially the raw predictor). Both filters receive exactly the same ordered emissions, causal history and lane. Separate rank and length. Within each family partition by four existing support bands, four confidence bands (minimum TCH9 event frequency divided by 512, capped at three), two previous modal-prediction errors and the spread of the three zero frequencies (0–128, 129–511, or at least 512). Also score an unconditioned chain to isolate lane selection.

Use one binary weight in [0,4096] per lane, initially 2048. Predict the rounded weighted mean. For the observed bit compute the posterior weight of the second emission, rounded down to 12 bits. The rank-two tensor train carries the posterior through a symmetric transition retaining 255/256 of its mass and replacing the rest with the uniform prior. The classical control smooths the identical prospective weight at rate 1/32. Include a classical projected-gradient mixture with the same lanes and an equal-weight control. Reset all models on each input.

Test on all Calgary members, two enwik9 windows, Silesia and mixed transfer files. Record sequential log loss, signed changes by spread and family, CPU time and RSS. Treat scores as offline predictive measurements. Require pooled improvements over TCH9 and both adaptive controls on Calgary, the enwik9 windows, and independent transfer inputs before pursuing an encoder. Consider higher rank only with a reproducible residual specifically attributable to the two-state representation. Investigate exact transition lookup, caching and reuse of the posterior denominator separately from prediction quality.

## Second lower-rank check

The single-winner model lost to TCH9 on both development groups. Freeze the same features and update rules. Replace the previous winner with the predictor that won the most of the preceding 32 decisions of the same family. Keep three 32-bit win histories per family. Include ties as shallowest-wins in both winner decisions. Start empty. Both controls and both chains receive the identical second emission. Repeat all 30 cases before considering a representation limit.

## Scoring arithmetic

Let p be the TCH9 zero frequency and q the selected context-order zero frequency. For weight w code a hypothetical zero at floor(((4096-w)p+wq+2048)/4096). All tracks start at w=2048. For the observed bit set a=p and b=q on zero, or a=4096-p and b=4096-q on one. Compute v=floor(4096wb/((4096-w)a+wb)), using 64-bit multiplication in the numerator. The chain sets w=8+floor(4080v/4096). The smoothed control averages its previous and prospective weights in a 31-to-1 ratio with nearest-integer rounding. The projected-gradient control adds trunc(32(b-a)/m) to w, clamped to [8,4088], where m is the mixture likelihood assigned to the observed bit before the update. The fixed control keeps w=2048. Ties in TCH9's modal prediction predict zero. The two error indicators start at zero. Floating-point log loss has no influence on any prediction.

## Decision

Close the rank-two previous-winner probe. Both history lengths increased loss against TCH9 on Calgary, the enwik9 windows, Silesia and the mixed transfer group. Restricting the longer-history classical gradient mixture to high disagreement improved the enwik9 windows and Silesia, while Calgary and transfer still regressed. The size gate failed before an artifact trial. Keep TCH9 and defer higher rank until a controlled experiment demonstrates a two-state representation limit.

[Measurements, resources and raw replay data](../../research/experiments/2026-12-04-disagreement.md)
