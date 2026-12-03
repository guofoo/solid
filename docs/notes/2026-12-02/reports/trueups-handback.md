# Small true-ups: first hand-back of branch `trueups` (2026-12-02, about 15:56)

By a Claude engineer (Opus). This is the architect's record of the engineer's report, which
was delivered as a message. The brief is `rulings/trueups-brief.md`.

**Can this be merged: No**, by the engineer's own answer: `tools/gate/volumes.sh` finds one
line that is not in its table (the new fixture
`crates/model/tests/fixtures/m4-countersink-v0.30.6.solid`, exact at 23,649.213 mm3; by hand
24,000 - (pi 2.25^2 20 + the cone of the 8.3 mm sink) = 23,649.214), and the whole suite
was not rerun after one test was corrected. All 34 recorded lines match, so the new
countersink table changed no existing part. All thirty demo scripts pass.

Six commits. Per ruling:

1. **Done.** The countersink column is ISO 15065:2005, Table 1; the comment names the
   standard for each column and says which are unchecked. M12 and the uncommon sizes keep
   their presets. In `demos/v0.26.sh` the M6 sink's radius goes from 6.2 to 6.3, so the
   expected volume rises by about 8.85 mm3.
2. **Done, with no new file version.** A Hole stores its sink's diameter itself, so an older
   file opens at 8.3 and its Size reads "M4 custom" (`a_countersink_from_a_file_of_v0_30_6…`,
   with a fixture written by the day's `main`).
3. **Done.** The Size list shows the first-choice sizes, then M3.5 and M7; the sizes that
   were dropped can still be typed or read from a file.
4. **Done.** The recovery offer shows local time (the platform crate `makepad-civil-time`
   was added to `Cargo.toml` and `app/Cargo.toml`).
5. **Done.** Each STEP solid takes the part's own name, else the file's name, else
   "Untitled"; the product follows. In `demos/v0.27.sh` 'Chamfer 1' becomes 'bracket' in
   four places.
6. Not done (a working file left by an unclean end).
7. **Partly.** The position label names the part. Not done: a copy named as a copy; the Rib
   row lighting the base.
8. **Done.** "Hole copy N does not land on the part…", in both engines.
9. Not done (a second press cancelling the first).

Nothing under `vendor/` changed. Sent back at about 15:56 to merge `main`, add its one line
to the table in a commit of its own, rerun everything, and take 7, 9 and 6 as far as
forty-five minutes go.

## The second hand-back (about 18:07), from the engineer's last message

**Can this be merged: No**, by the engineer, only because `main` had moved eighteen commits
past the commit it had tested against (`90c6dbf`); the code merged without conflict, and the
architect merged it (the changelog by hand) and built the result.

- The table of volumes, in a commit of its own (`4034d02`): one added line, the new fixture
  `m4-countersink-v0.30.6.solid`, exact, 23,649.213429 mm3. Accepted by reading it.
- At `ab88358`, on a release build: the whole suite, 1,633 passed, 0 failed, 6 ignored; all
  31 demo scripts; `tools/gate/volumes.sh`, 33 bodies, all as recorded.
- `step_reply_commits…` checked that a name typed into the field reached the STEP file; it
  now checks that a part's name typed into the heading's field reaches
  `MANIFOLD_SOLID_BREP('Current part'` and the document: the same check, aimed at the part.
- Ruling 7, copies: done ("Hole 1, copy 3 of Linear Pattern 1" in the status, the pick names
  and Measure). Ruling 7, the Rib's row: already true; a test now holds it. Ruling 9: done
  for patterns, Mirror and finishes.
- Left, in the changelog's known problems: ruling 6 (a working file left by an unclean end);
  the second-press rule does not cover Extrude, Revolve, Sweep or Loft.
