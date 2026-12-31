# RFC 0419. Keep direct indexing with zero-initialized storage

The two compact layouts reduced resident memory on all panels
but each missed a time gate. Can the allocator provide zeroed
storage without a separate directory or per-row initialization?
The physical commitment of untouched pages is platform dependent.

Keep the full 65,536 by 33 array of u16 values. Store the total
and both sixteen-count histograms in one flat zero-filled vector.
Keep RFC 0417's rule for unused ChoiceTensor vectors. Index
directly by 256 times front plus older. Use safe slices. Test
all keys and rescaling. No layout metadata in the stream.

Freeze the RFC 0417 complete panel thresholds, including the
5% time limit. Compare with a fresh Triple pass. If development
does not save at least 5% RSS in both directions, stop before
transfer. Charge the full vector to the address space limit.
Do not infer memory use on other operating systems.

## Decision

Reject. Both development median peaks exceeded the control. Stop
before transfer.
See the [report](../../research/experiments/2026-12-31-quartets.md).
