# loftnames1, round 5: the hand-back (the same Opus engineer; 2026-12-14 22:47 to 2026-12-15 about 01:20)

The engineer's last message, as received. It worked on the trial, `trial/loftnames1-port`
in `.worktrees/new/trialA`, which is the branch that merges (decision N-359).

## loftnames1 round 5: report

The repair is in, and every requested run passed. The head is **1643f267** on `trial/loftnames1-port` in `/Users/edwardtan/git/solid-new/.worktrees/new/trialA`, two commits on 7cae589f. main is not merged in, `.worktrees/reviewB` is untouched, and nothing under `vendor/` changed. A put-back of the repair alone brings back the same 260 failing cells as the red run, line for line, and the toggle test fails again. The Hole's own sentences give impossible numbers on a grid; they are in "Still open" for `copysay1`, not repaired.

**Commits**
- c624761c: the repair, plus the table grown in `crates/model/tests/gridwords.rs`.
- 1643f267: the changelog, my piece under v0.34.6 only.

### Words before and after (N-359)
Setup: a 2×2 grid, Chamfer 1 on the copy in row 2, column 2, then Second direction turned off.
- **Before:** "Chamfer 1: Loft 1, copy 202 of Linear Pattern 1 edge (section cap / Line 2) is gone. The saved pick needs a replacement."
- **After:** "Chamfer 1: Loft 1, the copy in row 2, column 2 of Linear Pattern 1 edge (section cap / Line 2) is gone. The saved pick needs a replacement."
- The first row is unchanged: "copy 2 of Linear Pattern 1" with one direction, "the copy in row 1, column 2" with two.
- Circular Pattern, Mirror and Hole keep their words. For example, a Circular Pattern copy at slot 201 is still "copy 202 of Circular Pattern 1", now pinned by a test in `crates/engine/tests/finish.rs`.

### The repair
- `RepeatName` gains `linear: bool`, true for a Linear Pattern of one direction or two. It is set from:
  - the model: `Document::repeat_name` and `tag_for`, through a new `Kind::linear_pattern()` in `crates/model/src/document/patterns.rs`;
  - the engine: `NodeTag.linear` in `names.rs`, read in `exact.rs`.
- `copy_label` in `crates/engine/src/pick_words.rs` now reads `else if grid || (linear && row > 0) {`, so a slot past row 1 is always said by row and column.
- The stride is still read only by `grid_place` and `grid_slot`.

### The table (gridwords.rs)
- **Lists:** 8 arrangements × each copy and its edits × 5 picks × 2 readings (notice, Properties) × 2 (as edited, read back) = **3340 cells**. The test states its size (`EDITED_CELLS`).
- **Edits:**
  - one direction (count 3): turn on Y 2, Columns 2, Columns 4, Rename;
  - 2×2: Off, OffOn, Columns 3, Rows 3, Rename;
  - 2×3: Off, OffOn, Rows 2, Columns 3, Rows 4, Rename;
  - 3×2: Off, OffOn, Columns 2, Columns 4, Rows 3, Rename;
  - circular (3 copies at 90°): Columns 2, Columns 4, Rename;
  - mirror: Rename;
  - pattern of a pattern: turn the inner pattern's second direction on, Columns 3, Rename;
  - mirror of a grid: Off, OffOn, Columns 3, Rows 3, Rename.
- Words are checked against hand-written strings, never `grid_place` or the function under test. Where the copy is still there, the finish must still build.
- Review BE's `toggle.rs` is in as `a_removed_grid_row_is_not_copy_202`. The first table (555 cells) is unchanged.

**Red, before the repair:** 260 of 3340 cells failed, all on the Off edit.
- Readings: 130 notice and 130 Properties (65 of each as edited, 65 of each read back).
- Arrangements: 2×2 (40), 2×3 (80), 3×2 (60), mirror of a grid (80).
- Words seen: "copy 201" ×100, "copy 202" ×100, "copy 203" ×20, "copy 401" ×20, "copy 402" ×20 (all "of Linear Pattern 1").
- Example: `a grid of 2 by 2, column 1 row 2, the top of an Extrude's copy, Off, notice: "Hole 1: Hole 1: the end of Extrude 1, copy 201 of Linear Pattern 1 is gone…", typed "the end of Extrude 1, the copy in row 2, column 1 of Linear Pattern 1" is gone`.
- The toggle test also failed: row 2 said "copy 201" and "copy 202".

**Repair taken out alone** (private copy, `|| (linear && row > 0)` disabled): 2 passed, 2 failed, 505.18 s.
- `a_copy_is_called_by_its_own_place_after_its_pattern_is_edited`: 260 of 3340 cells, identical to the red list.
- `a_removed_grid_row_is_not_copy_202`: bad ordinals [(2, 1), (2, 2)].

**With the repair:** gridwords 4 passed, 0 faults in both tables.

### The Hole's own sentences on a grid (measured only)
A probe in the private copy, using the engine's `left_out` reasons:
- **A copy too close to another:**
  - 2×2 with columns 0.0001 apart: slot 1 says "is 0.0001 mm from copy 1"; slot 201 says "is 0.0001 mm from **copy 201**, closer than two bores can be told apart: it is left out". The copy meant is the one in row 2, column 1.
  - 3×3: "from copy 201" and "from **copy 401**".
  - Holes on 2 sketch points, gridded: "from point 1 of **copy 201**" and "from point 2 of **copy 201**".
