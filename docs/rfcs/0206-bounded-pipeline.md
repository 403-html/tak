# RFC 0206. Validate the full global codec under one decimal GB

## Question

The RFC 0174 artifact cleared Kanzi TPAQX by 84,663 bytes but its
encoder exceeded one decimal GB. RFC 0197 verified the packed
transform separately. Can FAST12 reproduce the complete artifact
under the smaller limit and use two cores for entropy coding?
Pieces reset independently. Two concurrent pieces may offset the
packed sort cost without changing a single coded byte.

## Acceptance

Use a fresh input read, full automatic selection, sort, eight
pieces, all framing, CRC, full inverse and external comparison.
Require the stored RFC 0174 artifact digest and exact enwik9
restoration. Reject if either operation exceeds 1,000,000,000
bytes. Bound child address spaces by phase and sample combined
RSS. Record temporary disk separately. Compare sizes with existing
controls. No new size record follows from byte identity. This is
one full engineering run. Do not rank times across hosts.

Compare one and two workers on smaller fixed input with warm-up
and five alternating repetitions. Require at least 10% lower median
encode and decode times on the entropy stage before retaining the
option. Require exact artifacts on mixed transfer files and
unchanged Calgary outputs. Reject malformed or truncated pieces
without releasing the damaged block. No public format change.

## Scheduling and compatibility

Keep one worker by default. Set TAK_WIDE_WORKERS to 2 for the
paired experiment. Reject other counts before processing pieces.
Stage one piece per available slot. At the limit, wait for the
oldest outstanding job, validate its extent and append it in input
order before reusing its slot. Drain remaining slots in order.
Terminate and reap outstanding children after a failure. Never
overlap a global sort or inverse with a piece worker.

This schedule applies only to the independently reset wide methods.
Keep all field offsets, lengths, checksums and decoder operations.
Worker count is local policy. No option or model data travels in
the stream. A serial decoder can read the paired output. A failed
job can leave a partial target. Discard it. The CLI temporary
directory owns intermediate files. Validate CRC before publishing
each restored block. Earlier verified blocks can remain on error.

## Decision

Retain the opt-in paired schedule. On eight equal test pieces
median encoding time fell 44.6% and decoding time fell 42.0%.
The full FAST12 artifact matched RFC 0174 and restored enwik9
under the decimal budget. The worker option alone does not impose
a memory cap. Use the measured limits in the [report](../../research/experiments/2026-12-16-bounded-pipeline.md).
