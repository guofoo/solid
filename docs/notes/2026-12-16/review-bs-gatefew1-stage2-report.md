# Review BS, second read of `gatefew1` stage 2 (round 2 at `546a5611`): the Codex reviewer's report, 2026-12-16, 01:26 to 03:15

The reviewer's last message, kept as it came (a fresh Codex reviewer, a session of its own, who wrote none of the code). Its ledger, replays, private test diffs and scripts are in
`review-bs-evidence/`; the windows' records stay in the session folder
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-gatefew1/`, which a reboot clears.

---

Not clean

**Review BS · gatefew1 stage 2, round 2 · 546a5611 · 16 December 2026**

**Branch finding 1 — silent cancellation under Law E.** Escape during Save ends the request without saying so. The save is good and the editor stays closed. **Separately, I saved a wrong part after cancelling and requesting again.** That fault also reproduces on `main`, so I list it separately under N-322. The recovery claim in the new changelog needs qualification.

I reviewed the seven commits from `05aa8818` through `546a5611`. The 25 changed files are under `app/` and `crates/viewport/`, plus `CHANGELOG.md`. No model, engine, vendor or demo changes. I built `main` at `a975a274`. It moved to `9e8a4efe` during the review with no difference under `app` or `crates`.

Evidence is in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-gatefew1/`. I read `solid-remote <pid> ui json=1`, including both status nodes, Name, focused fields, Properties and Finish Sketch. I read replacement text back before Return. `readings.json` collects 942 snapshots. I checked single snapshots where successive calls could straddle entry. I parsed saved JSON and read built volumes from Properties. All windows were hidden, with private copies, data and locks.

## 1. Escape during Save

At 1320 on a fresh stair copy, select Sketch 4, press Edit Sketch, and while “Checking support edges for Sketch 4. Esc cancels” is showing send Cmd-S (`key c=KeyS logo=1 wait=0`) immediately followed by Escape (`key c=Escape wait=1`). No key was held across the wait.

Both trials showed “Saving ...” and then “Saved /private/tmp/claude-501/s/283008210176/scratchpad/codex/review-gatefew1/w/stairdisk-fast1/part.solid” or the same path with `fast2`. Neither reported “Edit Sketch cancelled”. Sketch 4 stayed selected in the part after its answer. Both files matched the original 54,715 bytes.

On the guide with J held to keep the part open, two of four fast repeats lost the cancellation receipt. Waiting for Saved before Escape gave “Edit Sketch cancelled”. Without Escape, Save kept the prefix and the sketch opened after key-up. On `main` both fast guide controls were already editing and stayed there. There is no pending entry on that build.

`editor_entry.rs:328` clears the request, then `refresh.rs:338` substitutes the file operation for its message. The file reply supplies Saved. My private test `filecase.diff` recorded “Saving ...” on both key-down and key-up and no cancellation at file completion or late delivery. It failed at `transition.rs:499`. W tests Save through completion and E tests Escape without a file operation. Keep the cancellation with the file receipt and test their overlap.

## 2. BR replays

I replayed the two click positions, three tools, typed Name and menu separately at each width. All 21 saves matched the original bytes, including Sketch 4 Point 1 at (30, 100). See `replays.txt` and `w/bs-*/`.

The request said “Checking support edges for Sketch 4. Esc cancels”. The first click added “. Selected Sketch 4”. The opening showed Name “Sketch 4” and “Pick: click an outline to edit it”. At x 163 I used down/up times 1000.00/1000.05 and 1000.20/1000.25.

| Width | Top + 1 | Center |
|---|---|---|
| 760 | y 545, Sketch 3 selected | y 556, Cut 2 selected |
| 1000 | y 511, Sketch 3 selected | y 522, Cut 2 selected |
| 1320 | y 477, editing Sketch 4 | y 488, editing Sketch 4 |

At both narrow widths the editor closed. The two bars were “Sketch 4: 1 closed outline. Its feature uses this sketch. Selected Sketch 3” or “Sketch 4: 1 closed outline. Its feature uses this sketch. Selected Cut 2”, each alongside “Sketch 4 is fully constrained”. No other editor or dimensions opened. At 1320 the opening words remained.

All three widths kept Name “Sketch 4” in the part for the following whole tool receipts. No late opening followed.

- “Fillet: click the edges. Return takes every edge of Part 1. Edit Sketch cancelled. Another tool is active”
- “Click a flat face or a plane to start a sketch on it. Edit Sketch cancelled. Another tool is active”
- “Pick the first point to measure. Edit Sketch cancelled. Another tool is active”

