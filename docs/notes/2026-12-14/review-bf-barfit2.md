# Review BF of `barfit2` (Opus 5.5), 2026-12-14 06:09 to 06:44, on the trial merge `ca9c95de`

Saved by the architect from the reviewer's hand-back message, unchanged. The reviewer could
not write a report file (the harness refused), so the message is the report. Its evidence
is in the session folder `/private/tmp/claude-501/s/283008210176/scratchpad/reviewBF/`.

---

**Clean by N-101.** This is review BF of `barfit2`, run on the trial merge `ca9c95de`. Every window was a hidden release window. Work ran 06:09 to 06:44 PST.

I found no lost status, no wrong part and no cut figure that the app writes. Across about 2,100 window readings the status was always whole. The readout always ended on a whole whitespace token, and the degrees-of-freedom count was never cut.

One edge needs your ruling. The cut treats any Unicode whitespace as a word break, including no-break spaces. A sketch named "Load 1 400 N", where "1 400" is a number grouped with a no-break space, ends at **"Load 1…"** at 14 widths between 300 and 640. The same happens with a narrow no-break space ("2 500" shows as "2…"). The readout's own figures are never cut, and the "…" is always there. I judged that this is not a wrong number by N-101, because it is the user's typed name and needs that special character. By law 3's wording ("a number cut short") it can be argued the other way. It is the branch's code: `ends = note.match_indices(char::is_whitespace)` in `refresh.rs` `fit_bar`.

Evidence is in `/private/tmp/claude-501/s/283008210176/scratchpad/reviewBF/` (`r/*.tsv`, `r/frames/`, `pb-*.out` and `.diff`, `run5-*`). The harness gave me no report file, so this message is the report.

**1. Replay** (`r/replay.tsv`, `r/frames/`). Each case was run at 640, 900, 1320 and back at 640. Statuses are whole, and every return to 640 is identical to the first reading.
- **number640 / 900 / 1320:** The status shows whole on 1, 2 and 3 lines. The readout ends "…centre holes…", "…removable insert,…" or "…holes for two pins and a pair…", or is whole at 1320. Properties says "Under-constrained: 14 degrees of freedom" in every frame. The bar shows "14" only inside a whole "has 14 degrees".
- **w200 route:** At 640 the status is on one line and the readout below ends "Point 1…". At 900 the readout is below and whole. At 1320 it is beside, with a 290-pixel gap.
- **marked at 900:** "…Extrude 1 failed. 12 features wait for it" is whole, with the readout below and whole.
- **tangent at 1320:** The status is whole on one line, and the readout below ends "Extrude will refuse this…".
- **Ink check:** No status ink appears on the readout's line, and no readout ink reaches the window's edge.
- **Placement:** The readout is right-aligned, on its own line too. That is a look, not a fault.

**2. Put-backs.** I wrote my own versions, each alone, in a separate worktree at `ca9c95de`, with the tree clean after each. All failures are drawing assertions; no wait ran out.
- **Readout as a natural-width sibling:** 173 cells fail (9 + 128 + 36). In 23 the status is not drawn at all, 96 draw a different number of lines, and 54 differ in placement only.
- **Fit reads the last drawn width:** 7 cells fail. In 3 the bar shows "has 14…" where only "…has…" fits; the other 4 are the wide and facecircle cases.
- **Cut at any glyph:** 48 cells fail (6 + 30 + 12). Six show "has 1…", and others "Point 1 ca…".
- **Exits keep the readout** (an extra put-back of mine): 144 history cells fail.
- **No refit when Finish installs the readout** (also extra): nothing fails. It is redundant, because the status write just before it already refits with the hint visible.

**3. The tables' reference.**
- Measured afresh:
  - the bar width, from a fresh drawn bar with a zero-room hint;
  - the drawn rectangles of the status, readout and hint;
  - the status's line count, from its drawn height;
  - text-run truncation;
  - font advances.
  - The status's alternatives are enumerated independently, with no call to `fit_bar`, `bar_shows`, `fit_status`, `cap_status` or `hint_room`.
- Taken from the code under test:
  - the whole readout (`dimensions::state_note`, plus a copy of the "An under-constrained…" rule);
  - the whole message (`app.status_said`);
  - `StatusPieces::joined`.
  - The expected readout mirrors production's rule and constants (4-point gap, `width - last`, the same whitespace token rule), as do the hint constants 7, 4 and 48.
  - So the tables cannot see a token rule that is wrong in both places, such as the no-break-space edge.
  - The overlap check allows a gap of about 0.9 points. My pixel check found at least 3 everywhere.

