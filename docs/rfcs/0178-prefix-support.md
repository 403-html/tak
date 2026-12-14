# RFC 0178. Missing evidence in the direct mixer

PFX1 selects a row by the longest seen prefix. A suffix of length six
can be seen when several shorter histories are missing after replacement.
A word key can be seen with no long suffix and conversely. Compare
conditioning on the whole support pattern, on depth plus current word
support, on a coarser byte class and on depth plus prefix. The feature
vector is fixed. Test adding one weight row and replacing the previous
class row. Include the same number of rows with a constant key.
Use RFC 0175 and 0177 screening and transfer gates before promotion.

## Decision

Reject. The best replacement on book1 saved 638 bytes, below the
required 1,827. d-D-I-A uses divisor 2^D. Add the row when A=1 and
replace the fourth row otherwise. In order I=0 through 12 the keys
were constant, nine support bits, four word support bits with depth,
depth with prefix, last class with prefix, depth with previous byte,
depth with last two classes, supported order count with shift and
match, previous four errors with prefix, word support with prefix,
word support with previous byte, word support with two classes and
last twelve history bits. Only indices through 11 were run.
[Measurements](../../research/experiments/2026-12-14-wrap.md)
