# RFC 0254. Word position and match survival

At the same suffix and bit prefix, a match can be inside a long
identifier or just entering the next word. The current alphabetic
run length can exceed the suffix length, and the number of bytes
already copied is unbounded within a block. Neither is available
to an adjacent-byte model. Test whether these histories interact
in the reliability of the preceding-word predictor.

Start from the eight-context class2 pilot. Use the complete
Calgary files. On text bits use the difference between the word
pair and four-byte log odds, halved toward zero, and a bias 256.
Add a correction with g equal to the current ASCII letter run
length capped at 15. Use f equal to 8 times the match length
bucket plus bit shift. Bucket zero means inactive, otherwise
use floor(log2(length)) capped at 12. Model the coefficient tensor
over g, f and these two inputs. Use the RFC 0192 rank-two
contraction and updates with U initially (128,128) at word start
and (128,−128) elsewhere. Compare additive and dense models on
exactly those inputs and no correction. No correction or training
on binary bits. Reject unless at least 0.1% smaller than class2,
strictly below both controls and within all RFC 0252 guards.
No higher rank. No new method before transfer.

## Decision

Reject. Rank two saved 31 bytes. Additive saved 90 and dense
saved 347. Even the best correction missed the 0.1% gate.
Do not increase rank. These are development results for this
particular interaction. See the [matched experiment](../../research/experiments/2026-12-19-cache.md).
