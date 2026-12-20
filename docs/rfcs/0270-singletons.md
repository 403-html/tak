# RFC 0270. Store first observations as nibbles

RFC 0269 still loses to max6 on book1, book2 and news.
A tree after one observation has just four visited nodes.
Save the nibble instead. Replay that path on a second hit.
Can we retain more history in the same eight MiB of slots?

Split the budget equally between eight-way trees and direct
first observations. Keep NASSOC routing. Test book1 first.
Stop if it reaches 196,028 bytes or more, exceeds 16 MiB RSS
or fails a byte comparison. Otherwise require wins against
max6 on each Calgary file and preserve both endpoint wins
against ZPAQ method 5. Retain the 1.25 times xz size limit.
Use private builds only until all screens pass.

## Decision

Reject this split. It saved 2,028 bytes over NASSOC on book1
but needed another 1,048 to beat max6. Stop at the first gate.
No new identifier. See the [pilot](../../research/experiments/2026-12-20-tiny.md).
