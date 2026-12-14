# RFC 0200. Reuse word slots for binary byte contexts

## Hypothesis

RFC 0199 beats method 5 in aggregate but loses 789 bytes on geo.
Word histories have little meaning in binary fields. When one
of the last four decoded bytes was zero or had its high bit set,
replace the current and combined word keys in RFC 0199 with
h AND 0xff00ff and h AND 0xff0000ff. These keys recover two
sparse dependencies from AUTO9 without two extra lookups.
Use only decoded history, including no synthetic leading zeros.
Keep the class/pair key. Apply the rule to both direct methods.
No signature or pilot encode is needed.

## Test

Screen against RFC 0199 and method 5 on all Calgary members.
Require fewer complete bytes than method 5 on every member,
a smaller sum than LEAN, exact recovery and the same speed
and memory gates as RFC 0199. Reject any transfer regression
above 1.25 times AUTO9. Reserve /usr/bin/ld and /usr/bin/readelf
for an additional binary transfer check. Do not retain a new
decoder unless the screen passes and repeated measurements
confirm the advantage. Use distinct private identifiers in that case.

## Decision

Reject. The complete sum fell by 1,167 bytes, but geo still
exceeded method 5 by 281 bytes. Keep the negative screen.
