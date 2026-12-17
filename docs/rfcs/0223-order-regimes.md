# RFC 0223. Persistent preference between context orders

RFC 0222 double-counts persistence because length already conditions
the copy expert. Keep its classical copy mixture. Test a different
dependency. The last several prediction errors can reveal intervals
where the last seven symbols predict better than four even for the
same adjacent pair. Compare two order-seven estimates backed off to
order four with 16 and 1024 pseudo-observations. Mix them with a
rank-two hidden state. Emit the observed symbol under each estimate
including the same copy mixture. Update by normalized likelihood
then transition with symmetric switch probability 1/256.

Compare equal mixing, an adaptive classical control that updates
the weight by 1/32 of the posterior change, and the original 128
pseudo-observation estimate. Share all output coding, history,
alphabet, matches and observations. Require a strict win against
all three on the four-symbol input and a lower transfer total on
the two preselected projections, with the 0222 cap. Freeze before
looking at transfer. Otherwise keep the simplest passing 0222 arm.

## Decision

Reject switching. The adaptive control was 156 bytes smaller on
the development file. Both failed the image transfer gate. Do not
increase rank. With Q from 0224 and component masses M16 and M1024
including the classical 0222 copy rule, initialize t = Q/2.
Use t*M16 + (Q-t)*M1024 as symbol mass. Compute posterior as
floor(Q*t*M16/mass) for the observation. Set t to Q/256 plus
floor(254*posterior/256) for switching. Use floor((31*t +
posterior + 16)/32) for the adaptive control. Keep t = Q/2 for
the fixed control. Use u128 for intermediate products.

[Measurements](../../research/experiments/2026-12-17-large.md).
