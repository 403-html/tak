# RFC 0263. Remove a redundant carriage return before folding

MW23 folds LF into a space but leaves CR in the word context.
The transfer text War and Peace trails method 5. When every LF
is preceded by CR, remove exactly the CR immediately before
each LF. Restore it after separator decoding. Other CR bytes
are literal. Test a private frame with the folded length in
the marker field. Preserve the CRC over the restored bytes.
Require gains over MW23 and method 5 on both world192.txt
and War and Peace before adoption. Keep the 8 MiB bound and
the original NMEDIUM selector for other files. Reserve another
CRLF book for transfer. Both earlier inputs are development data.

## Decision

Reject unconditional removal. An offline normalized input
screen saved 25,288 bytes on War and Peace but increased
world192.txt by 2,852 bytes. It used the normalized length
and CRC. This is a predictor screen only. See the
[report](../../research/experiments/2026-12-20-medium.md).
