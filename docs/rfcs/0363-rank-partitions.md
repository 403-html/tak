# RFC 0363. Reuse rank partitions across decisions

Can the dense RFC 0362 arm decode faster if each bank counts
only one threshold per decision? Cache counts below the current
lower and upper rank bounds. At reset these are 8 minus the valid
count and 8. Padding has rank zero. A valid successor has nonzero
rank because successive runs have different symbols and the key
ends at the current front symbol. At each split count ranks below
the midpoint. Subtract the cached lower count to get left support.
Replace only the bound selected by the observed bit.

Compare a scalar scan with two groups of four 16-bit lanes.
In each lane 256 + rank − midpoint stays within 0 through 511.
Bit eight indicates rank at least midpoint. No carry or borrow
crosses lanes. Check all thresholds and byte values. Keep the
singleton and posterior paths unchanged.

Use RFC 0362 panels, controls, limits and exactness gates.
Repeat development decoding for the faster candidate against
dense and original. Require at least 5% lower median wall time
against dense on five passes to keep the extra logic.

Decision. Reject. Scalar led the development screen but missed
the speed threshold. See the [repeated measurements](../../research/experiments/2026-12-29-budget.md#4-repeated-decoding).
