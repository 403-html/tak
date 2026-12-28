# RFC 0298 — Reuse the destination during split token decode

Status: retained for the optional split DH01 research path.

## Problem and decision rule

RFC 0296 needs 904,421,339 bytes of scratch alongside the 1 GB result.
Test one private file on the destination filesystem. Publish it only after
validation. Count its entire size even before publication. Require exact
enwik9 restoration, combined work and output below 1,001,000,000 bytes,
a 1 GB process budget and elapsed time within 10% of 662.379 s. Check
forced splits on Calgary and the existing enwik9 windows. No format change.

## Design

Buffer half the tokens in logical order. Pack the rest against the end
of the declared output, then expand the halves in order. Validate the
permutation before moving bytes. Avoid a full in-memory copy because the
largest valid input leaves no space for the decoder. Keep both checksums.

## Verification protocol

The initial integrated run shared CPU with development builds during
entropy decoding. Retain its measurements. Repeat once on the final
combined binaries in isolation, using the same elapsed limit and file
digests. If the isolated run misses the limit, leave the original split
path as the default for split users and keep this as a separate experiment.

## Algorithm and safety

Let D be the declared result length and N the inner length. Require
1 ≤ N ≤ D ≤ 1,000,000,000 and enforce the caller's limit. The entropy
workers and inverse sorter operate on a private file beside the requested
destination. Read the RFC 0293 plan in logical order. Each record contains
a little-endian u32 offset and u32 count. Require 1 through
floor(N/32768) + floor(N/65536) + 1 records. Reject partial records, zero
counts, gaps, overlaps and incomplete coverage of [0,N).

Split a record if necessary at logical position M = floor(N/2). Sort
records by physical offset. Gather the first M tokens by logical position
into a buffer of N − M bytes. Place the remaining spans at the right edge
of [0,D) in descending physical order. Each span can only move right or
stay in place because D ≥ N and removing earlier spans creates holes.
Copy from high to low in chunks of at most 65,536 bytes to protect
overlapping sources. Save the updated offsets.

Expand the first half into the prefix with a hard output limit of
D − (N − M). Each remaining token produces at least one byte, so this
cannot reject a valid stream. Gather all remaining tokens into the same
buffer before lifting the reservation. Resume expansion. Require exactly
D output bytes and the original inner and outer checksums. The buffer
uses at most 500,000,000 bytes. It exists after the inverse sorter exits.

Publish by creating a hard link without replacement. Remove the private
name on normal exit or a handled exception. The link needs filesystem
support. A crash can strand a private directory. Only the controller may
supply the disposable work path. Checksums do not authenticate content.

## Decision

The isolated repeat passed the timing gate. Both runs restored the full input with 280,960 extra bytes beyond the output.
See the [joint measurements](../../research/experiments/2026-12-28-inplace.md).
