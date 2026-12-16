# Review BR of gatefew1 stage 2 (Edit Sketch opens on a checked answer; input belongs to the mode on screen), by a fresh Opus reviewer, 2026-12-15, 20:03 to 21:35

(The report's own "to about 22:45" is not the clock's: it arrived at 21:35 by `date`.)
The reviewer's last message, kept as it came (it could not write a report file). Its
scripts and logs are in `/private/tmp/claude-501/s/283008210176/scratchpad/reviewBR/`.
Ruled in decision N-403. The whole run of the same head is in
`gatefew1-merged-node-run.md` (decision N-402).

---

Not clean: input in the wrong mode, where the branch meets `main`'s wrapping toolbars. A click taken in the part becomes the first half of a double click in the open sketch, so Edit Sketch opens on a different sketch (Sketch 3). There is also one false sentence: the bar keeps saying "Checking support edges for Sketch 4. Esc cancels" after Fillet or Sketch on Face has ended the request. Neither loses work or writes a wrong number. Every replay of N-323 saved the right figures. The six take-outs fail on content, and every run is green.

# Review BR of `gatefew1` stage 2, at `05aa8818` (Opus reviewer), 2026-12-15, 20:03 to about 22:45

Worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/trialD`, head `05aa88185fb4b4fbdacb9e1efa00dfea2607ba1d`. Folder: `/private/tmp/claude-501/s/283008210176/scratchpad/reviewBR/`. The harness refused to let me write `report.md`, so this message is the only copy. My scripts and logs are in the folder: `rv.py`, `s1.py`, `s2.py`, `s5.py`, `takeout.py`, `windows.log`, `run-*.log`, `out-*.log`, `w/<case>/`, `bh/`.

How I read the window: every bar, readout, field and row was read whole with `solid-remote <pid> ui json=1`. The bar is the `...status` and `...sketch_status` nodes; the readout is the Properties text holding "area" or "updating". I never used the compact tree for a value, and fields were read back after `ui type`. To wait for the worker I used CPU counts: worker CPU = process − UI thread − serving, from `uicounts`, waited until it was flat. I never waited on the clock.

The merge built first. `cargo test --release --offline -p solid --no-run` exited 0 in 40 s. `git diff --stat main...HEAD` lists 25 files under `app/` and `crates/viewport/src/view/sketch.rs` (+8), plus `CHANGELOG.md`. Nothing is in `crates/model`, `crates/engine` or `vendor/`.

## 1. The change of mode on a narrow window (stair part, Sketch 4)

Layout as read from the window:
- **760 points:** the part's toolbars have five rows and end at y 185. A sketch's have seven and end at y 253. The view and the tree move down 68 points. The Sketch 4 row is at y 544–567 in the part and 612–635 in the sketch.
- **1000 points:** four rows against six, the same 68-point shift. The Sketch 4 row is at 510–533, then 578–601.
- **1320 points:** three rows in each mode, and nothing moves.

Each case was run at every width in its own hidden window:
- **Press held in the view on the part, while the answer is ready:** the part stays on screen and the readout stays "updating..." (the reply waits for the release). On release the part takes the click: "Selected Extrude 1 edge (Line 2 / Line 3). Edit Sketch cancelled. The selection changed" at 760 and 1320, "Selected the side of Extrude 1 along Line 2. Edit Sketch cancelled. The selection changed" at 1000. No editor opens afterwards.
- **Drag in the view (an orbit) held across the answer:** "Checking support edges for Sketch 4. Esc cancels. Orbited view", still the part. After the release the sketch opens with "Pick: click an outline to edit it" and "1 closed outline, area 200 mm2". Same at all three widths.
- **Press held on Fit:** the part stays until the release, "... Fit to view" is done in the part, then the sketch opens. Same at all three widths.
- **Press held on the Sketch 4 row:** part until the release, which selects Sketch 4 in the part, then the sketch opens.
- **Press held on the Extrude 3 row:** "Selected Extrude 3. Edit Sketch cancelled. The selection changed", and nothing opens.
- **Click just after the opening, at a place that was the part a moment before:** it lands in the sketch's view, as drawn. "Picked edge at Extrude 1 Line 1 / Extrude 2 Line 43. Convert it, or Shift-click a sketch item for Dimension" at 760; "Picked Extrude 1 edge (Line 3 / Line 4). ..." at 1000 and 1320. That frame had already been drawn: my read showed the sketch toolbar before the click.
- **Press on Edit Sketch's place again just after the opening:** it hits Finish Sketch at all three widths. The bar reads "Sketch 4: 1 closed outline. Its feature uses this sketch | Sketch 4 is fully constrained" and the editor closes; nothing had been edited. On `main` a second press after the opening lands the same way; only the moment of the opening is new.
- **Double click with the first half in the part and the second after the opening:** see finding 1.
  - At 760 and 1000, with the first half at the middle of the Sketch 4 row, the second half lands on Cut 2 and is read as a double click on Cut 2. Sketch 4 finishes and the bar says "Cut 2: click a dimension to edit it. Escape closes the dimensions".
  - With the first half 1 point below the row's top, the second half lands on Sketch 3 and **Edit Sketch opens on Sketch 3**. Picture: `w/s1-760-doubleat1/after.png`.
  - At 1320 the second half falls on Sketch 4's own row and stays in Sketch 4.
  - A first half on a face in the view selects the face and cancels the request, so no double click can span the opening there.
- **Digits:** "3" typed while waiting does nothing. Holding Key4 across the answer keeps the part, and the editor opens only after the key-up. "7" typed after the opening goes nowhere in Pick: Size stays empty. No digit went into a field of the other mode.
- **Gap probe:** I tried to put a press between the opening and the next frame (hold KeyJ, release it, send a click with `wait=0`). The click arrived before the opening, so I did not reach the gap. The Hole variant opened at once because its answer was already in, so it tested nothing.

## 2. Replays

**The fault (N-323).** Hidden windows at 1320. For each way I opened the file, changed it upstream (Extrude 1 20 to 22 on the guide part, 300 to 302 on the stair part), asked at once, released the reference, finished, saved and read the file.
- **Guide part, all six ways:** toolbar, double click on the row, double click on the name, the sketch's menu, the feature's menu, and a Hole's Edit points.
  - After the change, each way waited in the part with "Checking support edges for Sketch 3. Esc cancels".
  - Saved Point 2 = (22.5, −6). Line 5 was released: the stored `part_curves` are `[[6, 7, 5]]`, with no 5 first. Extrude 3 reads "100 x 12 x 3 mm, volume 3600 mm3".
  - The first pass on the file was the same, though its answer was already in when I asked.
  - Hole variant: Point 2 = 22.5.
- **Stair part, toolbar:** Point 1 y = 150.0 on the file and 151.0 after the change. Both waited in the part first.
- **Stair part, Hole 1's Edit points:** Point 2 x = 125.0 and 126.0. The Hole reads "60 x 60 x 302 mm, volume 197204 mm3".
- **The diameter of 75:** asserted in the table only, not repeated on a window.

**The fourth read's three open findings** (the reviewer's scripts, copied to `bh/` and run on this head):
- **(1) a refused press changes the remembered label:** control 18.0 mm and "volume 5400 mm3"; with the refused press, 12.0 and 3600 mm3. Still there; left for stage 3.
- **(2) a refused key rewinds an accepted tap:** control 12.0 and 3600 mm3; with the refused Return, 18.0 and 5400 mm3. The refusal still says "Checking support edges: the sketch can be changed when they are checked". Left for stage 3.
- **(3) remote `ui type` text after Undo:** not replayed; untouched by this stage (stage 3).

This stage only removes the way an early entry brought up the gate.

## 3. Take-outs

Each was made alone in a private `git archive` of the head with its own target folder. My own edits are in `takeout.py`.

| Repair taken out | Test | Result and failure | s |
|---|---|---|---:|
| Second maker of an editor (an `Editor` literal in `sketch_ui.rs`) | `only_checked_entry_makes_an_editor` + `a_new_selection_ends_entry` | 0/2/0. The guard lists `editor_entry.rs` and `sketch_ui.rs`; the table says "waiting: Pick: click an outline to edit it" | 12 |
| Entering under a button (mouse check → `false`) | `the_button_and_its_release_belong_to_the_part` | 0/1/0, "entered under button" | 279 |
| Queued click (`new_actions` check → `false`) | `the_part_gets_a_queued_click_before_a_ready_answer` | 0/1/0, "a queued part click would land in Edit Sketch" | 12 |
| New selection not ending it | `a_new_selection_ends_entry` | 0/1/0, "cancel: Checking support edges for Sketch 3. Esc cancels. Selected Sketch 1" | 11 |
| Receipts at the work bound (`from_drawing` → `false`) | `held_exits::at_the_work_bound` | 0/1/0. Expected "Kept as an open path. An outline must be closed to extrude. Pick: click an outline to edit it", got "Pick: click an outline to edit it" | 33 |
| Tap carried in (`clear_clicks` removed from `enter_sketch`) | `the_first_sketch_click_is_a_first_click` | 0/1/0, "a part click crossed entry", left 1, right 0 | 16 |
| Extra: the release not held back | `the_button_and_its_release_belong_to_the_part` + `a_ready_answer_waits_for_held_input` | 1/1/0, "entered before release actions" | 16 |
| Extra: Waiting opens at once | `entry_by_answer_by_input_order` | 0/1/0, "300 combinations, 126 applicable, 102 red" | 82 |

The 279 s includes the archive's first build. After the take-outs the archive compared equal to the head (`diff -r` of `app/` and `crates/`), and I removed its 5.9 GiB build cache.

## 4. The table and the older tests

**What is excluded.** The table runs 300 combinations and applies 126; 174 are excluded, and they are not all impossible:
- **Free and Rolled** keep only Before, which excludes 108. Most of those cannot happen. "During" can: a button or key held when the request is made holds even a Free opening. That is not run.
- **Waiting** keeps only Recovery, which excludes 54. These can happen during a recovery wait (Escape, a selection, another file, Edit twice, a held press). I count them as hard to make or as repeats of the Solved cancellations, not impossible.
- **Solved and Lost** exclude Recovery (12). A lost reference that appears only after a recovery is possible in principle and not made.

**Which figures are written by hand:** 22.5 (the shown pose and the saved point), the "100 mm (reference)" caption, `DiameterToLine(2, 7, 75.)`, `DistanceToLine(.., 22.5)`, 3600 against the built mesh's volume, and the Lost words. Only Solved cells assert figures; the Hole rows skip the volume.

**What the table cannot show of a real window:**
- It is windowless and drawn at 1400 × 900, so the toolbars never wrap. Finding 1 cannot appear in it.
- The name button's tap count is supplied (`second_name_press`) and rows get `taps` directly, so the platform's counting by position and time across a change is absent.
- Mouse events are synthetic, at a fixed point, with `handled` preset.
- No frame is drawn between the opening and the next input.
- There is no real Undo inside the editor.

**The older tests:**
- `enter_editor` and `edit_sketch` are both `#[cfg(test)]`; the guard checks the first, and the release build compiles without either. About 57 call sites in 20 test files still open the editor through `edit_sketch`.
- Of the gate's 258 cells:
  - Solved, Failed and SketchAlone are reached as a person reaches them.
  - Opened and Upstream (86 cells) are now made only through the bypass. They resemble what an Undo or Redo inside makes, but a person no longer gets there by entering.
  - Rolled (43 cells) can no longer be reached by a person: a rolled answer never opens, and Roll Back is refused inside.
