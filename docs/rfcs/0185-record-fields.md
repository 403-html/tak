# RFC 0185. Distinguish field position from punctuation

## 1. Hypothesis

RFC 0184's punctuation keys saved over 1% on the first slice.
A delimiter alone cannot distinguish the first and later fields
in a line, or two fields following different opening tokens.
Condition four more contexts on the preceding punctuation sequence
and line geometry. Compare last punctuation only with the most
recent unmatched opening bracket. Compare with RFC 0184 punctuation
alone at identical learning rates and memory limits.

## 2. Screen

Use the RFC 0184 protocol. Require a smaller aggregate than punctuation
alone. Advance the smaller passing arm. Bound the bracket stack at 32
entries. The decoder uses only bytes before this decision. No syntax,
extension or input-specific rule can select the method.

## 3. Keys

Keep fielda and append these four keys before the match features.
Use the same unsigned operations. Use zero for missing history.

    (s << 24) OR (min(F,255) << 16) OR pair
    (s << 24) OR (min(C,255) << 16) OR pair
    (s << 24) OR (p << 16) OR pair
    (L << 16) XOR w XOR R(s,11)

C counts bytes since LF or stream start. F counts ASCII punctuation
since that boundary. Shift the first two bytes of a line into L in
arrival order. Reset C, F, L and stack depth on LF. The third most
recent delimiter p includes LF and crosses lines. In mark, s equals
m. In stack, s equals the top opening byte or zero. Push an opening
parenthesis, square bracket, brace or less-than sign unless depth
is already 31. Pop on any of their four closing characters if
nonempty. Matching types are unnecessary.

## 4. Decision

Stack saved 10,428 bytes over fielda on the three slices. It beat
mark by 2,556 bytes. Advance stack to the pilot.
[Results](../../research/experiments/2026-12-14-fields.md)
