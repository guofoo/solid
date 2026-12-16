# dimvalue1, stage 2 (the eight laws of N-357, under N-381 and N-385): hand-back of the Opus engineer, 2026-12-15, 16:31

Kept as it came.

---

dimvalue1, stage 2: finished under N-385. The eight laws are built and every run you listed is green at my final head, but main has moved again since my merge (details below). No step fell under N-385's stop rule. After your N-385 ruling the whole demo set passes.

**Head and commits**
- Branch `dimvalue1`, head `f375fd35`. The tree is clean.
- Commits since main:
  - `02b17231`: the table, red on main
  - `9402e13a`: merge of main (N-381)
  - `525086f1`: the eight laws
  - `bda11048`: demos, N-381's text
  - `08db03e6`: v0.30:372
  - `12c6fd77`: merge of main at `6c0bf2b6`. The only conflict was CHANGELOG.md, two pieces in the same place; both kept, loftnames1's first.
  - `fb0e9328`: v0.22:193 and v0.30:271 (N-385)
  - `f375fd35`: changelog line for the first Escape
- No change of mine touches the model, the engine, `vendor/` or `edit_gate.rs`. The crates changed only through main's merge.
- Main moved again after my merge, to `d8f046ee` (N-388, slotcorners1 merged: 64 files, 10,079 insertions, including app/src/tests/sources.rs and app/src/fields/tests/size/*). `git merge-tree` shows no conflict. I did not merge it, because every run below would have to be repeated on the new tree. Say if you want it merged and run again.

**Point names after merging N-384:** I read my sentences again on the merged tree with hidden windows. They take every name from the program's own functions (`shown_constraint_label`, `sketch_constraint_name`, `constraint_label`), so they follow the merged tree. For example:
- "Distance Point 1 to Line 2 = 30 mm. Type its value…"
- "Radius Point 13 to Line 5 = 20 mm…" (the table's across-a-centreline cell)

**Demos diff against main, line by line, with each line's law**

| File:line | Old text | New text | Law |
| --- | --- | --- | --- |
| v0.5:466 | "Dimension added. Sketch 1 has 1 degree of freedom left. Point 3 can still move" | "Length 1 = 60 mm. Type its value and press Return, or Escape to keep 60. Sketch 1 has 1 degree of freedom left. Point 3 can still move" | 1 |
| v0.5:472 | "Dimension added. Sketch 1 is fully constrained" | "Length 2 = 40 mm. Type its value and press Return, or Escape to keep 40. Sketch 1 is fully constrained" | 1 |
| v0.5:502 | "Dimension added. Sketch 1 has 1 degree of freedom left. Point 6 can still move" | "Distance Point 6 to Line 4 = 15 mm. … keep 15. Sketch 1 has 1 degree of freedom left. Point 6 can still move" | 1 |
| v0.5:507 | "Dimension added. Sketch 1 is fully constrained" | "Distance Point 6 to Line 1 = 15 mm. … keep 15. Sketch 1 is fully constrained" | 1 |
| v0.8:531 | "Dimension added. …" | "Length 1 = 40 mm. Type its value and press Return, or Escape to keep 40." + the old freedoms text | 1 |
| v0.8:537 | "Dimension added. …" | "Distance Point 1 to Line 2 = 60 mm. … keep 60." + the old freedoms text | 1 |
| v0.8:543 | "Dimension added. …" | "Radius 3 = 3 mm. … keep 3." + the old freedoms text | 1 |
| v0.8:550 | "Dimension added. …" | "Distance 1 = 20 mm. … keep 20." + the old freedoms text | 1 |
| v0.8:555 | "Dimension added. …" | "Distance Point 17 to Line 4 = 20 mm. … keep 20." + the old freedoms text | 1 |
| v0.8:560 | "Dimension added. …" | "Distance Point 17 to Line 1 = 20 mm. … keep 20." + the old freedoms text | 1 |
| v0.10:537 | "Dimension added. Sketch 2 is fully constrained" | "Length 1 = 20 mm. Type its value and press Return, or Escape to keep 20. Sketch 2 is fully constrained" | 1 |
| v0.12:344, 348, 368 | "Dimension added" | "Type its value and press Return" | 1 |
| v0.22:193 | 'Added D' | 'Type its value and press Return' | 1 |
| v0.30:182 | 'Dimension added' | 'Type its value and press Return' | 1 |
| v0.30:271 | 'Dimension cancelled' | 'Distance 1 kept at' | 4 |
| v0.30:372 | 'Added Distance Point' | 'Distance Point 1 to Line 2 = 30 mm. Type its value' | 1 |
| v0.31:179 | 'Dimension added' | 'Type its value and press Return' | 1 |

- v0.30:376 ('Added Distance Origin') is unchanged: it is a reference dimension, which asks nothing.
- v0.31:179 is in a helper the script never calls.
- No line failed for law 7.
- No step, click, key or wait was changed anywhere.

**Red count on main with the final table**
- How: in my worktree, with nothing else running, I checked out main's versions of the ten app files this branch changes. I kept the table, added its module line, and added a stub `ask()` returning None (main has no ask). Script: /private/tmp/claude-501/s/283008210176/scratchpad/dimvalue1/stage2/mainred.sh. Afterwards the files were restored with `git checkout HEAD -- app` and the tree was clean.
- Run 15:24:46–15:27:11: 3 passed, 24 failed, 114.44 s.
- 981 of 1,380 cells red:
  - 63 red for each of None, Tab, Escape, EscapeTwice, ClickEmpty, ClickNextLine, ClickTyped, SizeReturn, SizeAfterDigits, SaveTyped and SaveUntyped;
  - 72 red for each of Digits, DigitsReturn, Return and DigitsBeforeFrame.
- Gate orders on main: (b), (c) and the canvas test fail. (a) passes, as it must, since main has no ask to open.

**The take-outs**
- Each piece was taken out alone, the table was run, and the tree was restored. Run 15:27:39 to about 15:49. No build failed, and no cell failed by a panic ("the cell failed" count 0).
- Script: /private/tmp/claude-501/s/283008210176/scratchpad/dimvalue1/stage2/takeouts.py. Logs: takeout-*.log in the same folder.
- In the table below, "red cells" counts only the tests that failed, because a passing test does not print its CELLS line.

| Take-out | Red cells | Result | A cell's content fault |
| --- | --- | --- | --- |
| law1-placements | 945 | 4 passed, 23 failed, 150.15 s | "the focus at the placement is with view"; the bar says "Dimension added. …", not "Radius Point 13 to Line 5 = 20 mm. Type its value…" |
| law1-sentence | 945 | 4 passed, 23 failed, 142.78 s | the same bar fault |
| law2-held-keys | 63 (DigitsBeforeFrame) | 5 passed, 22 failed, 128.92 s | "saved Some(1.0), not 12" |
| law2-size | 126 (SizeReturn, SizeAfterDigits) | 6 passed, 21 failed, 116.20 s | "saved Some(20.0), not 12"; "Click the first point before entering a size" |
| law3-tab | 63 | 6 passed, 21 failed, 106.74 s | "the focus is with another widget" |
| law3-text-stays | 42 | 6 passed, 21 failed, 93.65 s | "not reached, Value shows Some("20"), not the typed 12" |
| law3-stays-words | 126 | 6 passed, 21 failed, 94.56 s | the bar says "Refused: the constraints cannot all hold…", not "… stays …" |
| law4-escape (field and canvas Escape) | 93 | 5 passed, 22 failed, 95.32 s | "the first Escape says "Edit cancelled", not "Radius Point 13 to Line 5 kept at 20 mm"" |
| law5-said-first | 63 (ClickTyped) | 6 passed, 21 failed, 80.24 s | the bar says "No outline selected", not "… = 12" first |
| law7-reference | 36 (Reference × Digits, DigitsReturn, Return, DigitsBeforeFrame) | 18 passed, 9 failed, 74.36 s | "DigitsReturn after a reference says "A line outline needs at least three corners"" |
| law8-one-function | 6 (Gap by picks, Unreachable) | 26 passed, 1 failed, 74.66 s | "saved Some(12.0), not the placed 0"; the bar says "Angle 1 = 12°", not "Angle 1 stays 0°" |

Law 8's take-out fails only in the Unreachable state of Gap by picks. In Free and Last, the wrong kind (an angle) passes the table's checks. That is a weak spot in the table: it does not check the kind of a gap made by picks directly.

**Runs**
All with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release and offline, run as background tasks and waited for.

| Run | Command | Result |
| --- | --- | --- |
| Build of the merged tree | `cargo build --release --offline -p solid -p solid-remote-client` | finished in 29.67 s. Its only warnings are the platform's `makepad_os` cfg in `app_main!`. |
| The table and the sources guard, merged tree | `cargo test --release --offline -p solid -- dimensions::ask_table:: tests::sources::` | 39 passed, 0 failed, 0 ignored, 168.67 s (15:20:39–15:23:59) |
| Modules (15:49:29–16:12:11) | `cargo test --release --offline -p solid -- dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: edit_gate:: bar_answers:: bar_fit:: bar_history:: finish::reach_table::` | 510 passed, 0 failed, 0 ignored, 1354.49 s |
| Source guards | `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 38 passed, 0 failed, 0 ignored, 74.40 s |
| Volumes (16:13:28–16:15:49) | `tools/gate/volumes.sh` | "39 bodies compared, 0 not compared, all as recorded", 290.1 s of CPU |
| Demos (16:15:49–16:30:01) | `tools/gate/demos.sh` | "demos: 34 passed, 0 did not" |

- The module run covers the table (1,380 cells), the three gate orders and the canvas test.
- Between the guard run and the end I committed only the changelog line (`f375fd35`); no code changed.

**Hidden windows on the merged tree**
- All of these ended with `quit` and were seen gone; results are in /private/tmp/claude-501/s/283008210176/scratchpad/dimvalue1/stage2/hw-results.txt.
- By hand: a line of 10 set to 12 by three clicks and the keys 1, 2, Return; the file saved length 12.
- Each law in a plain sketch: the same results as before, and the not-reached case says "Length 1 stays 12 mm. Related constraints: Horizontal: Line 1. …" with "0" selected.
- Each law in a sketch on a face: the same results; the reference's digits and Return say "Distance Point 1 to Line 2 is a reference dimension: it measures the part…".
- DistanceToRound: it asks, and 12 is saved as distance_to_round 12.
- Lost digits: 13 of 13 runs saved 12.
- Pictures, all in /private/tmp/claude-501/s/283008210176/scratchpad/dimvalue1/stage2/: ask-open-top.png, ask-open-face.png, ask-refused-top.png, ask-refused-face.png, reference-face.png, ask-round-edge.png.

**Not run**
- The app's whole crate (not mine).
- Any run on main as it stands now (`d8f046ee`), since I did not merge it.

The tree is clean, every hidden window was ended with `quit` and seen gone (pgrep finds no solid from trialC), and nothing of mine is running.
