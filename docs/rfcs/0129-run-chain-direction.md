# RFC 0129. Reverse the conditioning direction of the run chain

Sorting suffixes groups bytes by their right contexts. Sorting reversed blocks groups original bytes by their left contexts. Identical bigrams can belong to different such long contexts. Test whether this change improves the run-length site chain. Cross forward/reversed order with both RLC1 and its feature-matched smoothed control. Attribute the direction effect and the weight-update effect separately.

RRC1 uses RLC1 operations and RRS1 uses RLS1 operations. Reverse each raw block in place immediately before the forward BWT and immediately after inverse BWT. Compute and verify the checksum in original order. Keep the RFC 0125 boundaries, byte counts and resource cap. The profile magic identifies the direction for all blocks in the stream. No dictionary or side stream is transmitted.

Use the RFC 0125 panels plus /usr/bin/comm, Paper/canvas2.pgm and DejaVuSerifCondensed.ttf. Require smaller complete reversed chain size than forward and reversed smoothed on the combined enwik9 windows to justify a full enwik9 trial. Compare a maximum-search Calgary portfolio using the smallest verified stream per file, including the prior selection. Use exact restoration and 1 GiB per process. Report transfer losses, search effort and selected-pass costs separately. No ordinary CLI profile changes.

## Decision

Close the full enwik9 trial. The reversed chain used 67,033 more bytes than its forward control on the windows. Retain the per-file measurements for Calgary selection.

[Complete artifacts and measurements](../../research/experiments/2026-12-05-local-alphabet.md)
