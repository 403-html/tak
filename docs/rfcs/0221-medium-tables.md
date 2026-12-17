# RFC 0221. Reuse longer context histories on medium text

The 4 MiB route still uses the small FC12 tree budget. Collisions
can erase rare word contexts before they recur. Test MS12 with
2^23 slots and a second arm using the FLD1 field keys with the
same capacity and 4 MiB extent. Use a disposable build per arm.
Compare both text files in the Large Corpus. Prefer the smaller
aggregate if both files beat EX12. Otherwise reject. Limit any
promotion to inputs over 1 MiB through 4 MiB with at least 95%
ASCII printable or whitespace bytes in the first 64 KiB. Preserve
ELF priority. Apply 0220 gates. No published format changes.

## Frozen transfer check

The field arm was smaller on both files. After freezing the parameters,
add the first and last 2 MiB of enwik9. The original 6 MiB slices
bypass the text route. Apply the same 1.25 regression bound to the
smaller windows. Disclose how many actually take the field route.

## Decision

Keep the field model as MF12 for research. It saved 63,915 bytes
over the two EX12 text files. Raising the MS12 cap alone saved
9,802 bytes. MF12 uses the FLD1 field predictor and its original
2^23 tree cap with the MS12 envelope, 4 MiB extent and ASCII MF12
magic. No row predictor, line folding or extra metadata. See
[RFC 0224](0224-copy-evidence.md) for dispatch.

[Measurements](../../research/experiments/2026-12-17-large.md).
