# RFC 0307. Predict singleton runs from the preceding rank cost

The first length decision costs 24.46 MB on the full sorted column.
For a fixed symbol and geometry, a rank assigned little probability
by the current model could indicate a singleton. Use the actual coded
probabilities along the current rank path before predicting length.
This signal includes more history than a symbol bigram.

Use RFC 0306 screens and gates. Compare adding the cost alone,
adding empirical singleton odds given cost, and the same empirical
model given rank magnitude instead. Require a win over the magnitude
control to credit surprise. No additional transmitted features.

## Procedure and decision

For observed frequency m accumulate 3072 minus RFC 0157 log2(m)
over rank decisions. Clear this sum after each completed run. On the
first length bit put half the sum capped at 3072 before halving in
slot 20. For the empirical variant, bucket the sum in steps of 128,
capped at 31. Append four half log odds from byte counters keyed by
bucket alone, with front symbol, with geometry and with both. For
zero and one counts a,b use floor((4096a+2048)/(a+b+1)). Update
after coding as in RFC 0157. For the magnitude control use the
capped rank level as bucket and 256 times that level in slot 20.

Reject. The linear input saved 82 bytes. The empirical variant saved
41, one less than the control. All missed the size threshold. See
the [measurements](../../research/experiments/2026-12-28-decisions.md).
