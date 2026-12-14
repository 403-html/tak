# RFC 0184. Predict repeated fields across intervening words

## 1. Hypothesis

A word after a delimiter can recur in the same kind of field across
records. Byte suffixes lose the opening delimiter after 16 bytes.
Word histories discard it. Test four extra keys for the most recent
punctuation and four for repeated word sequences. Compare each family
alone and their union against the calibrated control of RFC 0182.
All contexts are computed from already decoded bytes. There is no
dictionary, format detection, metadata or change to the memory cap.

## 2. Decision rule

Use the RFC 0182 split. Require a smaller aggregate and no individual
increase above 25%. Advance the smallest passing arm to 16 MB. Retain
the 12% threshold against the sort. Reject any byte mismatch.

## 3. Keys

Use RFC 0163 notation. After a byte in 33–47, 58–64, 91–96,
123–126 or LF, shift that byte into the low end of a 32-bit
register M and reset A to zero. Otherwise increment A. Let m be
the low byte of M. Let t and j precede v in the word history
with j older. Start from zeros. Append the following keys after
the original twenty in the indicated order, omitting unused groups.
The shifts, OR and XOR operate on unsigned 32-bit words.

    fielda
    (m << 16) OR pair
    (M << 16) OR pair
    w XOR R(m,21)
    (m << 16) OR (min(A,255) << 8) OR f

    fieldb
    w XOR R(t,11)
    w XOR R(j,11)
    w XOR R(u,11) XOR R(v,21)
    w XOR R(u,11) XOR R(f,23)

Fieldab uses both lists. Keep the two match features last.

## 4. Decision

Fieldab won this screen. It saved 13,726 bytes over g, less than
the sum of the two separate gains. Advance it to the pilot.
[Results](../../research/experiments/2026-12-14-fields.md)
