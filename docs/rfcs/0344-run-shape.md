# RFC 0344. Extend the run history with two binary events

The existing six-bit history groups ranks one and two together.
A return to the previous distinct symbol has rank one. Does the
pattern of these returns and singleton runs help predict later
returns and singletons beyond three runs?

Keep unflagged RFC 0343. For each completed run append the rank-one
bit, the singleton bit, or both in that order. Compare histories
of 4, 8 and 12 bits as three simultaneous inputs. Use independent
tables per width and decision for the first rank magnitude and
first length magnitude only. Initialize histories and counts at
zero. Read before updating. Use the existing binary counter decay
and half-stretched symmetric half-count odds. Bound the allocation
at six times 4096 pairs of bytes. No transmitted model.

Apply RFC 0335 limits and transfer rules versus compact Dg58.
Require the joint arm to beat both single event controls before
attributing any gain to their combination.

## Decision

Joint saved 614 bytes, 13 more than plain. Reject for promotion.
Both separate event histories lost to plain.
See the [measurements](../../research/experiments/2026-12-29-run-context.md).
