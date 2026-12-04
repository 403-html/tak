# RFC 0124. Revisit the last error at the same calibration site

Two decisions with the same recent family outcomes can have different errors on an earlier visit to the same confidence bin and front byte. An adjacent-byte bigram cannot track that nonadjacent error. Test whether the latest site error and latest family error together predict the residual better than the last two family errors. Keep four calibration slots, the original mixture weight lanes and tensor rank two. A site is the tuple (decision family, confidence bin, front byte). Initialize every site to zero. Read its bit before predicting and update it after observing the outcome.

Compare recent and split history under both TCH9 posterior switching and the classical smoothed posterior with identical emissions. Use the five RFC 0123 panels and reserve sort, defaultpaper.pgm and the Apache license as an additional frozen transfer panel. Require the split chain to improve every panel over TCH9 and over its feature-matched classical control before artifact validation. Stop on failure. Use causal log loss and store all case scores and scorer resources. This screen assigns no stream ID.

## Follow-up on run-length magnitude

The first six panels all favored split history for run-length magnitude (family 2), and recent family history for rank magnitude (family 0). Freeze a follow-up that changes only family 2. Compare against recent history and the smoothed update on a fourth 16 MiB enwik9 window at offset 700000000, /usr/bin/find, DejaVuMathTeXGyre.ttf and GIMP stone.pgm. Require lower loss than both controls on each of these inputs to advance. Use family-separated loss sums. Each family owns independent calibration and weight state and the same observed symbols drive every arm.

## Decision

Reject replacement across all families. Retain the family-2 result as a narrower lead. On the frozen follow-up the run-length rule reduced loss on the enwik9 window, executable and font. On the raster its loss rose by 0.082 bits. This misses the strict per-input gate. Keep TCH9 as the complete artifact reference.

[Experiment and raw measurements](../../research/experiments/2026-12-04-site-history.md)
