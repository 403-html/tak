# Smaller TWD4 dictionary budgets

[RFC 0086](../../docs/rfcs/0086-twd4-dictionary-budget.md)
reduces the number of two-byte dictionary entries.

| Input | Prior TWD4 or selected bytes | 96 entries | 160 entries |
|---|---:|---:|---:|
| enwik9-124999680 | 2,295,562 | 2,314,830 | 2,304,768 |
| enwik9-624951296 | 2,150,821 | 2,167,001 | 2,158,707 |
| Silesia dickens | 2,692,506 | 2,714,610 | 2,698,542 |
| Silesia reymont | 1,335,740 | 1,337,075 | 1,337,692 |

The 160-entry candidate is closer to the 255-entry control.
It adds 17,092 complete bytes across the two windows. The
96-entry candidate adds 35,448. All eight streams restore
exactly. Neither arm passes the size gate. The best verified
enwik9 result is 231,040,611 bytes, 15,366,415 above xz -9.

## Reproduction

Use the [RFC 0084 inputs and pipeline](2026-12-01-twd4-expanded-palette.md).
Add `--entry-limit 96` or `--entry-limit 160` to its prepare
command. The complete header carries the actual word count.
Use `measure.py --cpu-time` and preserve all four stages
of each single-run screen. The host, thread count, compiler,
and pinned CPU match RFC 0084. Source `557f452` plus RFC 0086.

- [Raw trials](../../benchmarks/reports/raw/2026-12-01-twd4-dictionary-budget.tsv)
