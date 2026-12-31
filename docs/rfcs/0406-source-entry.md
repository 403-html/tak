# RFC 0406. Use consecutive source positions to detect copy onset

RFC 0405 found that cutting persistence on apparent continuity
cost more than doing so on a known jump. Does the first
consecutive pair of source positions signal the start of a
copy even when the previous posterior is low? Equal adjacent
bytes can follow different five-run matches at different
distances. The needed state spans both lookups and all
preceding rank and singleton decisions.

Keep newest forecasts and DM02 survival. Store each run
index in a parallel u32 per copy slot. Move both entries
together on eviction. Exact adjacency increases entry from
16 to 256 out of 65,536. The piece bound prevents index wrap.
This adds 204,800 bytes per worker. No stored positions.

Compare exact adjacency (Exact), modulo-four adjacency
(Modulo), always higher entry when both matches exist (Both)
and the RFC 0357 gradient with exact adjacency (Adaptive).
Use DE06, DM06, DB06 and DA06. Match allocations and expose
the same position information. Keep DM02 as fixed control.
No change to the forecast source, rank or public format.

Use RFC 0405 gates with Exact against all four references.
Only a strict win on all panels justifies exact positions.
A matched gradient win rules out a tensor-specific claim.

## Decision

Reject. Exact saved ten bytes against Modulo but added five
against DM02. It won only one window against DM02. The extra
state is unjustified. Stop before transfer. See the
[report](../../research/experiments/2026-12-31-interactions.md).
