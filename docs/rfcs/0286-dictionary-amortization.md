# RFC 0286. Require repeated use before reserving a byte

RFC 0285 saved 2,902 bytes on the three development windows
and won both endpoints. It lost 7,706 bytes on Calgary.
Dictionaries above 1 KiB on small files are a likely cause.
Keep alphanumeric runs with at least 64 or 256 occurrences.
Bound training to the first 2,000,000 bytes. Determine vacant
bytes over the whole input. Emit ordinary RMG1 if no entries
qualify. No trial encoding. Choose by pooled development size
before transfer and apply the gates from RFC 0280.
Keep the existing small-file policy for product comparisons.

## Decision

Advance the 256-use pilot. It saved 2,917 bytes on the three
windows. The endpoints saved 1,252 in total. Calgary saved 1,970.
These are forced RMG1 comparisons. See RFC 0288 for the
implementation difference.
See the [report](../../research/experiments/2026-12-21-collation.md).
