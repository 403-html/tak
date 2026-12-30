# RFC 0380. Recover three bits from the singleton mask

A small histogram needs more key bits because its set address
carries less information. The eight flags and count currently
use twelve bits. Only 511 combinations are meaningful. Can
we encode them in nine bits without a larger entry?

Reserve bit 31 of the tag word for a full row. If full, the
mask contains eight flags. Otherwise encode n flags below a
one at position n, with the newest flag at bit zero. Use zero
for an empty row. A new row starts with a sentinel one before
the first shift. Shift in flags until the sentinel reaches
bit eight. Set full on that shift and keep it until replacement.
Recover a partial count from the highest set bit. Ignore the
sentinel in all prediction loops.

Keep 31 low product bits as the long histogram tag. Eight
set bits alone would be insufficient. Require at least
nine, hence 512 entries per paired bank would supply only
eight. The minimum paired capacity here is 1,024 entries.
Use the unchanged 28-bit copy tag and 24-bit short tags.
Test all flag sequences through overflow and replacement.
Require marker-normalized hashes identical to farbank on the
RFC 0379 panels and exact restoration under the same limits.
This is a storage equivalence test. It cannot change size.

## Decision

Keep for smaller research tables. All 23 streams matched farbank byte for byte by digest.
See the [measurements](../../research/experiments/2026-12-30-admission.md).
