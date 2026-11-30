# RFC 0080: Decode the TWD2 payload in place

- Status: Paired decode gate passed
- Date: 2026-11-30
- Scope: Research decoder I/O
- Format change: None

TWD2 locates a complete TK32 stream after a variable-length
dictionary. Pass that offset to the existing seekable TK32
decoder. Present physical EOF as logical EOF and translate
logical offset zero to the first byte of the embedded stream.
Reject offsets beyond EOF, seeks before logical zero, integer
overflow, and invalid inner streams. Retain the outer expansion
limit, exact length, and CRC check.

Support explicit `--scratch` for the previous copy-based
procedure. The default must decode even when free scratch
space is smaller than the embedded artifact.

Compare the copy and direct procedures on frozen Silesia
dickens and reymont TWD2 streams. Time one warm-up and five
paired decodes per procedure, alternating order. Require
exact restoration and peak process RSS below 1 GiB. Advance
if the sum of median times grows by no more than 5% and
direct decode creates no payload copy. Verify the full frozen
232,193,874-byte enwik9 artifact with the direct decoder.

## Paired results

All 24 decodes restore exactly. The sum of median times
falls from 5.248 s to 5.187 s. Direct decode uses no
payload copy and meets the memory and time gates.

[Experiment report](../../research/experiments/2026-11-30-twd2-seekable-payload.md)
