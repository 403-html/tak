# RFC 0329. Reinvest byte counter savings in exact predecessor keys

Two of the current rank histograms condition on the latest symbol
and one nibble of its predecessor. Two unrelated predecessors can
therefore share evidence. RFC 0327 left room for an exact pair
without raising the number of inputs. Use its 128-count rule.

Replace the last histogram with a row per ordered pair of full
bytes. Keep either the high or low nibble histogram as backoff.
Compare both with an equal-capacity control using the latest symbol
and the second byte of the old move-to-front order instead of the
predecessor. Keep high nibble backoff for that control. This tests
whether identifying the immediate predecessor matters. Keep all
other updates. The final bank contains 65536 rows of 256 bytes.
Check the new largest index and preserve temporal order.

Require RFC 0325 gates versus packed and fewer bytes than the
128-count control. Only credit the immediate predecessor if it
also beats the older-symbol arm. Use one private marker per arm.

## Decision

Reject. Exact predecessor with high nibble backoff saved 571 bytes.
See the [report](../../research/experiments/2026-12-29-history.md).
