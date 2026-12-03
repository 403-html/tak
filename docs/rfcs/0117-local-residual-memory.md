# RFC 0117. Track a latent bias at recurring rank and length sites

At two visits to the same decision tag and pair of move-to-front bytes, the recent residuals can have the same sign even when the TKA5 frequency changes. Sorting places similar suffixes nearby. Test for residual persistence across intervening decisions, with evidence fading as the number of intervening bits grows. RFC 0113 shared calibration across all symbols in a probability bin. A bigram table alone cannot distinguish the two histories.

Start with complete TKA5 probability p. At each RFC 0114 hashed pair site keep a weight w and its last observation clock. Use unsigned 64-bit arithmetic. Clocks start at one and advance once per coded decision. New sites start at w=32768. On a revisit let d be the smaller of 4096 and the clock difference. Fade w toward 32768 by setting w=floor(((4096-d)w+d*32768+2048)/4096).

Let h=floor(3 min(p,4096-p)/4). Two hidden states emit zero at L=p-h and H=p+h. Predict M=floor(((65536-w)L+wH+32768)/65536). For observed zero set F(x)=x, otherwise F(x)=4096-x. The rank-two tensor train TRH7 updates w to 512+floor(64512wF(H)/((65536-w)F(L)+wF(H))). This transition puts 1/64 total weight back into a uniform prior. TRS7 instead makes a scalar correction, w=clamp(w+4(4096z-M),512,65024), where z=1 for zero and z=0 for one. It uses signed arithmetic for the correction. TKA5 is the exact reset ablation because equal weights give p for every decision. All three profiles retain the same context tables, block transform and checksums. Parameters reset per block.

Compare complete sizes against TKA5 and TRS7 on Calgary, two enwik9 windows, both Silesia groups and Canterbury. Verify every output and require decoder RSS below 1 GiB. If TRH7 beats both controls on Calgary and the enwik9 windows, validate full enwik9 and report each transfer group, including any regression. Evaluate the unchanged settings on the Debian sample. Record scalar results even if they win.

## Decision

Close this candidate at its size gate. Relative to TKA5, the chain changed the pooled artifact size by +25,003 bytes on Calgary and +247,161 bytes on the two enwik9 windows. All 39 files restored exactly. Screen timings include byte comparison on decode.

[Raw paired results](../../benchmarks/reports/raw/2026-12-03-calibration-transfer-screen.tsv)
