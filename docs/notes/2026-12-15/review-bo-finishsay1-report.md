# Review BO of finishsay1 (Sketch on Face's answers, closings through hidden parts, how a number is shown), by a fresh Opus reviewer, 2026-12-15, 18:58 to 20:55

The reviewer's last message, kept as it came (it could not write a report file). Its
records are in `/private/tmp/claude-501/s/283008210176/scratchpad/reviewBO/`. Ruled in
decision N-396.

---

Not clean by N-101. The class is a wrong number: roundoff is shown as a number (law N). There is also a second held finding, a false sentence (two of law F's new directions do not lead where they say).

Review BO of `finishsay1` at `8cc4df73`, by an Opus reviewer who wrote none of it, 2026-12-15. Worktree `/Users/edwardtan/git/solid-new/.worktrees/new/port1`. Evidence is in `/private/tmp/claude-501/s/283008210176/scratchpad/reviewBO/`. The harness refused to let me write `report.md` there ("Subagents should return findings as text"), so this hand-back is the whole report. Please save it under docs/notes.

I read every text whole, from the remote client's `ui find json=1` nodes, through my driver `r.py`. I never used the compact tree. Every field I typed in was read back whole before Return.

## Findings

### Finding 1 (held): an attached sketch's placement fields show roundoff — a wrong number
**Cause.** `fields::shown::placement` writes X, Y, Z and the rotations with `field_number`, which now prints every digit. `refresh_face_placement` sends it the live, computed frame of a sketch or plane attached to a face, a value no one typed. On `main`, `field_number` stopped at 6 decimals.

**Why the table misses it.** The fields table's "a placement" cell feeds `placement()` a value directly, so it never reaches a computed frame.

**Comparison.** I built `main` myself (`git archive b5378aff`, own target, 275 s) and opened the same documents hidden on both builds. Each row was clicked and its fields read whole:

| Document (a copy) | Row | `main` | `finishsay1` |
|---|---|---|---|
| `samples/bracket.solid` (the README's first part) | Sketch 2 | Y `10` | Y `9.999999999999972` |
| `crates/model/tests/digits/knob.solid` | D sketch | Y `0` | Y `-0.000000000000014210854715202004` |
| my turned box (`w1/turned-sketches.solid`) | Sketch 1 | X `10.34909`, Y `3.458193`, Z `3.009075`, Rot Z `30` | X `10.349090124881767`, Y `3.4581932003264897`, Z `3.0090751157602416`, Rot Z `29.999999999999996` |
| same document | Sketch 2, on a face of copy 3 of a Linear Pattern | X `24.846916`, Rot X `46.240038`, Rot Z `0` | X `24.84691594035835`, Rot X `46.240038195891856` |

In the live session before Save, Sketch 2's Rot Z read `0.000000000000007919980623819049` while the file held `0.0`. That breaks law N(b): a true small value must show 0.

The live fields also differ from the stored digits. Stored X is `10.349090124881775`, the field shows `…767`. So the field shows a computed frame, not the file.

**Steps.**
1. Open a copy of `app/src/finish/reach_parts/box.solid` hidden and select Box 1.
2. Type Rotation X `37`, Return. Type Rotation Z `30`, Return. Press Fit.
3. Click the large face at (630, 420) and press Sketch on Face.
4. Press Rectangle and click (600, 400), then (700, 480). Press Finish Sketch.
5. Select the Sketch 1 row and read the six fields.

**Related.** The same writer shows app-computed part placements unrounded. A new Cylinder placed beside the others reads X `81.34118002017188` on the branch and `81.34118` on `main`.

### Finding 2 (for your ruling, same root): typed units and expressions show the conversion's roundoff
I typed each in Box 1's field and pressed Return:

| Typed | `main` field and receipt | `finishsay1` field and receipt |
|---|---|---|
| `0.3in` in Width | `7.62`, "Width 7.62 mm" | `7.619999999999999`, "Width 7.619999999999999 mm" |
| `0.1+0.2` in Height | `0.3`, "Height 0.3 mm" | `0.30000000000000004`, "Height 0.30000000000000004 mm" |
| `0.7 in` in Depth | `17.78`, "Depth 17.78 mm" | `17.779999999999998`, "Depth 17.779999999999998 mm" |

- The saved file is identical on both builds, so nothing untrue is stored.
- This is N-387(a) as worded, and the engineer's table expects `0.30000000000000004`.
- But a person now sees roundoff they never typed. Whether that is wanted is for the architect.

### Finding 3 (held): two of law F's new directions, followed exactly, end the tool — a false sentence
**Rolled back.** On `a-done`, Roll Back above Fillet 1, then Sketch on Face and the Fillet 1 row (either route).
- The bar reads "Fillet 1 is rolled back. Roll forward, then click a flat face."
- Press Roll Forward: "Rolled forward to the whole part. Sketch on Face cancelled".
- Top view, click the top: "Selected the top of Extrude 1". No sketch opens.

**Hidden.** With Part 1 hidden, the bar reads "Part 1 is hidden. Show Part 1, then click a flat face."
- Tick Part 1's box: "Shown Part 1. Sketch on Face cancelled".
- A flat-face click then only selects.

Both routes do this. The window does say "cancelled", and nothing is lost. But the direction is the branch's own, and `main` gave none there.

### Listed, not held
- **Face30 (a plane whose reference is gone).** Both routes say "Wait for the plane, or repair its face with Use Pick. Plane 1 failed. Plane 1: the side of Extrude 1 along Curve 999 is gone. Pick a flat face". Nothing is being waited for. `main` says the same and the table expects it, but law F names "plane reference gone" as an obstacle of its own.
- **A closing cut at 483.** P6U at 483 with Fillet in hand, Part 1 renamed to 56 characters, both parts hidden. The bar ended "…There is more: leave the tool, show The housing that holds the long bearing on the left side and Part 2, then select their marked…". It was cut by `cap_status` (N-283) and "rows in the tree" was lost. A 72-character name at 483 with one hidden part was whole.
- **Hiding can drop a notice (same on `main`, built and compared).** Steps: P6U, pattern notice on the bar, tick Part 1's box. Both builds read "Hidden Part 1. Union 1: The bodies do not touch". The tree mark "(2 of 6 cut)" goes too, and there is no closing. After that, selecting Union 1 differed: `main` brought the pattern notice back after "Nothing selected."; the branch gave "Selected Union 1. The bodies do not touch". It depends on timing. This is for `lateanswer1`.
- **Less specific words on a fresh window.** Exact0T and Exact3T, tool first, read "That face of Cone 1 / Cylinder 1 is curved…" until the exact name arrives. True, but not "The wall of…".
- **A stale "building" readout.** Box 1's Properties once showed it in a live session while the app was idle. It did not come back after reopening, on either build.

## Law N: what holds
- **Turned parts.** Measure read "0 mm. Face angle 90°" and "Planes parallel, 62.294 mm apart". The pattern centre read `(90.346, 0, 0)`.
- **Hole on a turned cylinder's wall.** From end `17.661683`, Angle `228.82943`, "Angle 228.82943° from 0°…". A Circular Pattern read "Angle 12.3456789 degrees. 7 of 7 holes cut".
- **The line (Box Height).**

  | Height | Read |
  |---|---|
  | 0.0004 | "about 12.346 x 0.0004 x 40", mass "about 0.000198 g" |
  | 0.0005 | "0.001" |
  | 0.0000015 | "0.000002", mass "about 0 g" |
  | 0.000001 | "about 12.346 x 0 x 40 … volume unavailable" (`show_within` on an approximate body, same as `main`; listed) |

  I saw no "-0", exponent or "−" before a digit anywhere outside Finding 1.
- **The sweep.** 18 documents: every row, 56 view clicks and 8 Measure pairs each. Flagged nothing: the four STEP fixtures, flange, plate, handle-and-funnel, exchange-coupon, history-plate, v034-shaft, v034-sheave and mirror-touch. Only bracket and knob were flagged, both Finding 1.
- **Stored fields by hand, all whole** in the field, the receipt and Properties:
  - Box Width 12.3456789 and Height 0.000001
  - Extrude Depth 12.3456789 and Draft 0.000001
  - Fillet Radius 0.1234567
  - Chamfer Size 0.3456789
  - Linear Pattern Spacing 12.3456789 and 0.000001 (Properties)
  - Circular Pattern Angle 12.3456789
  - Plane Distance 12.3456789 and 0.000001
  - Position X 12.3456789
  - Density 12.3456789 and 0.000001
  - Shell Thickness 0.000001 and 2.3456789
  - Hole Diameter 3.3456789 and Depth 4.123456789
  - Section Offset 1.23456789 and 0.000001
- **Code.**
  - `computed_component` and `computed_pair` are gone.
  - Outside tests, nothing in `app/` writes `{:e}`.
  - The engine diff is only `face_plane.rs` (`midway`, with a test). `drill_measure` is untouched.
  - The 2026-12-02 test is at `measurement/tests.rs:121`, and the `measurement/` diff is empty.
  - Computed values sent through `field_number`: `shown::placement` (Finding 1) and `radial_hole(guide.measured)` at `refresh.rs:943` and `1195`. The radial-hole fields read 6 decimals on my windows.
  - Stored values sent through `show_number`: none new. `dimensions.rs:666-667` and `patterns.rs:870` are as on `main`.
- **4b: Return and Tab on an untouched field.** I typed sketch rectangle Width `4.12345678`: the field shows `4.123457`, the file stores 4.12345678. Return on the untouched field, then Tab ×4, Finish and Save: the file is byte-identical (`cmp`). `commit_field` only applies text that changed. The drag route was not run.

## Law F: replays and take-out
- **Replays.** I replayed 58 of the 61 cases from `faces.tsv` on hidden windows by their own routes. The expected words are hand-written (`replayF.py`). The 3 rebuild cases were not replayed.
  - 53 were as ruled the first time.
  - 3 had clicked before the import was drawn; replayed afterwards, all imported cases were as ruled.
  - 2 are the less specific words listed above.
  - Records: `replayF-all.txt` and `replayF-rest.txt` (the last 12 cases, 12 of 12).
- **Take-out.** I made `Obstacle::words` return `main`'s "To sketch on a face, pick a flat face of a part of its own" (`outF.diff`), then ran `-- bar_answers::support::`: 3 passed, 4 failed, 0 ignored, 76 s.
  - `supports_on_both_routes`: "support 58 cells, 38 faults", e.g. "cylinder tool-first=true: got "To sketch on a face, pick a flat face of a part of its own", expected "The wall of Cylinder 1 is curved. …""
  - `several_rows_do_not_identify_one_face`
  - `rebuilding_on_both_routes`
  - `a_click_before_replacement_with_no_selected_body_asks_to_wait`

  All fail on content. Restored with `git apply -R`; the tree was clean.
- **Law N floor take-out** (`outFloor.diff`). I deleted the `SMALLEST_LENGTH` line of `show_number` and ran `-- fields::tests::`: 43 passed, 2 failed, 0 ignored, 132 s.
  - `numbers_show_without_trailing_zeros`: left "0.000001", right "0".
  - `the_centred_hole_…`: `[("X","0"),("Y","-0")]`.

  Restored, clean, and rebuilt (7 s).
- **Steps to the side.**
  - Rolled back and hidden, and unbuilt and hidden: both say the hidden part first ("Part 1 is hidden. Show Part 1, then click a flat face.", "Part 2 is hidden. …"), the obstacle the pick met.
  - A press after a curved-face or edge selection says the reason and keeps the tool; a flat face then opens the sketch.
  - The "wait" sentences are true except Face30 (listed).

## Law H
I followed 27 closings by hand (`hfollow.txt`, `hfollow2.txt`). Cases: P6U, P12 and P12U at 483, 600, 760, 1000 and 1320; one or two hidden parts; starting empty, on the pattern, on the Union, or with Fillet in hand; names of 56 and 72 characters. Directions were done exactly: a real click on the check box, Escape for "leave the tool", the named row, and Properties.

- Every closing reached every notice it left out. Each part is named once, and none leads in a circle; the visible ending alternates between two rows, both read, as on `main`.
- Examples:
  - "Hidden Part 2. There is more: show Part 1 and Part 2, then select their marked rows in the tree"
  - "… There is more: leave the tool, show Part 1, then select the marked rows in the tree"
  - "Selected Linear Pattern 1. Read the notice in Properties. Show Part 2, then select Union 1 in the tree"
- The two listed items are above (the cut at 483 and the notice dropped on hide).

## The late answer
- **The stack, at 760.** I opened a copy of `docs/notes/2026-12-14/review-bj-evidence/stack.solid.unchecked`, selected Box 1's edge and pressed Chamfer, which made Chamfer 1 at once. With no click, the bar read "Created Chamfer 1. The run round the edges tangent to the pick is not known on an approximate body. Fillet 2 failed. The edge is no longer at the stored point. Pick it again. Showing Box 2. Fillet 3 failed. … Showing Box 3. Fillet 4 failed. … Showing Box 4". All three endings came with no click.
- **The changelog's "Still open" Chamfer sentence: not verified on a window.** Its document (`changed.solid`) is gone. My stand-in (an early click on a failed Fillet row) never showed "Checking…". By code (`gesture_status`, `with_row`) the sentence is consistent.

## Small sentences, merge, tables
- **Loft with no section.** Branch: "Pick the first closed sketch section for Loft." (`main`: "Pick another closed sketch section for Loft.")
- **Plane on the top and front of a Box.** "The two plane faces are not parallel."
- **Linear Pattern spacing.** Whole, as above.
- **The merge.**
  - `sources.rs`: every line of `main` is present. `CALLERS` went from 22 to 23 because `main` added a caller.
  - `CHANGELOG.md`: `main`'s 3 "Still open" hidden-row lines are gone, repaired by law H. The branch's Corners lines are gone because `main` removed them.
  - No row was dropped, and `git diff main -- demos` is empty.
- **The tables.**
  - `support`: hand-written literals, entered by real viewport, toolbar and list actions. It does not cover following the answer (Finding 3), two obstacles at once, or the rebuild orders live.
  - `hidden`: hand-written endings, but the receipt, the row pieces and the line fit come from the program (`pieces.*`, `app.bar_lines`), so it is a partly computed oracle. Two owners and two parts only; no long names, no three parts, no notice dropped on hide.
  - Fields table: hand-written, but the placement cell is fed directly (misses Finding 1), and it expects `0.30000000000000004` (Finding 2).
  - `nonzero_spacing_receipt`: its Hole-on-cylinder case reads internal `cylinder_spacing_words()`, not the window.

## Runs
All with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, release.

| Command | Result | Seconds |
|---|---|---:|
| `cargo test -p solid --no-run` (the merge builds) | exit 0 | 47 |
| `cargo build -p solid -p solid-remote-client` | exit 0 | 0 |
| `-- bar_answers:: bar_fit:: bar_history:: finish::` | 144 passed, 0 failed, 0 ignored | 513 |
| `-- fields:: measurement:: mass_properties:: edit_gate:: deferred_input:: patterns:: dimensions:: inspect_view::` | 288 passed, 0 failed, 0 ignored | 1224 |
| guards (seam, clocks, temp_places, sources, new_features, window, demo_lines) | 39 passed, 0 failed, 0 ignored | 63 |
| F take-out `-- bar_answers::support::` | 3 passed, 4 failed, 0 ignored | 76 |
| floor take-out `-- fields::tests::` | 43 passed, 2 failed, 0 ignored | 132 |
| rebuild after restoring | exit 0 | 7 |
| `main` private build (b5378aff) | exit 0 | 275 |
| `tools/gate/demos.sh demos/v0.9.sh demos/v0.11.sh demos/v0.12.sh demos/v0.22.sh` | "demos: 4 passed, 0 did not" (PASS v0.9, v0.11, v0.12, v0.22) | 137 |

## Probes not run
- The 3 rebuild F cases by hand.
- 4b by drag.
- The changelog's Chamfer "Checking" sentence on a window (document gone).
- Placements after Move or Rotate (same class as Finding 1).
- Revolve Angle, Rib thickness, Mirror Offset (Mirror refused: "For Mirror, select a part of its own"), and a sketch dimension's Value by hand.
- Section offset on a turned part.
- The sweep of `cover-v1` and `bracket-slots` (not finished).
- Three hidden parts, and two parts with the same name, in a closing.
- Law H take-out (not asked).
- The engine crate, the app's whole crate, the volumes and the whole demos gate (the architect's).

## End state
- `git status --short` in the worktree is empty. Nothing was committed, and the shared checkout was not touched.
- Every hidden window I started was ended with the remote client's `quit` and seen gone with pgrep. The records are `windows.txt` (162 lines, all gone) and `main-sweep/windows.txt` (3, gone). They include w1 84183, w2 43172, w3 2959, w4 40402, w5 99626, and 91124, left when a replay died during its open; I quit it last.
- **One exception.** pid 55059 (`replayF/h18-manual`) ended when I stopped its driver's background task, not by my quit. Its log shows "the app keeps running: Cx::cancel_quit". It is gone.
- Nothing of mine is running.
