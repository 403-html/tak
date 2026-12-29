# RFC 0373. Divide an uneven budget between short histories

At 16,384 entries in each short bank the copy model nearly
reproduced the 32,768-entry control. Can we shrink one bank
further without losing this property? Freeze the 40-bit product
rule of RFC 0372 and 16,384 entries for the long bank. Compare
16/8, 8/16 and 12/12 Ki entries for the two short banks.
Use 16/16 as a control and RFC 0372 half for 8/8.

For a b-bit product p and S sets take floor(p S / 2^b).
The product fits u64 because b is at most 40 and S at most
16,384. A shared tag means two distinct products differ by
at least 2^(b−12). As S is at least 4,096 their scaled
indices differ by at least one. This permits 6,144 sets
without rounding the allocation up to a power of two.

Apply RFC 0371 pilot limits. Among the three 40 Ki-entry arms
transfer only the smallest development stream that stays within
0.02% of paired size and 10% of its decode time. Require the
same on each transfer panel. Keep the 48 Ki-entry control on
development only. No format change or claim of a full-file gain.

Decision. Middle passed. Fraction did not improve on middle. Do not retain the extra split for size.
See the [report](../../research/experiments/2026-12-29-allocation.md).
