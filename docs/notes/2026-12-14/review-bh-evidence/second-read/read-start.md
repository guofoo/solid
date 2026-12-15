
## Second read

Not clean — a refused pick can change the saved part. Refusal can also discard typed Properties text and turn a Line retry into a double-click.

BH, 2026-12-14, trial `e5023207` (parents `4fcb998a` and `1cad8f46`). All evidence for this read is relative to [second/](second/). I reviewed and tested the release binary. No repair or commit. These are **the same class, “a refusal changes something”** (N-343 rule 1), including the click history that changes the next gesture. This is a further finding in that class for N-103 and calls for a fresh engineer. I found no further case of the gate opening without a checked answer and no new class of blocking fault. The exceptions about a failed answer and the hover cue are below.

### What can go wrong in the shipped interaction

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

