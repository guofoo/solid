# mainred1: the engineer's hand-back (Codex, gpt-6.3-astra, session 01a2762a), 2026-12-14 12:07 to 12:17, head `42531649`

Saved by the architect from the engineer's last message, unchanged.

Both repairs are committed locally on `mainred1`. Only the two requested test files changed.

**`f4ed1945` — Source guard.** Confirmed that the range’s second dot made the local `ends` appear to be a forbidden field. Both field scanners now skip dots immediately following another dot. Added all eight requested cases unchanged, plus two `.description` cases and a struct update.

**`42531649` — Enclosure record.** Fillet 1’s saved picks, in order, are Line 1/4, 1/2, 2/3, 3/4. All four tie across the two 70 mm faces, where two 35.5 mm fillets need 71 mm. N-332 clause (a) gives each picked edge its own position. Line 1/4 wins as the first pick on both routes. Only lines 81–82 changed. I saw no other edge choice right by luck in either record.

**Release runs**, offline, four threads, elapsed seconds from `date`.

| Run | Result | Seconds |
|---|---|---:|
| Source guards, warm build | 34 passed | 57 |
| Whole `approx1` module | 31 passed | 329 |
| Guard repair removed | 1 passed, 2 failed | 37 |
| Old record restored | 1 failed | 84 |

Both put-backs reproduced the expected failures, including `refresh.rs:93: .ends`, all six false alarms, and both enclosure routes at `approx1.rs:180`.

Skipped as instructed: whole app crate, model and engine crates, demos and volumes.

Tree clean. Nothing of mine running. Nothing pushed.