- In `held_exit_tests` the synchronous control for EditRow × row/Undo/two uses a single Row click, with the expected words written by hand. The held run still makes the real EditRow.

## 5. Findings (with the steps to the side)

1. **A part's click is the first half of a sketch's double click in the tree (input in the wrong mode; the merge with `main`).**
   - Steps: hidden window at 760 or 1000 on `stair.solid`. Select Sketch 4, press Edit Sketch; the bar says "Checking support edges for Sketch 4. Esc cancels". Click the Sketch 4 row 1 point below its top (163,545 at 760; 163,511 at 1000), event time 1000.0; the bar says "... Selected Sketch 4". When the editor has opened, click the same point at event time 1000.2.
   - Seen: Sketch 4 is finished without a word and **Edit Sketch opens on Sketch 3**. The bar reads "Pick: click an outline to edit it", the readout "0 closed outlines, area 0 mm2", the Name field "Sketch 3".
   - From the middle of the row the second half lands on Cut 2: "Cut 2: click a dimension to edit it. Escape closes the dimensions", and the editor is closed. Nothing is written.
   - Cause, read from the code: `ObjectList::handle_event` takes the platform's `tap_count == 2` for whatever row is under the second press. The view's `clear_clicks` covers only the viewport, while the rows move 68 points at the opening.
   - `main` cannot do this: its editor opens on the press that asks, so no click is taken in the part before an opening. I did not build `main`.
   - It contradicts law 2 and the changelog's "The sketch's first click is a new click".
