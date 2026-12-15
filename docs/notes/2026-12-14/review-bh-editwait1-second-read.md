# Review BH of `editwait1`, the second read: the reviewer's report (Codex, gpt-6.3-astra, session 01a27579), 2026-12-14 16:40 to 17:16, trial `e5023207`

Saved by the architect from the reviewer's last message and the second-read part of its report file, unchanged. The evidence named is in the reviewer's folder `second/`; its scripts, outputs and tables (not its 333 window folders) are copied to `review-bh-evidence/second-read/`, with the three parts of finding 1 and two pictures.

## Last message

Not clean — a refused pick can change the saved part. Refusal also loses typed Properties values and changes how a Line retry is interpreted.

[Full report, Second read](/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-editwait1/report.md#second-read) · [Evidence]( /private/tmp/claude-501/s/283008210176/scratchpad/codex/review-editwait1/second/)

**All three blocking findings belong to “a refusal changes something.”** This warrants a fresh engineer under N-103.

- A refused Horizontal on Line 7 followed by an accepted Horizontal on Line 10 saved both relations. The triangle moved and the built body's centre changed. Fix also retained refused picks. Retrying the same pick lost relations, Mirror and Fillet.
- Properties discarded a typed 14 on refusal. Return after checking left 12 mm and 3600 mm³ against the control's 14 and 4200. All 19 toolbar retry comparisons produced different files.
- A refused closing click counted toward a double-click. The immediate Line retry saved eight curves and 3600/4200 mm³ against nine and 3675/4275. Instrumentation confirmed the tap history.

**Original repairs.** All twelve keyboard replays matched their delayed controls. Rolled-back sketches gave the prescribed sentence and three byte-identical Saves. Roll Forward restored 22.5 mm and 75269.425 mm³. The ninth door held. The seven original lines passed from Undo/Redo, including five byte-identical refused Saves.

**Independent removals**

| Removal | Content failures | Seconds |
|---|---:|---:|
| Early key guard | 14/28 | 352 |
| Rolled state | 41/258, 3/15, dedicated rollback test | 236 |
| Ninth door | 2/258 | 214 |

The additional controller sweep covered 999 cases across 37 states. Of 974 refusals, one lost field state. Real windows exposed the earlier pick and tap handling.

No further unchecked opening or permanent refusal emerged through rollback, suppression, reordered cuts, history or repeated reopening.

**Main apart.** Both builds accept 5 mm after an explicit upstream failure, permitted by N-331. Both also retain a stale stationary hover cue after checking. This separate display defect and the refusal findings make the changelog incomplete.

**Runs** — all passed. Edit gate 8/249 s, guards 34/113 s, sketch tools 277/142 s, Save 6/89 s, dimensions 86/1 s, unchanged demos 34/1366 s.

The whole app crate was omitted as requested. The engineer reports no failures in 11,692 s. Other omissions and discarded probes are itemized in the report.

All 332 reviewer windows quit and were confirmed gone. Clean worktree, no commits, no remaining processes.

## Second read

Not clean — a refused pick can change the saved part. Refusal can also discard typed Properties text and turn a Line retry into a double-click.

BH, 2026-12-14, trial `e5023207` (parents `4fcb998a` and `1cad8f46`). All evidence for this read is relative to [second/](second/). I reviewed and tested the release binary. No repair or commit. These are **the same class, “a refusal changes something”** (N-343 rule 1), including the click history that changes the next gesture. This is a further finding in that class for N-103 and calls for a fresh engineer. I found no further case of the gate opening without a checked answer and no new class of blocking fault. The exceptions about a failed answer and the hover cue are below.

### What goes wrong in the trial

1. **A refused relation can change a different edit.** Copy [this input](second/windows/body-different-False/input.solid), Edit Sketch 3, wait for the support, change Length 1 from 12 to 14, Escape to clear the picks. Choose Horizontal with no selection, then Undo. While checking, click Line 7 of the small triangle (570,345 at 1320×900). Read “Checking support edges: the sketch can be changed when they are checked”. Once ready, click only the separate Line 10 (653,386), Escape, Finish Sketch, Save. For the Redo case, undo the height change and wait before Horizontal, then use Redo in place of Undo. The delayed controls omit only the Line 7 click.

   | History | Horizontal curves written after refusal | Control | Extrude 3 centre after refusal (mm) | Control centre (mm) | Volume both (mm³) |
   |---|---|---|---|---|---|
   | Undo | 7 and 10 | 10 | (−27.439, 0.771, 41.5) | (−27.476, 0.878, 41.5) | 3675 |
   | Redo | 7 and 10 | 10 | (−27.447, 0.663, 41.5) | (−27.48, 0.754, 41.5) | 4275 |

   Point 9 moves from (−33,45) to (−30.962422,35.191312). Volume alone misses it. See [refusal](second/windows/body-different-False/refused.png), [saved part](second/windows/body-different-False/saved.solid), [control](second/windows/body-control-False/saved.solid), both volume frames, `solid-effect.py`, `body.out` and `check-results.txt`. Clicking Line 7 again instead toggles it off and saves neither relation. With Fix, a refused Point 9 and later Point 10 fix both. Return alone after the answer fixes Point 9. Without another input, neither Fix nor Horizontal writes anything (`retained.out`).

   In `app/src/actions.rs:709–755`, `sketch_pick` changes the selection through `select_sketch` before `complete_sketch_pick` calls the gated `apply_sketch_picks` in `sketch_ui/picking.rs:234–263`. The gate sees the already changed picks. The table sets picks itself before applying. It misses the originating click. With the command active across Undo and the first pick made during the check, retrying the refused completing pick lost Horizontal, Vertical, Coincident, Equal, Parallel, Perpendicular and Midpoint. Fix failed on its single pick. The delayed controls saved eight constraints against seven. Valid line and circle Tangent, Mirror with the vertical axis and Fillet at a closed corner failed too. The controls added Tangent, created one linked curve and rounded at 1 mm respectively. See `pick-aim.out`, `paired.out`, `accurate.out` and corresponding `windows/aim-*`, `pair-*`, `accurate-*`.

2. **The Properties value in hand is lost.** On both marked and large, open Edit Sketch 3 immediately, choose Length 1 = 12 mm, replace 12 by 14 and press Return or numpad Enter while checking. The refusal restores 12 and focus leaves the field. Once ready, the same key answers “A line outline needs at least three corners”. Save keeps 12 and the body at 3600 mm³. In a control that types during the check and presses Return once after it, the saved length is 14 and the volume 4200, byte-identical to entering after the check. See `field-repeat.out`, `field-more.out`, `windows/field-marked-redo/{input,opened,retry}.png` (here “redo” means retry) and the `wait` and `late` controls. This happens with an explicit submission and a visible refusal, beyond the already documented line-click blur. `commands.rs:38–84` handles focus and refreshes the document for the field answer even when `fields.rs` refuses it. The large-sketch worker guard prevents an early write, but the pending text still disappears.

3. **The first click survives in tap history.** With the three Line corners in the key replay below, click the first corner during the check and click there once as soon as the check ends. The refusal leaves the draft visible. The next click says “Kept as an open path” and saves eight curves and 3600/4200 instead of the control's nine and 3675/4275. Path closed correctly. With two Line corners and 19 in Size, the retry by click also drops the segment and its 19 mm driver. Return retains and applies 19. Compare `windows/tools-SizeClick*`, `tools-Typed*` and `loss-trial-*-Line-click*`.

   In a restored private source copy I added only a diagnostic print immediately before the click guard (`trace-build.py`). Both histories logged the refused tap as `double=false closed=Some(6)`, the retry as `double=true closed=None`, and the delayed control as `double=false closed=None` at (−33,45). The uninstrumented trial gave the same saved geometry. See `trace-click.out`, `windows/loss-trace-*/app.log`. The viewport uses the tap count (`crates/viewport/src/view/events.rs:184` and `drag.rs:314`), then `actions.rs:311–322` takes the Line double-click path. The test injects `double: false` in `edit_gate/tests.rs`. This finding concerns an immediate retry within the double-click gesture.

### Replays

* `keys.out`, `check-results.txt` — all twelve key cases got the sentence, retained the draft and matched the delayed file byte for byte. Each cell below gives saved curves and volume in mm³. Escape and Return have different intended effects across tools.

  | Tool and key | Undo | Redo |
  |---|---|---|
  | Line Return or numpad Enter | 9, 3675 | 9, 4275 |
  | Line Escape | 8, 3600 | 8, 4200 |
  | Path Return or numpad Enter | 8, 3600 | 8, 4200 |
  | Path Escape, cancels after the check | 6, 3600 | 6, 4200 |

* `rolls.out` — before Cut 2 immediately, after a completed check, and back before Cut 1 in the same part, opening and editing said “Roll forward to change Sketch 3: its support edges are checked when it is built”. No early distance. All three Saves matched their canonical input byte for byte. Finish Sketch, Roll Forward and re-entry gave a 22.5 mm driver and Cut 2 at 75269.425 mm³ each time. Reopening the saved rolled file restored the full tree and the same result. Rollback is transient.
* `keys.out`, `heavyfield.py` — the ninth door held on large. Return and blur left 12 and 3600 while waiting. Selection can replace the blur receipt. The delayed edit reached 14 and 4200. The table and independent removal now exercise the worker.
* `seven.out` — the hardest start, Width 45 to 100 in the window, Undo, Redo and Edit Sketch immediately. Five attempted edits got the sentence and all five Saves matched their no-attempt controls. Without picking again the label became 100 mm, Line 1 and Width 100, Point 2 (22.5, −6). Both distances saved 22.5, the guide diameter 75, both releases kept the 100 mm edge and built 3600 mm³.

### Each removal alone

`remove-alone.py` applied my own isolated changes to a private archive with its own target and restored each source. See `rule1.diff`, `rolled.diff`, `worker.diff` and the matching outputs. All three test runs exited 101 on content.

| Removal | Failures | Content | Wall seconds |
|---|---|---|---:|
| Early key guard in sketch_key | 14/28 drafts | Both histories, both tools, Escape/Return/numpad Enter, plus Path TypedSize twice. Empty draft, Line Return six curves and 3600 for nine and 3675, Redo 4200 for 4275. | 352 including build |
| Rolled rows in support_unchecked | 41/258 input cells, 3/15 figures, dedicated rollback test | All rolled input rows except Picks and LargeField. Release written, Ø20, 45 and (−5, −6) exposed, separate test wrote 5 mm. | 236 |
| start_dimension_edit guard | 2/258 | Opened LargeField and Upstream LargeField both wrote Length 1 = 14 with Point 2 still at x = −5. | 214 |


### What else can be in hand

I read the tool, command, relation, copy, part-action and key lists in `app/src/edit_gate{.rs,/tests.rs}`, the live drawing and the pick sessions in `sketch_ui.rs`, `sketch_ui/picking.rs` and `actions.rs`. An Arc is armed within the Line gesture. `sketch_key` names exactly Escape, ReturnKey, NumpadEnter, Backspace, Delete and KeyA. The extra feature-pick handler uses only the first three. There are **no handled keys outside KEYS** (`check-results.txt`). A arms an arc, Backspace takes back a corner, and Escape with Size text takes back that text first. These are allowed actions. Escape also cancels a pick session or Dimension separately.

* `tools-hands.out` and `windows/tools-*` compare 19 early actions to delayed windows. All got refusals. Line at one corner, Rectangle, Centre Rectangle, Circle, Centreline, Slot at each stage, Arc before and after its through point, joined arc, Path, Trim, Point, Dimension, Pick, a selection attempt, Size by Return and drag had matching saved bytes. Size by click differed as above. Trim and Point have no suspended first corner. The original selection attempt hit empty space on its second click, so I repeated with two verified selected lines below.
* `before-undo.out`, `before-extra.out` — the Dimension pick of Line 2 made before Undo survived. The refused axis click, then the same click after the answer, saved 22.5 just like the control. A relation's first pick made before Undo can be cleared by **Undo itself**, leaving the tool ready for a first pick. I therefore also made picks during checking. Picking is allowed until the completing click. Convert and Replace already gathering a support pick at Undo can give “No support edge here” and “Pick one replacement support edge” while no edge is available. The retry after the answer worked and saved identical files. This is a qualification to the single-sentence claim for a command already in progress.
* `paired.out` and `accurate.out` — with Line 7 and Line 8 selected by Shift, Fix, Delete and Equal were refused, the two picks remained, and the retries matched. Fix needs points, Delete removed both lines and Equal added the relation. Row, Ring with the actual origin, and Offset with a signed distance matched the controls, creating one, three and two linked curves respectively. Their explicit Return differs from a pick that applies immediately. The latter accounts for the Mirror, Fillet and relation findings.
* A begun drag of Point 9 to (−26,49) kept the drag and height 14 through an Undo request. No check could be started by Undo with it down (`early-dragFalse`, `State::accepts_commands` and `replies.rs:137`). A new drag begun during a check was refused and a fresh drag matched the control. An earlier drag probe orbited the view and is excluded.
* With 14 typed into Properties, every one of 19 toolbar actions got the sentence and reverted to 12. `field-commands.out` repeated the **same command** after the answer, alongside 19 controls pressing it only after the answer. All 19 files differed. The ten relation/Dimension commands, Fillet, four copies and three part actions left 12 against 14. Delete removed the driver in both, but Point 2 remained at y = −6 against −7. See `command-breakdown.txt`. `field-more.out` separately retried by Return.

### Support and figures

* On the last built row, with the bar immediately below Sketch 3 before Cut 3, the pending figures were masked. The answer redrew 100 and (22.5, −6) on its own. A ninth point saved on that pose. The same held after rolling forward, with the source hidden, with the two upstream cuts in either dependency order, with either upstream cut suppressed and with consuming Cut 2 suppressed. For the order comparison I built two input graphs. See `support.py`, `support.out`, `notices2.out`, [bar position](second/windows/support-below/entry.png) and `windows/support-*/attempt.solid`.
* Both roll commands while editing answered “Finish the sketch first”. No in-editor bar move was available. Finishing, rolling forward and reopening worked without an extra pick. Three visits saved 9, 10 and 11 points. On the separate-part file, switching to Sketch 3 ended the rollback over Cut 1 and requested a check. The plain rolled Sketch 2 took a third point, and a rolled Sketch 3 without links took a ninth on its own 45 mm geometry. No permanent refusal found (`support-extra.out`).
* Roll Back then Undo or Redo outside the editor changed the prior height while leaving the bar. Both a stored 45 and a stored 100 were masked, the Point edit refused, eight points remained. Undo inside ran into the sketch visit boundary. Finish and Roll Forward restored editing. Rolling back after the failed support also masked the pose and kept eight points.
* `edge-again.out` — after a final missing-edge answer, Release removed the link and kept the available 45, Replace bound to 100, and Delete removed Line 5, one relation and one dimension. This is the repair path allowed by N-331.
* The reference label, line and point in Properties, rectangle and point fields, ordinary selection bar, Measure and tree notices showed no old pose numeral in the closed frames. Measure left sketch picking active. The visible 12 is a driver. On rolled rows the panel can instead say “Rolled back. Roll Forward to measure this feature”. See `windows/label-marked2/early.png`, `rollback-fast/{entry,point,measure}.png`, `notice2-undone/measure.png` and the UI text alongside. The drawing-tool cue is the exception. On a rolled row it showed Line 2 at (−5,3) while the pointer was there, and the click got the roll-forward sentence (`cue.out`).


### Independent controller sweep

I appended `matrix.rs` only in the private archive, ran the four diagnostic test functions and restored the file. The [per-input table](second/matrix.tsv), [counts](second/matrix-summary.txt), `matrix-first.out` and `tabulate.py` are the evidence. Four harness functions returned successfully in 870 s including build. The harness records discrepancies without failing the process. It recorded **one discrepancy**.

The 37 states included all ten tools, extra Line, Slot, Path and Arc stages, typed Size, several selected items, a pending Properties field, each relation and copy session, Fillet, Convert, Replace and a drag in progress. I held the real nested answers, set up each hand with the test's temporary opening, then crossed it with the applicable commands, pattern applications, clicks, drag start, keys, size, pick application and field commit. I compared the held state and serialized document, released the answer, retried and compared to an independent control. Separate documents have different revision numbers. Raw `retry=false` includes this difference. The summary compares whether a session belongs to its current document revision, removing only the independent serials. The document comparisons are exact.

* 999 cases completed. Of 974 refusals, 973 kept the tracked state and matched on retry. The Dimension field in Properties went from 14 to 12 and the retry's document differed. Of 25 without a gate refusal, 23 were commands blocked before dispatch by an active drag, one was Delete passed to the Dimension tool and one was Escape clearing Size text.
* This checks controller dispatch. It does not reproduce native focus loss before dispatch, the selection change before an automatic application, or the tap count supplied by the viewport. These explain why real windows caught more. Synthetic states record the tool, picks, session, pending copy, replacement and drag flags, draft, Size, displayed driver, source pick count and revision. The serialized document here is the document immediately after the action, before any later Finish or Save.


### Main comparison and classification

I built the actual first parent `4fcb998a` offline from a second archive. Two distinctions matter for N-322.

* **A final failed answer is different from no answer.** I moved the tool outside the stock and used intersection for Cut 1. After the failure, the tree named the failed Cut 1, Sketch 3 waited for Cut 1 and the hint said an exact support body was needed. Both builds showed the stored 45 and x = −5 and accepted a distance of 5 on that geometry (`support-extra.out`, `baseline.out`, [trial](second/windows/extra-failure/saved.solid), [main](second/windows/main-failure/saved.solid)). There is no successful 100 mm support in that state. This is a pre-existing limitation of editing after a failed check, which N-331 expressly permits for repairs. I did not count it as opening without an answer or claim the resulting distance represents a solved support.
* **A stale cue after the answer is a display defect**, distinct from both N-343 classes. In marked, choose Line while checking. Hover over Point 2 or Line 2 and leave the pointer still until the tree and area settle. [The trial bar](second/windows/trial-calibrated-pointFalse/final.png) still says Point 2 at (−5, −6), though that point is now at (22.5, −6). A click without another move ties to Line 1. [At the second target](second/windows/trial-calibrated-lineFalse/final.png) the bar promises Line 2 at (−5, 2), but a click takes the circular support at (−4.642, 1.857). Moving the pointer updates the cue. Each early and delayed pair on each build saved identical bytes (`stationary-alt.out`, `landings.txt`). No refused input was needed. The same cue comes from main's existing hover path. The branch's new `edit_gate_opened` refreshes the selected words for the checking sentence or “updating...”, leaving these earlier words alone (`edit_gate.rs:200–211`, `replies.rs:246`). I report this separately as a pre-existing hover fault and a limit on the branch's law 4 claim. The refusal failures alone hold the branch.

### Changelog for v0.34.6

The support hint, the ordinary masks and redraw, the numerical examples after a successful check, the two history waits, the key repair, the rolled-row explanation and the missing-edge repairs held. The sentence about losing nothing, keeping picks, and doing the same thing on retry is false. The closing Line example needs to distinguish the key from a quick repeated click. “Still open” correctly describes focus loss by clicking a line but misses explicit field submission and toolbar focus loss. Its hover note should include rolled rows and a stationary pointer after the answer, even when the next click takes a different edge. An already active Convert or Replace can give a missing-pick prompt instead of the checking sentence. A failed upstream build permits non-repair edits using the stored geometry. The outside-label, later-feature, normal sketch-only and exit descriptions agree with the first read within its coverage. I found no endless refusal. The text is still under the existing changelog heading on this trial. I treated it as the proposed v0.34.6 piece.

### Runs and limits

Wall seconds from `date` in `times`. All Cargo invocations and the demo gate had both thread limits set to 4. The release trial build took 7 s, the main comparison build 195 s. All requested filters passed, 411 tests in those runs.

| Trial run | Passed | Failed | Seconds |
|---|---:|---:|---:|
| edit_gate:: | 8 | 0 | 249 |
| Source guards, all seven filters from common-rules | 34 | 0 | 113 |
| sketch_tools:: | 277 | 0 | 142 |
| visit::tests::savehand | 6 | 0 | 89 |
| dimensions:: | 86 | 0 | 1 |
| tools/gate/demos.sh unchanged | 34 | 0 | 1366 |

`trial-runs` records the commands, `demos.out` the stock verdicts. v0.31 passed with its observable “Pick a support edge or face” wait. `keys.out` covers 35 windows in 100 s, `rolls.out` five in 14 s, `seven.out` thirteen in 27 s. The other individual runs, including the two 12 s trace steps, are in `times`. The automated assertions in the three isolated removals failed as intended. A separate whitespace check against the first parent flagged a new blank line at EOF in `app/src/edit_gate/tests.rs:1014` (`whitespace.txt`). Left untouched.

**Probe limitations and discarded attempts.** Two early large controls attempted Save during “Solving sketch” and failed the script's assertion. I reran them waiting for that answer. The first notice script looked for nonexistent Cut 2 on the separate-part fixture after saving and exited 1. The corrected six cases are in `notices2.out`. Initial point coordinates, an orbit, open-corner Fillet, line-only Tangent, and missed axis or centre clicks were exploratory. The later aimed probes supply the comparisons. `stationary-main.out` needed a separate Line re-selection after capturing each stale panel because main kept the reference row at 45 despite the final area (`reselect.out`). For the reported stationary comparison I reran both binaries without that intervention, waiting on the support hint, area and tree in `stationary-alt.py`.

**Not run on this read.** No whole app crate as requested. The engineer reports 1356 + 2 + 5 passed, four ignored, no failures in 11,692 s on `1cad8f46`. The trial differs only in documentation, including DECISIONS and ROADMAP besides the changelog and notes. No model or engine tests, volume gate, old-tag replay, earlier failure repetitions or first-round removals beyond the three requested. I did not repeat the two easier starts, the full earlier worker-order and heavy-load probes, outside-label edit, ten-line run, later-depth change, every exit or the separate immediate demo step. No actual in-editor rollback, live reorder gesture or check begun mid-drag was available in these paths. I did not exercise every synthetic combination on a GPU window, every possible text/selection, pointer timing or modifier, nor every history direction for every side case. No native panels or system input.

**Closeout.** 332 directly driven hidden windows including controls, diagnostics and main, all 332 remote quits confirmed per PID, final intersection with running Solid PIDs empty (`close-summary.txt`, `final-pgrep.txt`). The demo gate managed its own windows under N-343 and removed its cases. All run sessions collected. No worktree added. The private source matches the trial after restoration (`archive-diff.txt`). I cleared only the two private Cargo target directories. Trial status empty, nothing of mine running.
