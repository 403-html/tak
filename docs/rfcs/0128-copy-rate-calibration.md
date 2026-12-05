# RFC 0128. Calibrate the emissions of the continuation chain

With fixed cold/hot copy rates of 0 and 3/4, smoothing the posterior gave lower loss on every continuation panel in RFC 0127. A rapid transition between overly separated emissions can be costly. Test if locally calibrated rates recover the value of fast state inference when separated visits to the same four-symbol suffix have different continuation outcomes.

Keep the extending predictor, four streak lanes and copied-symbol likelihood ratio S from RFC 0127. For each lane learn a scalar copy fraction a, initially 1/8. After observing the rank, update a to (63a + aS/(1−a+aS))/64 and clamp to [1/4096,4095/4096]. Before observation let the cold and hot rates be a/4 and min(4095/4096,4a). Use the same new rates in the tensor posterior, smoothed update and equal-weight ablation. Also score the single calibrated rate a. This isolates both the effect of learning emissions and the value of switching. Rates, weights and counts reset for each block.

Use all five RFC 0127 panels and freeze a sixth panel (/usr/bin/comm, Paper/canvas2.pgm and DejaVuSerifCondensed.ttf). Compare against RLC1, the matched smoothed update, and the scalar rate on every panel. Require lower loss on each before adopting a stream ID. If this fails, inspect the scalar as a classical source of improvement. Keep every score.

## Decision

The fast posterior missed its matched-control gate. Keep the scalar rate as a classical research control.

[Report and raw data](../../research/experiments/2026-12-05-local-alphabet-probes.md)