Escape restored “Sketch 4b” to “Sketch 4” with “Checking support edges for Sketch 4. Esc cancels. Edit cancelled”. Over the menu it gave “Checking support edges for Sketch 4. Esc cancels. Menu closed”. In each case the next Escape gave “Edit Sketch cancelled”. Sketch 4 remained selected and closed after delivery.

## 3. First edits and recovery

I used the toolbar, double clicks on bare row and name, sketch and feature menus, and Hole Edit points. After changing Extrude 1 from 20 to 22 all six guide releases waited with “Checking support edges for Sketch 3. Esc cancels”. The first five opened in Pick. The Hole opened with “Point: click to place a point. Each point is a hole position. Finish Sketch drills them”. I switched it to Pick for the release.

- All six showed 1,200 mm² and “Length 2 = 100 mm (reference)”. Selecting Line 5 and releasing gave “Released the curve. It can now be edited in the sketch.” All saved Point 2 at (22.5, −6) and only `[[6,7,5]]` remained referenced. The five Extrude 3 rows read “100 x 12 x 3 mm, volume 3600 mm3”. The Hole replaces that extrusion.
- In six fresh runs I chose Dimension and clicked (825,519), (644,412), (395,645). All saved `diameter_to_line` from Point 2 to Line 7 at 75. The five extrusion volumes were again 3,600. My first calibration missed Point 2 and made no dimension.
- Stair, all six routes before and after changing 300 to 302. The first five released “Point on: Point 5, Line 1” in Sketch 4 and saved Point 1 Y at 150 then 151. Hole uses Sketch 3. Releasing “Distance Point 1 to Line 1 = 15 mm” saved Point 2 X at 125 then 126. All changed cases waited. The original Hole was already open at first read.

For recovery I inserted the table’s 200 mm all-edge Fillet on Cut 1 and directed both references to item 8. Asking at file opening, immediately after changing the upstream height, and after seeing the recovered stock gave 22.5, length 100 and 3,600. With only `7fe954fa` reversed, both early windows showed Point 2 at (−5, −6) and “Length 2 = 45 mm (reference)”. My first click at x 500 missed the shortened line. Picking it at (822,586) and releasing saved only `[[6,7,8]]`, length 45 and “45 x 12 x 3 mm, volume 1620 mm3”. The waited control gave 3,600.

| Neighbor | Window and saved result |
|---|---|
| Chamfer 200, off-body Hole | Each failed. Early and waited releases gave 22.5 and 3,600. |
| Shell 200 | Early release after the height change gave 22.5 and 3,600. Original file after recovery refused as below. |
| Cut with a distant Box | “The cut removes no material.” No failed row. Both releases gave 22.5 and 3,600. |
| Suppress and unsuppress Fillet | “Fillet 1 suppressed”, then “Fillet 1 enabled”. Release gave 22.5 and 3,600. |
| Roll Back before Cut 1 and Roll Forward | Returned to the whole part. Release gave 22.5 and 3,600. |
| Fillet and Chamfer both 200 | Both failed, showing Cut 1. Release gave 22.5 and 3,600. |
| Reduce that Chamfer to 1 | “Sketch 3: Extrude 1 edge (Line 1 / end) is gone. Click the lost curve, then press Delete to remove it”. Releasing the picked length removed a relation, both curve references remained, no extrusion volume. This is a lost-edge case. |

### Shared faults and limits under N-322

**A. Cancel, recover, re-enter writes unchecked geometry.** Change 20 to 22 on the all-edge fixture. Request Sketch 3 and press Escape while the first bar still says “Checking support edges for Sketch 3. Esc cancels”. Wait in the part for “Edit Sketch cancelled” and the failure report naming Fillet 1 and “Showing Cut 1”. Ask again. “Pick: click an outline to edit it” opens with the 45 mm reference. Point 2 at (692,519) reads −5, −6. Select Line 5 at (822,586), Release Reference, Finish, Save. The release reports success and saves length 45, Point 2 X −5 and volume 1,620. Selecting Sketch 1 instead of Escape also reproduced it.

In three more early cancellations, Dimension on that point, Line 7 and the far side gave “Diameter 1 = Ø20 mm. Sketch 3 has 5 degrees of freedom left. Point 1 can still move”. Each file stored 20. The still-referenced extrusion read 3,600. A later cancellation after recovery had already arrived gave 75. Leaving the request live or repeating it live gave 22.5 and 3,600 on release.

On `main`, leaving by Finish or selecting Sketch 1 during recovery and reopening also saved 1,620 or Ø20. Escape there stays inside the editor and I got 1,620 there too. This is a shared wrong part. The branch’s changelog says the rebuilt edges are checked and omits this exception.

