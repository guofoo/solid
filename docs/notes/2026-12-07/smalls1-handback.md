# `smalls1`: hand-back (in hand at 02:43; head `66a1b622`)

From the `smalls1` engineer (`a59d41d1cd0748b32`, `.worktrees/v019`, branch `smalls1`
on `status1` at `63259ed6`), started on the 6th from `smalls1-brief.md` (eleven items).

**Can this be merged: No.** The app's whole test crate has not passed in one run on the
final head 66a1b622. Under the machine's load the one full run was stopped at 1019 ok, 10
failed. All 10 were fixed and passed on rerun; 3 of status1's health_table tests never
finished.

Commits on smalls1: 7 d1371f18 and 583ffd8c; 2/9 e91da238 and 66a1b622; 1 fd7b6f6e; 8
321b7a2c; 4 feea6753; 3 4e33d3e0; 5 6d4ce42e; 10 206d6310; changelog deba9d7f.

Causes, test, cells wrong with the repair out:
- 7: document.rs:1681 always added "Fix it". sketch_motion_advice: 8 of 12. Its inspect
  raised settle_cost (3705 against 3683), now lazy.
- 8: sketch.rs:385 named only a Distance's point. Same test: 6 of 18.
- 2/9: advice made at repair.rs:27-32, offered for every plane and sketch. 215 of 264.
- 1: picking.rs:44 acted on a selected part. 12 of 16.
- 4: show_number (fields.rs:6, three decimals) is now field_number at 47 field sites (43
  called show_number, 4 cylinder_coordinate). 565 of 988.
- 3a: fixed sentence at refresh.rs:707. 3b: words.rs:8.
- 5: combination_notice of the root row. 10a: sketch_tools.rs:465. 10c: features.rs:288.
- 3a, 3b, 5, 10a and 10c each fail with the repair out (one run).

Not built:
- 6: the placement is on purpose (feature_seed, patterns.rs:318; N-050). At the end
  Mirror 2 would repeat Circular Pattern 1's 12 holes.
- 11: not reproduced on this branch or the by-hand-12 build. One Undo each, by field and
  by label double-click.
- 10b: stays in relations.rs:262/519/561/630.
- 3c: a flat-face click is stored unrounded, a round face to 1e-6. volumes.txt
  unaffected; tests and demos not counted.

Changed expectations:
- v0.8.sh:597 drops " Fix it to hold it."; :636 "1 path" becomes "1 centreline".
- v034-cylinder-hole.py:157 "Angle 0° along local −Z" becomes "from 0°, which is along
  local −Z".
- patterns tests: field "57.296" becomes "57.29578".
- Four tests now press Return after Fillet; the dead-worker test picks an edge.
- The 2 repair tests now check that no repair is offered.

Hidden window:
- 1: "Chamfer: click the edges. Return takes every edge of Box 1"; Escape "Chamfer
  cancelled"; Return "Created Chamfer 1", 23826 mm3.
- 2: "The cut removes the entire base body. Type a smaller diameter"; "...A 15 mm chamfer
  needs 15 mm. Type a smaller size"; Plane 1 and Sketch 1 have no repair and no button.
- 3: Hole 2: "Angle 180° from 0°, which is along local −Z of the face's maker". Picked
  line now empty.
- 5: Part 1: no count.

Suites:
- model and engine: 1021 passed, 1 failed (settle_cost), repaired and passing.
- volumes: 39 compared, all as recorded.
- demos v0.4, 7, 8, 11, 14, 16, 17, 19, 20, 21, 22, 24, 26, 27, 28, 30, 31, 32, 33, 34:
  20 passed. v0.22 failed first and passed after 66a1b622.

Left: the whole app crate on 66a1b622, and a review.

Logs are in `smalls1/` in the scratchpad (repairs-out.log, t8-out.log, app-all.log,
rerun*.log, model-engine.log, volumes.log, demos1.log, demos2.log, fix22b.log, wd-*.log,
w11*.log).

## The architect's reading (02:45 by the clock)

- An honest No: nine items built with a failing table each, two reported and not built
  with reasons I accept on their face (item 6: the Mirror's place under its seed is on
  purpose, N-050, and at the end it would repeat the pattern's twelve holes; item 11:
  not reproduced), and what is owed is one whole pass of the app's crate on the final
  head, which the machine's load (about 36 on 18 cores) did not give it, and a review.
- **The seam.** I read the engine's part of the change: `BuildErrorKind` gains
  `SplitPick` and `EmptyResult` (each was `General` and keeps `General`'s retry in
  `exact.rs`), and `BuildError` answers `is_lost_reference()` and `is_size()` by
  matches with no catch-all, with `one_of_each_kind()` for the tables. That is the rule
  of item 2 as asked (the kind of a failure is a value where the advice is made, not
  words searched in a sentence), and it is the engine's to say. Accepted.
- **In `status1`'s files**: `refresh.rs` (the panel's fields and the Use Pick button's
  condition) and `replies.rs` (one field): lines of fields, named. A trial merge of
  `smalls1` with `status1`'s present head (`ce31ef25`) is clean in text; whether
  `status1`'s later code matches on the kinds without a catch-all is known when it
  builds merged. With `main` it conflicts in the changelog only.
- **What the review must settle** beyond the tables: the ten tests that failed in the
  one whole run were "fixed": which were expectations that the rules change (Fillet
  with a part selected now waits) and which were faults, and did the dead-worker test
  keep its meaning; the three `health_table` tests that never finished (load, or a
  wait that this branch broke?); a field that now shows six decimals: is an edit made
  when a designer tabs through it without typing; item 3c stays (a click's six decimals
  still show: the rule shows what is stored; rounding the store is not built).
- **Order from here**: a fresh reviewer (review AJ) reads the branch at `66a1b622` now,
  in the place the engineer freed, and makes the whole run of the app's crate that the
  engineer could not. When `status1`'s repair is reviewed and merged, `smalls1` merges
  `main`, its engineer runs the app's crate on that head, and the reviewer reads that
  delta.
