# RFC 0137. Measure the opportunity for local alphabet profile selection

A file can contain regions with different alphabet memory lengths. Measure the best possible result from switching ALC1 and MSC1 at fixed 1 MiB boundaries before designing a predictor or a new format. Start fresh at each boundary. Encode each block with both existing profiles and take the smaller complete artifact. Resolve ties in favor of MSC1. Sum the actual artifact sizes. This is an optimistic bound for this partition. It excludes any outer index, and each inner stream already identifies its profile.

Use every RFC 0136 structured and five-file transfer input exceeding 1 MiB. Compare each file with its smaller *unsplit* complete stream. Record the within-partition gain and the net difference after resets and framing. Require a strictly smaller pooled size on each panel before testing the frozen enwik9 windows. Verify both reconstructed block sequences exactly. A rejection applies only to independent 1 MiB streams. A model that preserves the BWT and switches probabilities inside a stream would need a separate experiment.

## Decision

Reject independent 1 MiB streams for general-purpose selection. Perfect block selection saved 178 bytes across the two eligible structured files but cost 50,876 bytes on the two transfer files. Only the database benefited from choosing different profiles within its partition. An offline test that keeps the original BWT and both predictors warm would isolate local prediction gains from partition costs. [Measurements](../../research/experiments/2026-12-11-alphabet-blocks.md)
