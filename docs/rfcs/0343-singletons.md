# RFC 0343. Distinguish singleton runs in exact histories

When the same three to five symbols recur in sorted data, the
number of singleton runs may distinguish isolated transitions from
sustained ones. Combine RFC 0340 middle and RFC 0341 zero. Compare
keys with no flags, the most recent singleton bit, or one bit for
every run in the suffix. Keep the low bits of the flag history
above the symbol bytes. Hash flagged keys with the u64 multiplier.

Store the eight successor singleton flags in one byte per slot.
Predict rank as before and predict the first length bit from
matching successors only. Never include a partially decoded run.
Use the complete streams, limits and stop rules in RFC 0335.
Require a win over the unflagged combination to credit the flags.
No transmitted parameters or public method.

## Hash control

The flagged builds also changed the first two hash functions.
After the initial screen repeat without flags using the u64
hash at all depths. Require a win over this control as well.

## Decision

Keep plain as a research control. The last flag tied the no-flag
u64 control. Both saved 603 bytes, below the 948 required.
See the [measurements](../../research/experiments/2026-12-29-run-context.md).