`replies.rs:180` rechecks only a live request. After cancellation, `combine.rs:859` still sees an OnPlane submission and `refresh.rs:628` skips another projection. My private `again.diff` delivered recovery between cancellation and re-entry. It recorded projection present, pending false, final true, unchecked false, then failed on saved −5 versus 22.5 at `editor_entry/tests.rs:656`. Invalidate the pre-recovery projection even without a live request. Evidence includes `retry*.txt`, `diamretry*.txt`, `w/retry-escape-release/` and `w/q1-escape-diam/`.

**B. Named edge and Shell.** With Fillet edge [50,0,20] after recovery, Point 2 showed 22.5. Release said “The edit changed more than this sketch, and was not made.” The parsed document equalled its input and the body remained 3,600. The failed Shell gave the same refusal. Both refusals reproduced on `main`. Changing the height first allowed release on the branch. I found no lost work in the refusals and no specific changelog entry for them.

## 4. N-402 and rule-outs

The cylinder helper supplied a local mesh without a display worker. The diff adds worker, gate, document refresh, answer delivery and Signal, plus a focused test. Neither the 294 nor the 70 expectations changed. Both original tests passed. On copies of the by-hand cylinder and its Hole variant, all six routes had the editor before the first click. At (882,490) five said “Selected Circle 1. Press Delete to remove it” and Hole said “Point added: 2 coincident”. I also tried the centerline. No missing public route found.

I applied one diff at a time with `git apply` in a private HEAD archive and reversed each. All runs below exited 101 on content, 0/1/0 passed/failed/ignored except viewport 0/2/0. T, W and E lines are in `editor_entry/tests/transition.rs`.

| Change | Failing assertion | Seconds |
|---|---|---:|
| Tree mode reset removed | T 133, 6 red, AnswerHere still double | 38 |
| Tree identity removed | T 133, 4 red, moved row opened editor 3 | 13 |
| Swallow genuine doubles | T 133, 2 red, only “Selected Sketch 1” | 10 |
| Extra reader | sources.rs 347, object_list.rs 3 tokens versus 1 | 8 |
| View identity, viewport | sketch/tests.rs 1009, 4 red and parts/tests.rs 814, 3 red | 5 |
| View identity, document | T 471, 3 red, moved label doubled | 15 |
| Wait in tool receipt | W 341, 4 red, Checking survived | 12 |
| Selection before tool | W 341, 3 red, wrong reason | 11 |
| No prefix | editor_entry/tests.rs 491, WAIT absent | 7 |
| Prefix omitted from nonempty text | bar_fit.rs 27, Plane disagreed at 640 | 8 |
| Drop prefix after Fit | W 341, live request showed Fit alone | 10 |
| Joint Escape | E 201, 8 red, menu ended request | 16 |
| No projection recheck | editor_entry/tests.rs 399, −5 versus 22.5 | 10 |
| No cylinder delivery | poses.rs 637, None versus editor 2 | 9 |
| My extra fault, repeat cancels | editor_entry/tests.rs 344, all 30 Twice cells red | 252 |

## 5. Tables and adjacent probes

- **T, 41.** Row/name come from Entry filtered to two, by seven test changes. The document view has three targets by four changes. These 26 check whole internal status, action, selection, editor and saved snapshot. Expected words and IDs are hand-written. Unchanged means equality with the starting snapshot. The remaining ten sketch and five inspection cases use test lists and check emitted actions only. Injected counts, removed rows, synthetic presses and placed label plates cannot establish native capture, wrapping, scrolling, hit order, redraw or reply timing.
- **W, 27.** Four from Tool::ALL, 14 deduplicated pickers from TOOLBAR_COMMANDS, five End::ALL cases, four live/answer controls. Full internal strings, hand-written except path and punctuation. Only four picker cells press buttons. I pressed all 14. On the consumed sketch the other ten gave selection or operand instructions and kept the wait. With Extrude 3 removed, “Building Extrude Cut. Edit Sketch cancelled. Another tool is active” led to “The cut removes no material. Move the sketch onto the body.” Revolve started then refused the axis. Extrude created a saved Extrude 3 and reported the edit. Direct picker starts skip these paths.
- **E, 10.** Five test layers by one or two Escapes. Whole hand-written status before settlement, field, dialog, request, later editor and initial JSON compared. My menu over typed Name over request took three Escapes in order, including when I put the text in after opening the menu. Delete gave the live prefix plus “Delete cancelled. Nothing was deleted”. Escape with the answer ready under J prevented opening. Starting Fillet ended entry before its Value field could overlap it.
- **Entry, 276/300.** Entry and Answer are production enums with generated test lists. The ten orders are test-defined. The 24 exclusions are six routes by Free/Rolled by Preview/Recovery. Free has no followed support to answer and rollback excludes the row. These are exclusions of a current required support answer. A free sketch can still request visible pick geometry. The table prints reasons and checks counts, without proving no incidental mail exists. Waiting, cancellation, lost and rolled words use fragments, opening uses a prefix. Only Solved reaches hand figures, with different orders testing diameter, distance or release. Picks are injected and figures read from geometry, snapshots and mesh. Cancellation returns before re-entry.
- **Readers.** The guard strips comments and strings and counts five exact tokens per Rust file under app/src. A viewport reader escapes it, as does changing the predicate in place with unchanged token counts. I found no third independent production counter. Tree consumes a matching pair at count greater than one. The view requires count exactly two, compares body/part/tool, label or snapped point/placement within reach, and can reuse a label while plates are empty. A tool change clears target alone. After a Line click, two Escapes and two quick presses at (831,490), both builds selected Line 2 twice without focusing Value. A fresh pair focused 12. The counters differ on a third tap.

