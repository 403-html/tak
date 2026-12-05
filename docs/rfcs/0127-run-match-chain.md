# RFC 0127. Continue a run-symbol match across visits

RFC 0126's pair-successor prediction reduced loss on enwik9 windows and increased it on Calgary. Repeated visits to a pair alias different sequences. Instead find an earlier occurrence of the last four run symbols and keep advancing that occurrence after each correct prediction. The full matched suffix can then exceed four symbols. Test the dependency with the same RLC1 base and identical inputs for every update.

Store a ring of 2^20 run symbols and 2^18 direct-mapped (four-byte key, successor position) entries. Verify the key and extent before use. Prefer a continuing match to the lookup. On a correct prediction, advance the source by one. On a miss, discard it. Overwrite the lookup entry for the current context only after deciding the prediction. Record every actual symbol. Reset at each block. This uses past decoded symbols alone.

Use cold copy probability zero and hot copy probability 3/4. Update the rank-two posterior exactly as in RFC 0126. Share a weight among events with the same prior continuation-hit count capped at three. Compare the chain against fixed and classical smoothed weights with the same predictor and count. Also disable continuation while retaining four-symbol lookup to isolate the longer dependency. Screen the four RFC 0126 panels and reserve /usr/bin/tr, Paper/bricks2.pgm and the GFDL-1.3 license. Require smaller loss than base and smoothed on each panel before prospective complete artifact validation. Scores are offline and exclude framing.

## Decision

Extending the match helped on the larger panels. Smoothing beat the fast chain on all five panels. Reject the proposed fast chain.

[Report and raw data](../../research/experiments/2026-12-05-local-alphabet-probes.md)

A follow-up control (lookup-streak) also partitions the fresh lookups by their preceding hit streak. This matches the continuation arm's lane rule. Retain the original single-lane lookup rows for replication.
