# RFC 0090: Combine the wider palette with distributed training

- Status: Rejected at the pooled enwik9 size gate
- Date: 2026-12-01
- Scope: Maximum-compression encoder research
- Format change: None

RFC 0088 gains from spreading the 8 MiB training budget.
RFC 0089 gains from adding 32 one-byte slots. Test their
composition under the existing TWD7 decoder rules. Each
changes a different part of the dictionary search. Do not
estimate the combined size from the separate results.

Use the same four inputs and frozen control artifacts. Require
at least 0.10% pooled savings on the two enwik9 windows versus
TWD6 prefix training. Require a smaller pooled result than each
individual change and a gain on at least one held-out input
versus the prefix and both individual changes. Verify exact
restoration and peak process RSS below 1 GiB. Keep previous
profile selections on ties or regressions on individual files.
Advance only the combined profile to a full enwik9 run if it
passes these gates.

## Result

The combined arm saves 7,863 bytes (0.090%) on pooled enwik9
windows and improves on both single changes in aggregate.
It saves 74,591 bytes on held-out Samba. Dickens favors the
96-slot prefix arm. Every stream restores exactly. The enwik9
gate fails by 907 bytes. RFC 0091 tests a larger sample.

[Experiment report](../../research/experiments/2026-12-01-twd7-distributed-palette.md)
