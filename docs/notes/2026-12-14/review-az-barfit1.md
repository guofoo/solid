# Review AZ of `barfit1` at `8eedb9fa` (Opus 5.5, high; the reviewer of AX), 2026-12-14 00:33 to 00:48

The reviewer could not write a report file; its message is the report, kept here as sent.
Its evidence is in the session's scratchpad under `reviewAZ/` (`*.txt` and `frames/`), which
a reboot clears.

---

**Clean by N-101.** Review AZ of `barfit1` at `8eedb9fa`. I found no loss of work and no wrong part or number. I found no status on the bar that says less than the three lines allow because of this branch, and no words on the bar that are not the message's.

I could not write a report file (the harness refused one in my last job), so this message is the report. Evidence is in `/private/tmp/claude-501/s/283008210176/scratchpad/reviewAZ/` (`*.txt` and `frames/`). I worked 00:33–00:48 PST.

**Findings that come from `main`, not this branch:**
- **At 640, after Finish Sketch, the bar shows nothing of the status.**
  - The readout ("An under-constrained sketch can still be extruded…") takes the whole bar line, 629 points, and is itself clipped ("Point 1 can st").
  - The status "Sketch 1: 1 closed outline. Extrude makes a body from it" sits offscreen.
  - At 900 the status is squeezed into two lines in a 193-point box.
  - Steps: `w200.solid`, hidden window at 640x900, Sketch Front, Line, a closed rectangle, Finish Sketch.
  - `main` `179ec335` (built in my private copy) shows the same, word for word and point for point.
  - This is the readout's layout. In this case `refit_bar` takes the share from the last drawn width of `status_box`.
- **The 828 pixels between the tag and both heads** are the same one-line text drawn 3 pixels further left: ink starts at column 11, where the tag has 14. Shifted by 3 pixels, 0 pixels differ at 900 and at 1320. This came from smalls2, not this branch.

**1. Known faults replayed** (hidden windows; lines shown before the widen, wide, after the return):

| Case | Widths | Lines | Same after return? |
|---|---|---|---|
| 1, Save with a long path | 640 / 900 / 640 | 2 / 2 / 2 | yes |
| 2, `s4-twofail` Count 7 | 900 / 1320 / 900 | 3 / 2 / 3, all three missed copies | yes |
| 3, 200 Ws | 1320 / 2200 / 1320 | 3 / 3 / 3 | yes |
| 4, Edges hover | 640 / 900 / 640 | 3 / 3 / 3 | yes |
| 6, Linear Pattern Save, 3 trials | 640 / 900 / 640 | 3 / 2 / 3 | yes |

- Case 1: my own path was too short to wrap, so I used a deeper folder.
- Case 4: after the hover and leaving, "There is more: select a marked row…" is back exactly.
- Case 6: each trial shows the file name, "Linear Pattern is still open and is not in the file" and the cue. `main` shows "Spacing 65 mm. Saved…".
- Case 5 is the same as `main`: the early bar says "beside an edge" while the panel names Line 2, and selecting the row again names it. The label holds the whole message, uncut, so the stale words are in what was said, before any fit.

**2. Repairs put back** (private copy, own target folder), `bar_history`:
- **Without the fit repair: 89 cells fail**, the same split by maker as the hand-back. Example cell: Save, 640, no rows, "Just", hint appears. The bar showed "Saved…" with a 381-point hint; the expected bar is the whole 58-character "Saved /parts/BoxWWW…" with no hint.
- **Without the hover repair: 60 cells fail**, all of them Hover or Leave. Example cell: Leave, 640, one row, "Over", narrow. The bar showed three lines ending "plate plate…"; the expected bar is one line, "Fit to view. There is more: select a marked row in the tree to read it", with a 209-point hint.

**3. The table's reference is not independent of the code under test.**
- Its expected text is `bar_shows`, which is `fit_status` plus `cap_status`. Its expected line count is `bar_lines`, and its expected hint room is `hint_room`. `fit_bar` calls all three.
- Only the width (measured on a drawn bar) and the absence of history are independent.
- So it cannot catch a fault inside those functions: a cut inside a row, a wrong "…", a wrong three-line count, or a hint given too much room. `bar_fit` holds those.
- Makers it does not have:
  - `take_sketch_hint`'s `write_status` (`replies.rs:415`), which answers while the readout is up;
  - the sketch readout taking the hint's place;
  - the file-operation and close texts substituted in `show_status_keeping`.

**4. One step to the side:**
- **Wrap boundary.** The longest message that fits one line and the first that needs two: 105 and 107 characters at 640, 150 and 152 at 900, 223 and 224 at 1320. Every word is drawn, nothing is clipped, and the hint ends at the bar's end (status right edge + 4 = hint start). A hint cut short got 342 of its 381 points.
- **Measure** at 640: the status is 620 wide with no hint, three lines cut at a word. After leaving Measure the hint comes back in place.
- **A status arriving under the pointer** in Edges: a typed radius, then the build's failure. Leaving keeps the newer status whole, with its rows.
- **Select Other** is said once, after the other pieces, and not on later hovers.
- **The hint changing words** (orbit to edge to edge to orbit) follows with no resize.
- **Before the first frame** the share is negative, so `bar_shows` keeps the whole message, `hint_room` returns None, and the first Draw refits.
- **Close prompt**: a hover while it is up writes nothing. After Cancel, hover and leave restore "Close cancelled".
- **Two statuses with the same words and different rows**: checked by reading the code only (any write clears the hover's base), not run on a window.

**5. Picks under the paint.** With a three-line status up (y 834–891), clicks at 1320 under the lines and just above them picked the same thing as with a one-line status: the bottom edge, the front face and the left edge. At 640, the bottom edge and the face matched in the same way.

**7. Changelog.** The new piece matches the build. Case 5 is still listed as it behaves. The removed sentence "A long receipt can end in an ellipsis on the third line" is still true of a receipt over three lines, such as a Measure result or a 669-character rename. It was removed as the brief asked.

**8. Runs** (four threads, serial):
- `bar_history`, `bar_fit` (11), `savehand` (6) and `approx1` (31) together: 49 passed in 234.5 s. `cells.txt` is unchanged in the diff.
- Demos v0.12, v0.21, v0.32, v0.33 and v0.34: 5 passed (164 s).
- **Not run:** the app's whole crate; model, engine and volumes; the 145 cells on `main` (it has no `refit_bar`); case 5 on the flange and through Open Anyway; two statuses with the same words on a window.

The worktree is clean, detached at `8eedb9fa`. Every window I started was quit with the remote client and confirmed gone with pgrep. Nothing of mine is running.
