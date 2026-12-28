# RFC 0299 — Bound disk use during DH01 encoding

Status: retained for the optional split DH01 research path.

## Problem and hypothesis

The existing encoder keeps both the token input and the complete sorted
column during sorting. On enwik9 those files alone total 1,808,280,758
bytes. Reuse the token file for sort output and code pieces starting at
the end. Test whether this reduces combined scratch and archive space
below 1 GB on enwik9 without changing any artifact bytes.

## Procedure and gates

Both current sort implementations consume the entire input before the
first write. Use independent file positions on a disposable file only.
Read slices directly. Release each completed suffix by truncation. Emit
coded files in original order. Forward processing would keep most of the
sorted input live alongside the growing archive. Preserve one or two
workers and existing bounds. Never modify the original.

Require matching complete SHA-256 on existing enwik9 windows, Calgary
and full enwik9. Require exact restoration, including the RFC 0298
decoder. Keep the 1 GB process budget. Report time separately because
the previous full run used staged clocks. Reject any stream change.

## Implementation and limits

Use the split eligibility threshold on the transformed length. After
recording its CRC, pass only the private token file to sort-consume.
Open the destination handle at position zero without truncation. Future
streaming sorts must not use this path unless they guarantee that writes
cannot destroy unread input.

Visit starts 125,000,000 × i in descending order, ending at zero.
Use the smaller of 125,000,000 and the remaining length. Reject invalid
slice bounds before allocation. Drain workers in launch order. After a
successful exit require 1 to 2 × slice length + 8 coded bytes. Truncate
the sorted file at that start. All outstanding reads end at or below it.
Stop and reap pending workers on error. Keep private codes until assembly.
Append each original little-endian u32 length and payload in increasing
start order and remove each code after copying.

High-entropy input can require more disk. During assembly the archive
coexists with unconsumed codes. No universal 1 GB disk bound follows.
Check free space separately from the process memory limit. A failed
encode can leave a partial destination as in the original encoder.

## Decision

The full archive matched byte for byte. Sampled file lengths peaked at 904,140,735 bytes including the destination.
See the [joint measurements](../../research/experiments/2026-12-28-inplace.md).
