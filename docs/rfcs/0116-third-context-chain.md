# RFC 0116. Switch on a third move-to-front byte

Two sorted-run histories can have the same two leading move-to-front bytes and different third bytes. A return to a third distinct symbol changes the upcoming rank distribution. The earlier bigram factorization has no input for that third byte. Test whether a two-state chain can identify periods when this deeper context improves rank and length predictions.

Keep the complete TKA5 predictor as the first emission p. The second emission q uses the RFC 0114 count estimator with prior p and a new pair of counts per hashed site. Form a 64-bit integer by concatenating the decision tag, then the first three move-to-front bytes in order, eight bits per byte. Multiply by 11400714819323198485 modulo 2^64 and take the upper 20 bits. All counts start at zero. Update and halve them as in RFC 0114. Rank sites precede the move and length sites follow it.

Select a lane by the four RFC 0115 support groups of the new count row, four decision families and sixteen bins of p. Each lane starts with weight w=32768 for q. Code at floor(((65536-w)p+wq+32768)/65536). For the observed bit use F as in RFC 0114. Set N=(65536-w)F(p)+wF(q). The two-state tensor chain TTH6 sets w to 128+floor(65280wF(q)/N). This is a diagonal emission followed by a transition retaining 255/256 of the posterior. TTF6 keeps w fixed. TTS6 smooths the same prospective weight with the RFC 0115 31/32 update. Each profile updates the same TKA5 inner predictor with the observed bit. All models reset per block. Use unsigned 64-bit arithmetic except for the specified wrapping hash.

First compare complete Calgary, enwik9 windows, both Silesia groups and Canterbury with TKA5 and TTF6. Require smaller pooled size on each, exact restoration, and peak decoder RSS below 1 GiB. If passed, measure full enwik9 and the classical TTS6 control. Test the frozen profiles on the three Debian files. Report the strongest control even if it beats the tensor chain.

## Decision

Close this candidate at its size gate. Relative to TKA5, the chain changed the pooled artifact size by -495 bytes on Calgary and +3,612 bytes on the two enwik9 windows. All 39 files restored exactly. Screen timings include byte comparison on decode.

[Raw paired results](../../benchmarks/reports/raw/2026-12-03-calibration-transfer-screen.tsv)
