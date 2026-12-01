# RFC 0088: Distribute the TWD6 training sample

- Status: Rejected at the pooled enwik9 size gate
- Date: 2026-12-01
- Scope: Maximum-compression encoder research
- Format change: None

An 8 MiB prefix may overrepresent the first topics in a long
input. Sample the same number of 64 KiB blocks over the whole
input. Let N be the number of blocks including a short tail.
For N greater than 128, train on block floor(i times (N−1)
divided by 127) for i in 0 through 127. Use the existing prefix
when the input has 128 or fewer blocks. Both the word counts and
the adaptive palette use those blocks. Preserve the word and
palette scores and the wide-chain TK32 encoder.

Compare the RFC 0087 prefix and distributed arms on two 16 MiB
enwik9 windows at offsets 124999680 and 624951296. Use independent
Silesia dickens and samba as transfer checks. Charge the complete
artifact. Record all preparation, encoding, wrapper assembly, and
decode-and-compare times and peak process RSS for one run per arm.
Require exact restoration, less than 1 GiB peak process RSS, a
pooled window gain of at least 0.10%, and a gain on at least one
held-out input. Retain the previous profile on per-file ties and
regressions. Only then run a full enwik9 trial.

## Result

Distributed training saves 6,937 bytes (0.079%) across the two
enwik9 windows, 156 bytes on Dickens, and 34,176 on Samba.
All eight streams restore exactly. The enwik9 screen misses its
gate. Keep the prefix as the default and preserve distributed
training as a measured encoder option.

[Experiment report](../../research/experiments/2026-12-01-twd6-distributed-training.md)