- **A copy off the part** (row 2, 2×2 and 3×2): "lands off the part and removes nothing: check the pattern's spacing, count or plane". It has no number. The window's own lead-in is "The copy in row R, column C,", read from `app/src/patterns.rs`, not seen in a window.
- **"Hole copy {i+1}"** is a sequential index (1..n), so not an impossible number. It appears only in a Coincides reason, which the window replaces with its own name when the copy lands on its own row's cut. My probe did not trigger it.
- **`copy_misses`** is reached only for an explicit array with no feature tag, not from a grid row.

The impossible numbers are in the changelog's "Still open" (Loft and Sweep names), for `copysay1`.

### Changelog (v0.34.6, my piece only)
- A new bullet: a copy in a row that is taken away keeps its place in its words. It gives the 2×2 example, says the same holds after Undo, Redo and reopen, and that it was "copy 202" before.
- The "Still open" entry on the Hole's too-close sentence, above.

### Hidden windows (trialA release build)
**Reviewer's sequence:** review BE's `gridPick-part.solid` copied into my report folder; Chamfer 1 selected, Second direction off, Undo, Redo, Save, reopen, Save again. The status bar and Properties gave:
- toggle: "The pattern now has one direction. Chamfer 1 failed. Chamfer 1: Loft 1, the copy in row 2, column 2 of Linear Pattern 1 edge (section cap / Line 2) is gone. The saved pick needs a replacement. Showing Linear Pattern 1";
- Properties: "1 edge picked: Loft 1, the copy in row 2, column 2 of Linear Pattern 1 edge (section cap / Line 2). How far Chamfer 1 runs on…";
- Undo: "1 edge picked: … the copy in row 2, column 2 …", volume 7995 mm3;
- Redo and reopen: the same row and column words;
- the saved file: pattern `linear` count 2, and the pick's description "Loft 1, the copy in row 2, column 2 of Linear Pattern 1 edge (section cap / Line 2)";
- second Save identical bytes: True (3045 = 3045).

**Nested case:** a Mirror of a 2×2 grid, written by a probe; same sequence.
- All words: "Loft 1, the copy in row 2, column 2 of Linear Pattern 1, the copy of Mirror 1 edge (section cap / Line 2) is gone…", through toggle, Undo, Redo, reopen and the saved pick.
- Second Save identical bytes: True (3431 = 3431).

No "copy 20x" or "copy 40x" appears anywhere in the window output. All four windows (pids 41329, 41668, 41776, 42158) were quit through solid-remote, exited 0, and pgrep showed them gone.

### Runs (on 1643f267 unless noted; `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline)

| Run | Passed | Failed | Ignored | Time |
| --- | --- | --- | --- | --- |
| `cargo build --release --offline -p solid -p solid-remote-client` | OK | – | – | 1 s (already built from the code commit; the changelog commit changes no code); 3 `makepad_os` cfg warnings from the port, already there |
| `cargo test --release --offline -p solid-engine --no-fail-fast` | 464 (44 binaries) | 0 | 0 | 375 s |
| `cargo test --release --offline -p solid-model --no-fail-fast` | 907 (99 binaries) | 0 | 4 | 4957 s |
| the guards: `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 34 | 0 | 0 | 114 s |
| `tools/gate/volumes.sh` | 39 bodies, all as recorded | – | – | 185 s, 297.3 s CPU |
| `tools/gate/demos.sh` | 34 | 0 did not | – | 993 s |

- The 4 ignored in the model crate are measurements: `measure_the_designers_new_features`, `measure_the_knobs_reversed_hole_to_next`, `where_the_time_goes`, `five_thousand_mapped_gauges`.
- The named tests come from the model run: gridwords 4 (506.84 s), loftcopies 3 (101.04 s), loftsides 4 (5.60 s), loftnames 4 (0.98 s), refsay 1 (32.67 s), refgone 32 (354.36 s), finish_ties 6 (4.07 s). All passed.
- Earlier, before the changelog commit (same code):
  - green gridwords: 4 passed, 518.63 s;
  - red: 555.75 s;
  - put-back: 505.18 s test time, 650 s wall.

**Not run:** the app's whole crate and the facade, as the message said.

### State
- The tree is clean at 1643f267.
- No process of mine is running and my monitors have ended.
- What is still running belongs to other agents: `solid` 53890 (`samples/plate.solid`), `solid` 14765 (trialB's demo run), and a whole-crate cargo run in trialC.

Everything is in `/private/tmp/claude-501/s/283008210176/scratchpad/loftnames/`:
- faults: `red5b-faults.txt`, `putback5-faults.txt`;
- logs: `putback5.log`, `probes5.log`, `engine5.log`, `model5.log`, `guards5.log`, `volumes5.log`, `demos5.log`, `build5.log`;
- probe sources: `holegrid_probe.rs`, `nestfile_probe.rs`;
- windows: `win5/switch5.out`, `win5/switch5.py`, and per-window folders with each step's ui text and frame.

The private copy is `probe5/tree`, with its own target folder.
