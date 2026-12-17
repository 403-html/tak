# RFC 0232. Recognize a single field separator

The frozen RL18 selector missed NamesList.txt and allkeys.txt.
They use a tab or semicolon on nearly every line. Four delimiters
per line and high punctuation density are unnecessary for a
two-column table. Lowering punctuation density everywhere may
slow ordinary prose.

Test RD18. Preserve RL18's size, UTF-8, NUL, LF count and alphabet
gates. Also accept a sample when at least nine tenths of complete
lines contain a tab or at least nine tenths contain a semicolon.
Do not require the same position or multiple separators. This
alternative bypasses the punctuation threshold. Keep the same
decoder, file cost, timing and memory rules. Test both misses
against method 5 using a warm-up and five rounds. Require smaller
size and lower peak RSS in both directions on each, exact restoration
and unchanged selections on the other seven files, both enwik9
windows and all 32 corpus files. Reuse earlier measurements only
for unchanged RL18 routes and label their provenance.

Freeze before checking DerivedCoreProperties.txt, TangutSources.txt
and the Linux system services database if eligible. Use a single
screen with BF11, RD18 and method 5. Reject any file exceeding
1.25 times BF11. Record every loss. Related Unicode data only
tests transfer within that family. No new method ID.

## Decision

Retain RD18 as an opt-in research selector. The changed files
passed both size and memory tests, with slower decoding than
method 5. Both fresh screens passed the size guard. The system
services database was too small to qualify. Keep BF11 for speed.
See [section 7](../../research/experiments/2026-12-17-records.md#7-a-single-separator).
