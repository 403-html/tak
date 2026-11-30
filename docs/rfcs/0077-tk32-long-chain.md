# RFC 0077: Search longer TK32 match chains

- Status: Rejected at the first size gate
- Date: 2026-11-30
- Scope: Maximum-compression encoder
- Format change: None

The current maximum-compression profile uses 64 probes
and an 8 MiB chain. Test 128 probes and a link window up
to the existing 64 MiB match distance limit. Repeated
prefixes can leave longer matches behind the current
probe or distance limit. Keep the ordinary candidates,
price rules, first-longest tie rule, and early stop.
Cap the ring at the next power of two that covers the
input, up to 64 MiB. The maximum link allocation is
256 MiB. Use the existing decoder.

Compare complete streams on two enwik9 windows of
48 MiB at byte offsets 124,999,680 and 624,951,296.
Use independent Calgary book1 and Silesia mozilla as
transfer checks. Charge all bytes and require exact
restoration. Use one screening run per input and arm.
Start full enwik9 if the first window saves at least
0.5% and peak encoder RSS stays below 1 GiB. Continue
the other screens during the full run on a separate
allowed logical CPU and record that overlap.

Record wall time and peak RSS for encoding and for
streaming decode and byte comparison. On full enwik9,
require exact restoration under the existing output
limit, a smaller complete artifact, and peak process
RSS below 1 GiB in both directions. The immediate
target is at most 235,828,939 bytes, within 500,000
bytes of the measured Zstandard-19 artifact or smaller.

## Result

The first window saves 29,413 bytes (0.216%). The second
saves 29,169 bytes (0.224%). All eight outputs restore
exactly. The first window fails the size gate. Stop this
candidate before the full enwik9 run.

[Experiment report](../../research/experiments/2026-11-30-tk32-long-chain.md)