In `side.txt` I held J for many part actions to separate input from entry. A triple requested once. A drag or W broke the pair, and the third press after W paired on the tree. On main the second after W opened. Undo, rename, Rebuild and Shift or Cmd on one press could still pair on the same row. Main also paired after Undo, Rebuild and Shift. Rename varied on main. A field double click replaced only “Sketch” with “Plate”, leaving “Plate 3”. Fit twice fitted twice, background cleared selection, and Finish/re-entry did not carry a double. At 483 I read “Checking support edges for Bracket support sketch fo…ing flange. Esc cancels”.

Selecting Extrude 1, Sketch 1 or a face ended entry with “The selection changed”. Asking through Sketch 1’s menu switched the request and opened Sketch 1. Edit again shared it. Edit points then Edit Sketch retained Point. Return saved Sketch 3b, Undo/Redo saved 20/22, hiding Part 1 saved false. Each named the part edit. Fit, orbit, Save, Cmd-S, views, display modes, Section and Rebuild kept the wait. Roll Back said “There is no body before Sketch 3. Select a later feature”. Primitive and new sketch commands reported edits. Unfocused digits 3, held 4 and 7 left Pick empty. A focused Name kept both digits and saved Sketch 3b47.

Inside, Undo and Redo refused a click with “Checking support edges: the sketch can be changed when they are checked”. The fourth read’s refused-press difference remains, 18/5,400 in control and 12/3,600 after refusal. Redo retained 14/4,200. My Return reached the editor after checking and committed 14, so I did not reproduce the refused-key difference. The test-only `edit_sketch` remains. I counted 36 literal method calls in 12 files. These are stage 3 matters.

## 6. Runs and limits

All cargo runs used release, offline and both thread limits at 4. Seconds came from `date`. Full commands, filters and exits are in `ledger.tsv`. A means `cargo test --release --offline -p solid`, B adds `--bin solid --`. Every row below exited 0.

| Command | Passed/failed/ignored | Seconds |
|---|---|---:|
| A --no-run | build | 4 |
| cargo build --release --offline -p solid -p solid-remote-client | build | 2 |
| B editor_entry:: | 16/0/0 | 306 |
| B edit_gate:: | 21/0/0 | 1,083 |
| A -- fields:: | 53/0/0 | 125 |
| A -- bar_answers:: bar_fit:: bar_history:: finish::reach_table:: tests::toolbar_wrap:: | 43/0/0 | 693 |
| A -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines:: | 40/0/0 | 105 |
| cargo test --release --offline -p solid-viewport | 142/0/0 | 1 |
| tools/gate/demos.sh demos/v0.{3,5,8,10,12,14,17,19,22,28,31,33,34}.sh | 13 passed, 0 did not | 618 |

The same build command in the reverted and main archives exited 0 in 228 and 238 seconds. B with `bs_reenter_after_cancelled_recovery` and `bs_escape_while_save_owns_status`, each with `--nocapture`, exited 101, 0/1/0 each, in 14 and 11 seconds. Build warnings included makepad_os and an unused test variable.

**Not run or not established.** Whole app, volumes, remaining demos, independent model/engine suites, merged head, all 300 orders on windows, all recovery variants by all routes, an actual scrolled list, touch, native keyboard/IME, file panels, close during work, worker death, exact same-dispatch Escape and answer, the interval before first redraw, every command at every width, a feature Size field simultaneously live with entry, all late outcomes after each toolbar refusal, every BH variation and the third BH remote-only fault. No full main matrix. The early recovery windows used observable UI order, without a worker trace. The private test controlled delivery.

**End state.** `git status --short` empty at `546a5611`, diff checks clean, no commits. Private app and viewport sources compared equal after restoration. All 223 directly driven windows, 195 branch, 23 main and 5 reverted, ended through remote quit with exit 0 and were individually confirmed gone by pgrep. The demo gate managed its own windows. No review process remains running.