2. **The bar keeps "Checking support edges for Sketch 4. Esc cancels" after the request has ended (a false sentence).**
   - Steps: request Sketch 4, then press Fillet while waiting.
   - Bar: "Checking support edges for Sketch 4. Esc cancels. Fillet: click the edges. Return takes every edge of Part 1. Edit Sketch cancelled. The selection changed". It is unchanged five reads after the worker went quiet, and no editor opens.
   - Sketch on Face does the same: "Checking support edges for Sketch 4. Esc cancels. Click a flat face or a plane to start a sketch on it. Edit Sketch cancelled. The selection changed".
   - Measure ends it correctly: "Pick the first point to measure. Edit Sketch cancelled. Another tool is active".
   - `main` has no such words.
3. **Escape with a typed field ends the request without saying so (minor, a sentence).**
   - Steps: request Sketch 4, type "Sketch 4b" into Name (read back as typed), press Escape.
   - The field returns to "Sketch 4" and the bar says only "Edit cancelled": no "Checking" prefix and no "Edit Sketch cancelled".
   - The request has ended (no editor after the worker went quiet), but the bar names only the field's edit.
   - Escape with the tree's menu open closes the menu and ends the request in one press ("Edit Sketch cancelled"). I list that for the architect as a choice, not a fault.

Probes with nothing found:
- **Ended requests never opened later:** another sketch selected; Name typed and Return ("Renamed to Sketch 4b. Edit Sketch cancelled. The part was edited"); Undo after a real step ("Undo edit to C1. Selected Sketch 4. Edit Sketch cancelled. The part was edited"); Measure; Part 1 hidden ("Hidden Part 1. Edit Sketch cancelled. The part was edited"); Escape.
- **A stale answer opens nothing:** after Escape the readout settled to "1 closed outline, area 200 mm2" and no editor opened.
- **The request waited, then opened:**
  - Undo with nothing to undo.
  - Name field focused with nothing typed: the readout stays "updating..." while focused, and it opened after Tab.
  - Tree menu open.
  - The Delete question, then Cancel: "... Delete cancelled. Nothing was deleted".
  - Edit again and a double click on the row again: the same request.
  - Fit, Top and Save during the wait: done in the part.
  - Roll Back was refused: "Sketch 4 is inside a tool. Select a feature on the part’s main history".
