# RFC 0172. Length decision histories

RFC 0171 measures rank mass on several horizons. In a long block,
the probability that a given symbol repeats can also change quickly.
A symbol that produced long runs earlier may now occur only once.
Instead of relying on its last length, test bounded histories of each
length decision. Distinguish the level of a residual from its prefix.
No rank decisions or framing rules change.

Screen against RMA0 on the same three sorted slices. Charge the payload
with identical resets and no side channel. Advance at 0.1% pooled savings
and exact reconstruction. If the threshold fails, test direct log lengths
from previous visits with the same gate. Reserve /usr/bin/objdump and
/usr/share/zoneinfo/tzdata.zi for transfer. Require no file above 1.25
times the control and a 1 GiB process limit before full validation.

## Trials

For length tag 512 through 767 take the level as tag minus 512, capped
at 31. Remember this level for residual tags. A residual key is 32 plus
32 times the level capped at six plus the low prefix byte capped at 31.
Maintain binary histories by key, and by key crossed separately with
f, g, f mod 64, and o mod 128 from the site. For each history use the
last 4, 16, 64 and all visits. Use the twenty otherwise zero mass inputs
in length decisions for their half-count stretches divided by three
instead of two. This tests each decision directly.

For the direct alternative, remember each symbol's last four lengths,
missing values zero. With v equal to length plus one and k its level,
take L = 96 k + floor(64v / 2^k) − 64. Use twelve inputs in addition
to RMA0. First use the four corresponding L differences for a versus b,
then the four values for f and the latest two for o and t respectively.
Test all decisions, length decisions only and all decisions gated by a
mean run length of at least three over the latest 256 completed runs
(or all available runs). Use zeros while disabled. No in-band flags.

## Decision

Reject. The direct histories increased payload size by 1,241 bytes.
The best of the three direct length variants saved 424 bytes. The
gate required 1,511. Do not assign a stream identifier.
[Report](../../research/experiments/2026-12-13-rank-mass.md)
