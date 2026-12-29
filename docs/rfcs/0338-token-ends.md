# RFC 0338. Retain the right boundary of a token

After replacing a frequent word, the sorted stream still has to
code its delimiter. Can a dictionary entry reuse the same absent
byte for the whole word and delimiter? It may instead split the
word's observations and disturb useful suffix neighborhoods.

At the end of each ASCII alphanumeric run of 1 through 47 bytes,
attach exactly one trailing literal space, any ASCII whitespace,
or any non-alphanumeric byte. Otherwise keep the original token.
Do the same when counting candidates on the training prefix.
A trailing partial run in the sample has no attached delimiter.
Never consume an extra byte on a 48-byte or longer run.
Only entries of length 2 through 48 qualify. Use the same
frequency threshold, gain order, tie breaks and absent bytes.
The first through penultimate bytes must be alphanumeric. The
last may additionally be a delimiter allowed by that arm.
Retain one-pass literal expansion and the original size and CRC
checks. No dictionary entry refers to another.

Use RFC 0335 gates. Include all spelling and framing costs.
Do not change prediction, ranks, sorting or public formats.

## Decision

Keep the existing boundaries. All three dictionaries increased
total size.
See the [measurements](../../research/experiments/2026-12-29-memory.md).
