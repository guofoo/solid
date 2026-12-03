# Time never decides whether a feature exists (N-088): hand-back of branch `cmdtime` (2026-12-02, about 21:22)

By a Claude engineer (Opus). This is the architect's record of the engineer's report, which
was delivered as a message. The brief is `rulings/cmdtime-brief.md`.

**Can this be merged: No**, by the engineer, for one reason that was the architect's to
settle: the five parts of the fifth by-hand session, added as fixtures, are five lines the
table of volumes did not have. All 33 recorded bodies matched. The architect merged the
branch, wrote the table on the merged tree and read the diff: five added lines (two covers
exact at 61,755.921457; the cap exact at 85,877.942336; a Mirror that fails because a
copy does not land on the part; the knob's reversed Hole, refused) and the header's
wording. Accepted, in a commit of its own.

## How a new feature went, and goes now

A command was checked by an engine of its own, which had built nothing: it rebuilt the
whole stock exactly to name what was picked (6.1 s of CPU on the cover, 7.1 s on the cap)
against an allowance of 5 s, and the command was dropped with no row. An edit goes straight
to the display worker, which already holds the stock and has 120 s. Now a command takes the
exact bodies that the display worker has already accepted (a store shared within the
process, held weakly), is checked on the triangle preview, and makes its row; the exact
build is left to the display worker.

## Per ruling

1. Measured by stage; the summaries are in the engineer's scratch folder.
2. `tests::new_features`: a Hole, a Mirror and a Cut on the window's path; Undo.
3. A row whose exact build was given up reads "(not exact: out of CPU time / stopped by the
   watchdog)" or "(failed: ...)", and its menu on the right button offers **Rebuild**
   (`tree_menu::...given_up_for_time...`, `finish::...given_up_for_time_still_makes_its_row`).
   There is no button beside the row's state yet.
4. Partly: Undo is tested; rows are ordinary items, so Save keeps them.
5. **Not repaired** (N2): the knob's stock costs 25.6 s of CPU cold; with enough CPU the
   reversed Hole is refused in 9 ms by the Up to Next re-entry check, so it is not a search
   that never ends. The refusal looks wrong.
6. Done by the same shared store.

CPU, before and after: the cover's Hole, dropped at 5.0 s, now 0.7 s for the command and
1.5 s for the exact body in the display worker; the cap's Hole, dropped at 5.0 s, now 0.5 s
and 2.1 s. A cut from a plane 20 above the cover is refused at once with "The cut removes
no material", which is true (it ends above the rim); at 9 above it makes its row and ends
exact.

Demo scripts: none changed; all 32 passed before the second merge with `main`, and v0.20,
v0.31 and v0.32 again after it. Every test passes except the table of volumes, as above.

## Not done

Ruling 5 (N2). A "(building)" mark on a new row. A safety net for patterns and extrusions
that run out of time. Cuts over several parts are still checked exactly on the command's
own worker. A Rebuild button beside the row's state.
