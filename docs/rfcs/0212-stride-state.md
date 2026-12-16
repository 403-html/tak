# RFC 0212. Two-state trust in a column's constant difference

A run of constant increments in one column may survive changes
in other columns. A bigram has no access to the three preceding
rows. RFC 0211 overwrote evidence from the original match finder.
Instead preserve RFC 0210 predictions and use a rank-two
nonnegative matrix product along the rows of each short column.
State zero emits from the original bit predictor. State one emits
only the extrapolated byte 2a−b modulo 256 where a,b are the two
previous values. A successful prediction may signal a persistent
counter. A broken prediction may signal an interval of ordinary data.

For each phase keep posterior mass w in units of 65536. Reset
it to zero when stride changes. Before the byte use a transition
with probabilities 1/64 and 63/64 into state one from zero and
one. Round down. For each bit take the state-weighted mean zero
frequency rounded to nearest, clamped to 1..4095. Update w to
floor(65536 w t / (w t + (65536-w) m)) after the bit. Here t
and m are the two emission frequencies for the observed bit.
This is the normalized product of a transition and eight diagonal
emissions. Train the underlying predictor unchanged. Use u64.

Controls use the same extrapolation, phase, previous outcomes
and base frequencies. Compare constant prior 1/2, adaptive success
counts per phase with one pseudo-count per outcome and halving
at 64, and the same counts conditioned on previous success. All
apply identical within-byte conditioning. Test the spreadsheet
first. Require fewer bytes than all controls and method 5 to
advance the tensor arm. Otherwise consider a winning classical
arm under the same file gates. Do not increase rank. Test the
winning arm on both mixed streams, shared image and independent
transfer inputs before considering adoption.

## Decision

Reject for selection. The two-state product beat all three matched
alternatives but lost to phase alone and method 5. This result gives no
evidence that larger rank would help.

[Measurements and protocol](../../research/experiments/2026-12-16-mixed.md).
