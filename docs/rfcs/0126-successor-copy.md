# RFC 0126. Switch between successor-copy regimes

In a block-sorted stream, two visits to the same ordered pair of most recent distinct bytes can share a successor despite many intervening runs. An adjacent-byte bigram lacks the pair and its last successor. Test whether a two-state chain can exploit this recurrence at the level of a complete run symbol. Freeze RFC 0125 RLC1 as the base for this offline screen.

Let P be the product of base probabilities of the observed rank bits. At each visit to a previously seen pair, predict a mixture of the base distribution and a point mass at its previous successor. The cold state assigns 1/64 probability to copying and the hot state assigns 1/2. For copy rate a, the likelihood ratio against base is (1−a) + a I/P, where I is one if the successor repeats. Form the weighted sum of the two ratios using the pair's prior hot-state weight. Observe the actual successor only after prediction. Update the weight by Bayes' rule and then flip state with probability 1/512. Start with equal weights. Skip the first run and use base alone for unseen pairs.

Compare the chain against fixed equal weights and a classical adaptive mixture that smooths the identical posterior update with 31/32 prior weight. All arms see the same pair, prior successor, emissions and base probabilities. Sum the negative binary logarithm of each likelihood ratio. Length bits cancel. Screen Calgary, the three RFC 0125 windows and its three transfer files. Reserve /usr/bin/uniq, GIMP Paper/marble2.pgm and the LGPL-2.1 text for another transfer panel. Require the chain to beat the base and matched adaptive control on all four panel totals before building another decoder. Log evidence offline in binary64. Keep tensor rank two.

## Decision

Reject the pair-successor model at the Calgary and transfer gates.

[Report and raw data](../../research/experiments/2026-12-05-local-alphabet-probes.md)
