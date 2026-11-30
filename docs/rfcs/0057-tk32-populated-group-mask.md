# RFC 0057: Index populated TK32 frequency groups

- Status: Paired speed gates passed
- Date: 2026-11-30
- Scope: Shared encoder and decoder implementation
- Format change: None

RFC 0056 clears only populated groups when an order-3 to order-6
context row is replaced. It still checks all 16 group totals.
Record the populated groups in a 16-bit mask. Traverse only the
set bits when replacing a row. Rebuild the mask from group totals
after a halving pass. Test that all model ranges remain identical.

Use the four frozen RFC 0056 streams, covering both profiles on
Silesia reymont and an 8 MiB enwik9 window. Alternate one warm-up
and five paired decoder measurements as in RFC 0056. Verify each
restoration and reproduce each artifact with the candidate encoder.
Require less than 1 GiB peak RSS and at least 3% improvement in the
sum of decode medians for each input, with no profile more than
2% slower. On success, verify the full 237,012,080-byte enwik9
stream with the candidate decoder.

## Result

The sum of decode medians drops 6.6% on the enwik9 window and
8.4% on held-out reymont. Every profile improves, every decode
restores exactly, and both encoders reproduce the frozen streams.
Advance to the full enwik9 artifact.

[Experiment report](../../research/experiments/2026-11-30-tk32-populated-group-mask.md)