**4. One step to the side.**
- **a. Tokens:** I swept each name from 1300 down to 300 in 2–3 point steps (`r/narrow-*.tsv`, `r/sweep-tok*`).
  - "22.5", "-14", "14mm", "M6x1.25", "3/8", "Ø12.5" and "R-3" each end whole.
  - A sketch named "14" ends "14…" or "14 has 14…".
  - "Bracket 14", in a part that also has a sketch named "Bracket", ends **"Bracket…"** at 10 widths: another existing name, with the "…".
  - The no-break-space cases are above.
  - Cosmetic only: "left.…" and "extruded.…", and on three-line statuses a readout of just "An…".
- **b. Boundaries:**
  - number900 and rect at every 10 points from 600 to 1400, and every 1 point around each transition (849, 1193, 694, 1037, 601–640), in both directions.
  - number1320, words and long at every 10 points, with fresh windows at their transitions.
  - Fresh windows: 101 for number900, 137 for rect, 26 at the transitions. Every one equals the swept result.
  - Going up equals coming down. A second draw after a redraw is the same. No overlap, never more than 3 rows.
- **c. Status exactly one, two or three lines full:**
  - One line full (number900 at 849): readout below.
  - Two lines (number1320 at 650–1260): readout below, cut whole.
  - Three lines with room left: the readout goes beside on line three (number1320 at 600–640, words at 700 and 740–1070).
  - Three full lines: no readout (words 710–730, long 910–940).
- **d. Exits** (`r/exits.tsv`), face document at 900: Iso, a pick, Measure, Fillet with an edge hover and leaving it, Save, Undo.
  - The readout went every time and the next message was whole.
  - It did not come back after resizing 640 → 1320 → back.
  - Edit Sketch then Finish brought it back whole.
- **d. Close prompt at 640:** the readout stays while the prompt shows. Cancel gives "Close cancelled" with no readout, also after resizing.
- **d. "Changed on disk"** (the other copy saved first): the readout goes, the message is whole, and Cancel gives "Save cancelled".
- **d. Open Anyway / Save Anyway strip with the readout up:** I could not reach it. Save in either copy wrote directly, so the strip appears only at open. At 640 with an 80-character name, Cancel is off-screen, which matches "Still open".
- **e. Outside a sketch:** 21 states (640/900/1320 × 1/2/3 status lines with the hint) compared with `main` (`b65a7bea`, built in a worktree of my own) over the bar: **0 pixels differ** in all 21, and in two whole frames.
- **f. Clicks under the lifted lines:** 4 points at 900 give the same picks on the trial (readout line lifted) as on `main` (its 3-line status): "Nothing selected" twice, the bottom/front edge, then the front face.
- **g. Held pointer:** through down, 7 moves and up of the constrained corner, the canvas stayed at (231,121) 158×738. The lines went 1 1 1 1 2 2 1 1 2 2, as listed.

**5. Runs** (four threads, serial, release, offline):
- In the put-back worktree at `ca9c95de`: `bar_fit` + `bar_history`, 16 passed, 172 s with the build.
- In the review worktree: `bar_history`, `bar_fit`, `combine`, `sketch_area`, `savehand`, `part_sketch::tests` and `dimensions::tests` together, 146 passed, 0 failed, 1 ignored, 135 s.
- Demos v0.11, v0.21, v0.22 and v0.34: 4 passed, 161 s.

**6. Changelog.** The paragraph and both "Still open" lines match what I saw. "Beside" and "below" are right-aligned, at the bar's end. The no-break-space cut is not mentioned.

**Not `barfit2`'s:** none found. Saving one copy of a file while another copy has it open, after Open Anyway, writes directly; that is `main`'s file handling.

**Probes not run:**
- the app's whole crate, model, engine, volumes, the other demos;
- "has 1" on the v0.34.4 tag binary;
- the Save Anyway strip with the readout up (not reachable);
- the readout in a sketch with no closed outline or a free arc on a window;
- scales other than 1;
- whether Measure is left by Escape (it did not leave by Escape here);
- a drag on a sketch with the readout up.

**State:**
- The review worktree is clean at `ca9c95de`.
- The two worktrees I added are removed.
- Every window ended with the remote `quit`, confirmed gone with pgrep, except the two "changed on disk" windows (pids 83516 and 83527). They ended when I stopped their hung driver script: pgrep showed them already gone before my `quit`, so no quit was sent.
- Nothing of mine is running.