- **The window kept answering while it waited:** a view change and a tree selection used 11 ms of UI-thread CPU.
- **Not delayed:** Sketch 1 and Sketch Front opened at once.
- **A lost reference** (my guide part with Sketch 1 made a circle) opened with "Sketch 3: Extrude 1 edge (Line 1 / end) is gone. Click the lost curve, then press Delete to remove it".
- **Failed Fillet and its recovery:** the request waited in the part with "Checking support edges for Sketch 1. Esc cancels. Fillet 1 failed. ...", then opened.
- **A long name** reads "Checking support edges for Bracket support sketch fo…ing flange. Esc cancels", whole at 760 and at 483 (two lines).
- **Part 1 hidden first:** "Select a sketch in the tree to edit it". I did not compare that with `main`.

## 6. Runs

All on `05aa8818`, with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline. Seconds come from `date`.

| Command | Passed / failed / ignored | s |
|---|---|---:|
| `cargo test --release --offline -p solid --no-run` | exit 0 | 40 |
| `cargo build --release --offline -p solid -p solid-remote-client` | exit 0 | 1 |
| `--bin solid -- editor_entry::` | 11 / 0 / 0 | 93 |
| `--bin solid -- edit_gate::` | 21 / 0 / 0 | 1191 |
| `-- bar_answers:: bar_fit:: bar_history:: finish::reach_table:: tests::toolbar_wrap::` | 43 / 0 / 0 | 934 |
| the source guards (`tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`) | 39 / 0 / 0 | 55 |
| `cargo test --release --offline -p solid-viewport` | 140 / 0 / 0 | 2 |
| `tools/gate/demos.sh` with v0.3, v0.5, v0.8, v0.10, v0.14, v0.17, v0.19, v0.22, v0.28, v0.31, v0.33 | 11 passed, 0 did not | 337 |

The demos are every one whose steps press Edit Sketch or Edit points; `git diff main...HEAD -- demos` is empty.

## Probes I did not run

- A press between the opening and the next frame (my one try arrived before the opening).
- A worker that dies or never answers; no Retry was forced.
- Native file panels and Open, Import, Save As, Export; Close and Quit while waiting.
- Touch input.
- A held Command chord across the answer on a real keyboard. I only read that the platform forwards key-ups from the event queue.
- The diameter of 75 on a window; the stair part by the other four ways.
- Step 1 at 483 points (only the long name was checked there).
- Rebuild while waiting; the tree's check box on another part.
- The fourth read's finding 3.
- A double click on a dimension's label just after Finish and Edit again.
- No build of `main`, so every "same on `main`" line comes from reading the code.
- Not mine, not run: the app's whole crate, the volumes and the whole demos gate.

## End state

- **Worktree:** `git status --short` is empty at `05aa8818`; I committed nothing and edited nothing in the shared checkout.
- **Windows:** 81 hidden windows: 75 through my helper, the first probe (pid 88134) and 5 through the BH scripts (44592, 44604, 44706, 44884, 45020). Each was ended with the remote's `quit`, exit 0, and confirmed gone by `pgrep`.
  - `windows.log` also has a line "QUIT (by hand …) pid 98629". It is only a note: that window had already quit through my script ("exit 0 gone True"), and my extra `quit` found no endpoint.
- **Still running:** the only `solid` left is 83778, which was not mine and was there before I started. None of my processes are running.
