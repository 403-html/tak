# RFC 0118. Switch on joint run geometry and symbol history

The same two distinct bytes can occur after a long repetition of one symbol or after frequent changes between symbols. Estimate decisions from the joint identity of the two bytes and the magnitude of the preceding rank and length. Previous models condition parts of the base predictor on these magnitudes. The RFC 0115 pair table shares its counts across all magnitudes. RFC 0116 found that adding another symbol alone increased size on the enwik9 windows.

For each decision pack g=4 min(rank_log,3)+min(length_log,3). Use the most recently completed rank and length magnitudes. Length decisions use the current completed rank. The initial logs are zero. Use the same move-to-front byte ordering and tag as RFC 0114. Form A=(256 tag+front)16+g and B=256A+older. For both unsigned keys multiply by the RFC 0116 64-bit hash multiplier modulo 2^64. Index two separate count tables by the upper 20 bits. Compute s=P(counts[A],p) and q=P(counts[B],s), with TKA5 frequency p and the RFC 0114 estimator P. Update both count rows after the bit. Use zero start, halving at 192 and block reset.

Mix p and q with the RFC 0116 fixed (TGF8), smoothed (TGS8) or tensor-chain (TGH8) rules. Support comes from the deeper B row. This tests whether confidence in the joint run context persists across decisions. It uses the same rank-two chain as RFC 0116. Disabling the chain preserves both emissions and the same count updates.

Require TGH8 to beat TKA5 and TGF8 on Calgary and the enwik9 windows before full enwik9 validation. Compare TGS8 as a stronger control on each passing corpus. Publish the three-file Silesia screen, x-ray and xml, Canterbury and Debian groups with all outcomes. Require exact recovery and decoder peak RSS under 1 GiB. Keep performance separate from the artifact-size decision.

## Decision

Close this candidate at its size gate. Relative to TKA5, the chain changed the pooled artifact size by +570 bytes on Calgary and +7,091 bytes on the two enwik9 windows. All 39 files restored exactly. Screen timings include byte comparison on decode.

[Raw paired results](../../benchmarks/reports/raw/2026-12-03-calibration-transfer-screen.tsv)
