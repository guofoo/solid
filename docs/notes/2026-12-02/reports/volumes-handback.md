# The table of volumes (N-085): hand-back of branch `volumes` (2026-12-02, about 14:55)

By a Claude engineer (Opus). This is the architect's record of the engineer's report, which
was delivered as a message. The brief is `rulings/volumes-brief.md`.

**Can this be merged: Yes.** One commit, `fbfec02`; no product code changed.

- **The test** is `crates/model/tests/volumes.rs`, run with `tools/gate/volumes.sh`;
  `SOLID_VOLUMES_WRITE=1` writes the table anew, and without it the test never writes. It
  opens each part and builds every root body as the app does, through the display worker,
  waiting for each body's final answer. A forced difference printed old and new side by
  side with the relative differences (-1.3e-4, -1.7e-11).
- **The table**, `tools/gate/volumes.txt`: 27 files, 29 bodies. 17 are exact. 8 are
  approximate: 4 ran out of time (Mirror 2 of the three covers, the circular pattern of
  knob2), 2 knobs where "the exact kernel could not verify this shape", 1 loft and 1 sweep
  in `handle-and-funnel`. 4 bodies failed: the fixture with a missing line, and three
  pillow blocks with "could not verify Extrude 1 edge on its input". Five files open with a
  note.
- **Running out of time.** The test cannot change the CPU allowances: they are the app's own
  5, 10 and 15 s, set inside the engine. `cover-v1` finished exact on one run and ran out on
  the next. So a body that runs out, or that needs the 15 s attempt, is recorded without
  numbers, left out of the comparison and listed at the end. Five runs, two beside a full
  run of the model's tests (446 passed, 0 failed): the table was the same every time.
- **Cost:** 170 to 190 s of CPU a run, about 70 s by the clock; about 120 s of it is the four
  bodies that run out.
- **Missing from the engine:** it counts only sharp edges, not smooth or seam edges, and
  gives no count of vertices.
