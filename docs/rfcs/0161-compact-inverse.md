# RFC 0161. Two-level occurrence ranks for inverse block sorting

RFC 0159 saved 4,017,054 bytes at 200 MB per sort but required 989,296 KiB peak decoder RSS. Test a two-level wavelet tree with 16 branches per level. Replace the full inverse permutation with high nibble ranks and conditional low nibble ranks. Two queries return the symbol and its occurrence number. Each 160 symbols need 80 packed bytes plus 64 counter bytes per level. This costs about 1.8 bytes per input byte plus rounding. Expect slower random access.

Test complete sorted data against libsais and exact inversion on Calgary, random, constant, periodic and extreme symbols. Reject invalid primary indices, early termination and failure to reach the original row. Preserve all old formats. Advance to larger blocks only after matching the reference. Require every measured process to stay below 1 GiB.

## Transform

Sort nonempty suffixes lexicographically by unsigned bytes with shorter prefixes first. Write the last input byte first and then each sorted suffix's preceding byte, skipping the whole input suffix. Its one-based sorted position is primary. For inverse start at row zero. For each output byte reject row equal to primary. Use index row minus one when row exceeds primary and row otherwise. Read symbol c there and emit it in reverse output order. Set row to one plus the number of smaller symbols plus the number of equal symbols strictly before the index. Require row equal to primary after exactly the block length steps.

The prototype encoder counts two-byte prefixes with an end marker smaller than any byte. It sorts batches of at most 120 million suffix starts. Repeated inputs that exceed one batch for a single prefix are outside the experimental encoder's search budget. Decoder validity does not depend on this restriction.

## Decision

The sort matched all reference outputs and inverted both full blocks. Retain for research. [Measurements and limitations](../../research/experiments/2026-12-12-compact-inverse.md)
