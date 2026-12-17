# RFC 0244. Reduce the step after warm-up

RFC 0239's faster fixed update improved most short files but
added 1,032 bytes to book1. RFC 0241's combination lost 1,681
there. Keep the existing folded route. For unfolded data try
the best sparse lag group with RFC 0241 fading and a fixed
divisor. Compare divisors 8192 and 16384, then a step schedule
using 4096 on the first 16 KiB, 8192 up to 128 KiB and 16384
afterwards. Compare that schedule without fading. A single
counter of already observed bytes selects the step. No size
or filename hints. Use RFC 0239 screens, transfer and full
Calgary gates. Advance the smallest five-file arm. Require each
of the 126 earlier Calgary wins to survive before promotion.

## Decision

Advance the staged update with fading as LG32. LAG32 selects LG32
only in place of AUTO10 FLD1. It saved 4,060 bytes on Calgary, 686
on Canterbury and 1,906 across the enwik9 windows. Retain the old
folded model. The inherited raster route still lost on kennedy.xls.
[Results and limitations](../../research/experiments/2026-12-17-lags.md).

## LG32 decoder delta

Use the [FLD1 rules](0194-small-fields.md), including byte order,
framing, bit coding, field histories, allocation, CRC, bounds and
all rejection rules. Change ASCII magic to LG32. Reset at each
block. Keep the original table cap of 2^23 packed trees. Make
only these changes.

1. Append four keys after the original 28. With B(d) the byte
   d positions back or zero if unavailable, append 256 B(d)
   plus B(2d) for d = 2, 4, 8, 16 in order. Apply the same
   per-index hash. Keep the first nine keys for support depth.
   Use 67 weights per row with the two match features last.
2. On each count transition increment the observed count up to
   255. Replace an opposite count c above five with
   5 + floor((c - 5) / 8). Leave smaller counts unchanged.
   Enumerate from zero as in RFC 0165. Exactly 3,100 states fit
   the 12-bit representation. Keep the original lookup, odds,
   purity and eviction formulas.
3. For each bit of byte i, starting at zero, update each weight
   by the signed product of uncalibrated error and feature divided
   toward zero by 4096 for i below 16384, 8192 for 16384 through
   131071 and 16384 thereafter. Keep the original clamps and
   calibration. A feature has magnitude at most 3072. Error times
   feature fits signed 32 bits. Sum the four rows' dot products in
   signed 64 bits. No parameters travel with the file.

The lag_payload_vector test fixes a sample payload. This method
has no TAK-C identifier. Older research readers reject the magic.
