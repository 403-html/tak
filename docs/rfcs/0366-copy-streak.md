# RFC 0366. Condition copy persistence on a confirmed sequence

A five-run lookup can match by chance. After three more symbols
and singleton flags match the same advancing source, a longer
repeat may deserve greater trust. Neither a bigram nor the strict
arm's fixed transition distinguishes this streak explicitly.

Keep strict source selection. Count consecutive successful advances,
saturating at three and clearing on a miss or absent anchor. At
three use a two-state transition with hot survival 63/64 and cold
entry 1/256 instead of 15/16 and 1/4096. Use the existing integer
posterior and floor rounding. Test survival alone, both changes
and the matched classical gradient from RFC 0357 with both changes.
All see the same source, streak and earlier decisions. Use strict
as the fixed-transition ablation. Keep rank two.

Apply RFC 0365 limits and development gates against dense. Also
require smaller sums than strict on development and both transfer
panels. Transfer the smallest qualifying posterior arm only. For
a tensor-specific claim require both changes to win directly
against the matched gradient on all three panels. No public method.

Decision. Reject. Both transitions lost against strict on
development. Matched lost to boost on development only.
No transfer comparison or tensor-specific claim follows.
See the [report](../../research/experiments/2026-12-29-successor.md).
