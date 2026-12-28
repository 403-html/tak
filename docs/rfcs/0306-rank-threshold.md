# RFC 0306. Identify the actual rank threshold

The first full DH01 piece spent about 18.91 of 24.31 MB on rank
decisions. Its final rank suffix bit alone cost 2.99 MB. The run
mixer hashes a prefix p independently of the remaining shift d.
The same prefix can therefore pool comparisons against different
thresholds. For example p=1 can split at 3, 6 or 12.

For suffix bits only, change the hash tag to 256 plus the low byte
of (2p+1) shifted left by d. The odd part recovers p and the number
of trailing zeros recovers d for ordinary noninitial ranks. Allow
aliasing on the special first symbol. Keep the actual decision group,
plain contexts, live interval, geometry and coder unchanged. Compare
tagging by shift alone and changing only the first ten keys to the
threshold while keeping eight split-aware keys as they were.

Use complete streams on the three RFC 0300 enwik9 windows. Require
0.1% pooled savings, at least two wins, exact bytes and a decimal
GB per process. Require both endpoints and Calgary to shrink and
no file above 1.25 times control before full testing. Use no runtime
search or new public identifier.

## Decision

Reject. Threshold, shift and partial threshold increased the
complete total by 3, 87 and 15 bytes. No transfer or wire change.
See the [measurements](../../research/experiments/2026-12-28-decisions.md).
