# barfit2, stage 2 (the repair): hand-back of the engineer (Codex, gpt-6.3-astra, session 01a27370), 2026-12-14 05:12 to 06:05, head `9f52daeb`

Saved by the architect from the engineer's last message and its report file, unchanged (the report continues stage 1's; its links are to the session folder). The table of the 177 cells before and after and four frames are kept in `barfit2-stage2-evidence/`.

## Last message

**barfit2 is complete** at `9f52daeb`. The worktree is clean, all commits are local, and nothing of mine is running.

[Full report, including stage 1](file:///private/tmp/claude-501/s/283008210176/scratchpad/codex/barfit2/report.md) · [All 177 failing cells before and after](file:///private/tmp/claude-501/s/283008210176/scratchpad/codex/barfit2/stage2/before-after.tsv) · [Frames](file:///private/tmp/claude-501/s/283008210176/scratchpad/codex/barfit2/stage2/frames/)

The status now gets its full three-line fit first. The readout follows N-330’s placement and whole-token rules. Its complete text survives resizes and face answers.

### Verification

| Check | Result | Seconds |
|---|---:|---:|
| Original code with new tests | 177 cells failed | 36 |
| Both bar modules | 16 passed, 1,896 cells green | 19 |
| Filtered app crate | 1,277 passed, 0 failed | 1,690 |
| Hidden release windows | 14 windows, 78 frames | 19 |
| All demos | 34 passed | 699 |

**Each repair was independently ruled out.** Restoring the sibling layout failed 173 cells, the last-drawn width failed 7, and arbitrary glyph cuts failed 48. Six glyph cuts changed “14” into “1…”.

All three number windows now end safely at “holes…”. The w200 status is visible at 640 and 900. The marked failure is complete at 900, and the tangent warning's status is complete at 1320. The constrained drag retained its canvas rectangle throughout.

The changelog records the wrong digit on v0.34.4 and both remaining issues.

The app run skipped `refresh::tests::health_table`, `refresh::tests::orders` and `refresh::tests::meanings` as requested. Four tests retained their ignore marks. No separate volume, model, engine or workspace run.

Commits are `13dffc09`, `20c2e76f` and `9f52daeb`. Ready for review.

## Report

# barfit2 · Stage 1 · Where the sketch readout fits

14 December 2026 · `barfit2` · `3ccd0a9aa15888512de06016ee3b5548b6af9f74` · N-329. Measurement only. No repair or commit.

**A visible wrong number at all three widths.** In three different named sketches Properties reports 14 degrees of freedom. The bar stops at “has 1” without an ellipsis. The status is entirely offscreen. With ordinary names, even a 1320-point window can lose the whole status. The model and the strings in the labels are intact.

## Five frames to open first

| Hidden release window | What to look for |
|---|---|
| [640 · number640](frames/number640-640.png) | “has 1” at the edge, 14 in Properties. |
| [900 · number900](frames/number900-900.png) | Same split after a longer name. |
| [1320 · number1320](frames/number1320-1320.png) | Same split at the largest width. |
| [900 · marked](frames/marked-900.png) | “There is more: select a…” replaces “Extrude 1 failed. 12 features wait for it”. The entire status takes 577.27 points. |
| [1320 · tangent](frames/tangent-1320.png) | The hole touching the plate gives a complete 1303.75-point readout. Its box leaves zero for the 1043.71-point status. |

The number cases use a rectangle and five free points. I varied the sketch name against the readout font so that the first digit's advance ends at the window edge. The actual “4” starts at 625.92, 885.97 and 1305.99 points relative to the text origin at x = 14. It needs another 8 points. Open the corresponding [parts](parts/), select the sketch, Edit Sketch, Finish Sketch. Names and whole messages are in [cells.tsv](cells.tsv).

## What stands beside what

* **One replacement readout.** Only `app/src/sketch_ui.rs:138–154,165–170,188,229` puts text into `sketch_status` and hides `hint`. Explicit Finish Sketch first publishes a command, then installs the readout if the sketch still has an inspection. It changes at that event. It never updates on a drag. A discarded empty root leaves no readout. A retained empty child says “Empty sketch”. An implicit finish by picking another row uses `picks.rs:141–157` and can queue a face check without installing a readout. Other calls to `sketch_status` pass no finished id.
* **What makes the words.** `dimensions.rs:432–455` gives the name and fully constrained or the remaining degrees, including the singular. `crates/model/src/document/sketch/inspection.rs:77–101` adds one motion, a free arc centre, rotation about it, free radius, or free point. `revolve_axis.rs:53` can add a line lying on an untied axis. A build warning comes from `features.rs:110` and the profile's contact reason. The opening sentence about extrusion is added only with positive freedom and an outline without an overlap reason. The table includes each motion, both circle and arc radii, touching holes, an edge touch, overlap, a shared side and an axis warning. Crossing and retracing edits were refused before Finish.
* **Status makers while visible.** Of the seven in `bar_history`, Command supplies Finish. Its words include the possible chain receipt and the summary of points, paths, closed outlines, feature use, extrusion or a refusal (`features.rs:246–321`). The command may already include a marked row's health, as in `marked` and `nested`. The other simultaneous writer is `replies.rs:411–416`. A current positive face query calls `write_status` directly with “Extrude makes a separate body. Shift-click a body first to add or cut” in place of the body hint. It keeps the readout. A negative or obsolete reply makes no such write. This is distinct from the ordinary Worker path. The readout itself takes the hint's place without writing a second status.
* **Exits.** A subsequent command, Field, Save, Selected, active Hover, Leave or Worker goes through `show_status_keeping` (`refresh.rs:274–289`, `parts.rs:185–220`). That clears the readout and the pending face reply. An inactive hover does nothing. File and held-close substitutions also clear it. `state.rs:478–484` refuses Finish while a file operation is pending. I counted these as transitions, since forcing them side by side would produce unreachable pairs.
* **Other places.** During sketch editing, point feedback goes through the status and state also appears in Properties. Outside sketches I found no second replacement readout. `selection/panel.rs:9–17` writes the ordinary hint after selection or tool changes, using orbit instructions or `parts.rs:89–130` for an edge, flat or curved face. Measure hides it. The file conflict strip is a separate case below.

There is **no longest legal named readout**. `crates/model/src/document.rs:1430–1439` checks for a nonempty, unique trimmed name and sets no length cap. With 200 W characters the readout took 3051.51 points of text, 3057.51 with padding. The longest default-name example in this sample was the hole touching the plate. Its readout ends “Move it in, or let it cross the edge: Extrude will refuse this sketch”. The only fixed empty readout measured 81.79 points of text, 87.79 with padding. Natural widths stay the same at all three sizes. The matrix below gives each box's visible width at each size.

## Current results

I measured 34 documents at Finish, plus 10 of those again with the current positive face answer, at three widths. There are 24 distinct whole readouts. Counts describe these cases, including deliberate boundary cases. They are not usage frequencies.

| Width | Cells | Status absent | Shorter than full-width fit | Same text, extra lines | Same text and lines | Readout clipped | Inside word | Inside number |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|640|44|37|0|3|4|37|30|1|
|900|44|12|12|13|7|12|9|1|
|1320|44|6|4|5|29|5|4|1|
|All|132|55|16|21|40|54|43|3|

The four status columns partition the cells. All 54 clips occurred with the status absent. Eight clips were at spaces or punctuation by the glyph test. No clipped readout gained “…” at the edge. The remaining absent status was `tangent` at 1320.

| Writer | Width | Cells | Status lines 0 / 1 / 2 / 3 | Status shortened while visible | Readout clipped |
|---|---:|---:|---|---:|---:|
|Finish|640|34|28 / 3 / 3 / 0|0|28|
|Finish|900|34|10 / 6 / 4 / 14|5|10|
|Finish|1320|34|5 / 24 / 2 / 3|3|4|
|Face reply|640|10|9 / 0 / 1 / 0|0|9|
|Face reply|900|10|2 / 1 / 0 / 7|7|2|
|Face reply|1320|10|1 / 5 / 3 / 1|1|1|

**Review AZ reproduced.** On the private copy of w200, Sketch Front → Line → closed rectangle → Finish Sketch. At [640](frames/finish-640.png) the entire status is offscreen and the readout occupies 629 points including the partial final “t” of “Point 1 can st”. At [900](frames/finish-900.png) the visible status node is 193 × 38 and breaks after “1 closed outline.” At [1320](frames/finish-1320.png) it is 613 × 19. [Back at 640](frames/finish-back.png) the loss returns. The full-width status takes a single line at all three widths. At [900 after the face answer](frames/face-900.png) three lines still lose “or cut”.

**Cause and history.** In `layout.rs:461–502` the readout is a natural-width sibling of the Fill box, with no word cut. The parent gives it space first. In `refresh.rs:314–331`, when the ordinary hint is hidden and this readout visible, the fit reads the last drawn `status_box` width, and its cache key is that width plus no hint. It never prices the whole readout. For the rectangle at 900 the internal box is 197.44 points and the layout width 196.44. The remote reports the visible node after padding. At 640 the box is zero and the zero-width fallback keeps a full string in an invisible label. A text-only check passes. The code uses a previous draw, contrary to law 2. **I found no different settled result after returning to 640** in any of the 34 window comparisons. A settled loss here does not require a stale shortened string.

## Matrix by document and writer

Each cell gives **visible status lines / lines with full width**, then visible readout box points. ✂ marks a visible status shorter than its full-width fit. Quoted endings show the last complete glyph advances before a cut. The next glyph may be partly painted. The readout occupies one line throughout. [cells.tsv](cells.tsv) gives the complete strings, status lines separated by a vertical bar, complete readout prefix, clipped tail, widths, and frame name. [remote.tsv](remote.tsv) records actual node strings, including offscreen strings. `face…` sketches are placed on a box. `one` has one degree, `full` none, `turn` has a fixed arc centre, `touch` a shared side. `mid`, `wide`, `words` and `long` vary the name.

| Part | Status | Box pt | 640 | 900 | 1320 |
|---|---|---:|---|---|---|
| arc | finish | 712.69 | 0/1 629 “still ha” | 3/1 713 | 1/1 713 |
| axis | finish | 970.67 | 0/1 629 “1 can s” | 0/1 889 “1 and i” | 2/1 971 |
| circle | finish | 735.12 | 0/1 629 “e 1 can” | 3/1 735 | 1/1 735 |
| face | finish | 680.56 | 0/1 629 “1 can s” | 2/1 681 | 1/1 681 |
| face | reply | 680.56 | 0/1 629 “1 can s” | 3✂/1 681 | 1/1 681 |
| facearc | finish | 712.69 | 0/1 629 “still ha” | 3/1 713 | 1/1 713 |
| facearc | reply | 712.69 | 0/1 629 “still ha” | 3✂/1 713 | 1/1 713 |
| facecircle | finish | 735.12 | 0/1 629 “e 1 can” | 3/1 735 | 1/1 735 |
| facecircle | reply | 735.12 | 0/1 629 “e 1 can” | 3✂/1 735 | 2/1 735 |
| facefree_arc | finish | 720.92 | 0/1 629 “can stil” | 3/1 721 | 1/1 721 |
| facefree_arc | reply | 720.92 | 0/1 629 “can stil” | 3✂/1 721 | 1/1 721 |
| facefull | finish | 175.11 | 1/1 175 | 1/1 175 | 1/1 175 |
| facefull | reply | 175.11 | 2/1 175 | 1/1 175 | 1/1 175 |
| facelong | finish | 3057.51 | 0/3 629 “WWWWWWWW” | 0/3 889 “WWWWWWWW” | 0/3 1309 “WWWWWWWW” |
| facelong | reply | 3057.51 | 0/3 629 “WWWWWWWW” | 0/3 889 “WWWWWWWW” | 0/3 1309 “WWWWWWWW” |
| facemid | finish | 694.2 | 0/1 629 “int 1 ca” | 2/1 694 | 1/1 694 |
| facemid | reply | 694.2 | 0/1 629 “int 1 ca” | 3✂/1 694 | 1/1 694 |
| faceone | finish | 728.59 | 0/1 629 “1 can st” | 3/1 729 | 1/1 729 |
| faceone | reply | 728.59 | 0/1 629 “1 can st” | 3✂/1 729 | 2/1 729 |
| faceturn | finish | 759.45 | 0/1 629 “can stil” | 3✂/1 759 | 1/1 759 |
| faceturn | reply | 759.45 | 0/1 629 “can stil” | 3✂/1 759 | 2/1 759 |
| facewide | finish | 1059.83 | 0/2 629 “flange a” | 0/1 889 “f freedo” | 3✂/1 1060 |
| facewide | reply | 1059.83 | 0/2 629 “flange a” | 0/2 889 “f freedo” | 3✂/1 1060 |
| free_arc | finish | 720.92 | 0/1 629 “can stil” | 3/1 721 | 1/1 721 |
| full | finish | 175.11 | 1/1 175 | 1/1 175 | 1/1 175 |
| holes | finish | 729.71 | 0/1 629 “e will r” | 3✂/1 730 | 1/1 730 |
| line | finish | 373.43 | 2/1 373 | 1/1 373 | 1/1 373 |
| long | finish | 3057.51 | 0/3 629 “WWWWWWWW” | 0/3 889 “WWWWWWWW” | 0/3 1309 “WWWWWWWW” |
| marked | finish | 680.56 | 0/1 629 “1 can s” | 3✂/1 681 | 1/1 681 |
| mid | finish | 694.2 | 0/1 629 “int 1 ca” | 2/1 694 | 1/1 694 |
| nested | finish | 87.79 | 2/2 88 | 1/1 88 | 1/1 88 |
| number1320 | finish | 1599.4 | 0/3 629 “removabl” | 0/2 889 “pair of” | 0/1 1309 “es has 1” |
| number640 | finish | 919.33 | 0/1 629 “es has 1” | 0/1 889 “n still” | 2/1 919 |
| number900 | finish | 1179.39 | 0/2 629 “rt, Left” | 0/1 889 “es has 1” | 3✂/1 1179 |
| one | finish | 728.59 | 0/1 629 “1 can st” | 3/1 729 | 1/1 729 |
| overlap | finish | 693.61 | 0/1 629 “refuse” | 3/1 694 | 1/1 694 |
| path | finish | 373.43 | 1/1 373 | 1/1 373 | 1/1 373 |
| point | finish | 373.43 | 2/1 373 | 1/1 373 | 1/1 373 |
| rect | finish | 680.56 | 0/1 629 “1 can s” | 2/1 681 | 1/1 681 |
| tangent | finish | 1309.75 | 0/2 629 “e plate'” | 0/2 889 “no thick” | 0/1 1309 |
| touch | finish | 720.89 | 0/1 629 “will ref” | 3✂/1 721 | 1/1 721 |
| turn | finish | 759.45 | 0/1 629 “can stil” | 3✂/1 759 | 1/1 759 |
| wide | finish | 1059.83 | 0/2 629 “flange a” | 0/1 889 “f freedo” | 3✂/1 1060 |
| words | finish | 2415.88 | 0/3 629 “nting Mo” | 0/3 889 “ng Mount” | 0/2 1309 “g Mounti” |

## Transitions and controls

[controls.tsv](controls.tsv) has the 39 start and 39 exit observations plus three finishes of a removed empty root. Each exit started from the rectangle readout, which stood beside 0 / 2 / 1 lines of status at 640 / 900 / 1320. None of the 39 exits retained it. No visible exit message was cut. These are direct calls to the production publishing paths, using sample receipts, a built box for picks and a pending channel for file state. They did not write a file, open a file panel or close a live document.

| Next writer or action | Lines at 640 / 900 / 1320 | Result |
|---|---|---|
|Command, field, Save, selected row|1 / 1 / 1 each|Fit to view, Renamed to Plate, Saved Plate.solid, Selected Box 1|
|Hover, leave|2 / 2 / 1 then 1 / 1 / 1|Fillet first dismisses the readout. Hover adds the edge and Select Other. Leaving restores the prompt.|
|Ordinary worker|1 / 1 / 1|“Rebuilt” follows Finish's receipt.|
|Saving, opening, importing|1 / 1 / 1 each|File operation replaces “Front view”.|
|Close after Save, Quit after Copy|3 / 2 / 2 each|The held-close message in a test window without recovery copies replaces “Front view”.|
|Already open elsewhere|0 / 0 / 0|Both standard labels hidden by design, separate strip.|
|Finish empty root|1 / 1 / 1|“Removed empty Sketch 1”, no readout.|

The conflict strip (`file_commands.rs:359–375`) shows a filename up to 48 characters plus an ellipsis if shortened, a fixed explanation and buttons. For a name of 60 W characters plus extension, the label measured 838.73 points and the Open Anyway strip 1004.16 at all three widths. It exceeds the narrow windows. This is a separate layout issue outside the proposed fit. The normal hint's [measured examples](hints.tsv) beside “Ready” cover orbit and the three selection captions. Orbit takes 373.64 text points, 381 allocated throughout. With 200 W characters in the body's name, edge, flat and curved captions took 2759.92, 2773.69 and 3033.81 text points respectively. Each received 573.45 / 833.45 / 1253.45 points. They already use the ordinary hint fit.

## Law 4 at 640 × 900

**The painted line count changes under a held button. The viewport does not move.** Each observation followed a remote mouse event with the button held through all intermediate moves. The canvas stayed at (231, 121), 158 × 738, on every sample. The layout bar kept its one-line slot. The taller status painted upwards over the view. [drags.tsv](drags.tsv) gives every coordinate, message and height.

| Gesture | Lines from down through moves to up | What changed |
|---|---|---|
|Point 3 on a free rectangle|1 1 1 1 1 1 1 1 1 1 1|Coordinates changed.|
|Point 3 on a rectangle from the origin with its bottom length dimensioned|1 1 1 2 2 1 1 2 2|[Move 2](frames/locked-2-move.png) at (357,429) has 19 points. [Move 3](frames/locked-3-move.png) at (369,420) has 38. The words “as far as the constraints allow” appear, disappear at [move 5](frames/locked-5-move.png) and return before release.|
|[Value field](frames/value-4-move.png), starting at (481,354)|1 1 1 1 1 1 1|The field selects “80”. No numerical change.|
|[Canvas value 80](frames/label-before.png), starting at (310,545)|1 1 1 1 1 1 1|“Orbited view” on movement. No numerical change.|

`actions.rs:406–430` sends the preview and release through ordinary status. `dimensions.rs:766–793` builds the point feedback on moves. None of these drags had a Finish readout. I found no drag-to-change-number gesture. `dimensions/tool.rs:278–293` focuses the Value text input. In `crates/viewport/src/view/drag.rs:225–260` a sketch press away from a draggable point becomes orbit or pan. A changing numerical dimension drag was therefore not tested. Changing the readout label alone would leave the observed line change in place.

## Decision

**Proposal.** Give the status its full three-line fit first. Keep the readout beside it if it fits, otherwise put it on a line below whenever the status uses one or two lines. When the status needs three, use only the free end of line three. Keep whole tokens, measure the ellipsis with the readout font and omit the readout if even its first word plus “…” cannot fit. Keep the original readout separately from its display string. Have `refit_bar` take the whole status and pieces, the active companion kind and its whole text, and the bar width after padding. Refit when Finish installs the readout and when a reply arrives. Replace the natural-width sibling with a single-line `sketch_status` positioned on the same paint-only ground as `status`. Price the final row from this layout, lift the ground by any extra row and leave `status_box`, viewport, picks and ordinary hint geometry alone. For law 4, reserve a fixed three-row paint area from point press through release, with live feedback bottom-aligned. That stabilizes the occupied area. If the count must literally be of nonblank lines, that requires a separate ruling on deferring or shortening live point feedback.

**Cost of placement.** The following are space estimates from the measured font, without implementing either design. The reference status uses 621 / 881 / 1301 points, the same drawn widths as a zero-room ordinary hint in `bar_history`. I subtracted the last row's advance excluding hanging spaces, a four-point gap and six points of readout padding. An independent line has the window less 16 outer and six inner points. The rectangle leaves 272.45 / 532.45 / 952.45 points of text room beside it for a 674.56-point readout.

| Width | Full status uses 1 / 2 / 3 lines | Whole readout in last-line space | Whole with spare line allowed |
|---|---|---:|---:|
|640|33 / 6 / 5|4|7|
|900|37 / 3 / 4|7|32|
|1320|40 / 1 / 3|29|38|
|All|110 / 10 / 12|40|77|

The spare line buys 37 whole readouts. An unconditional separate line would take the third line away in 12 cells, including five where all the status words currently fit at full width. In eight cells the last row lacks even a first word plus ellipsis. Seven of those already need three status lines. Four have no room even for an ellipsis. In such a case the status has priority. The proposed spare line can cover more of the bottom of the view.

## What the tests should hold

* **`bar_history`** should add Finish with readout, positive face reply, interrupted or negative reply, and the transitions to ordinary messages and file or close substitutions. Compare actual visible lines, texts and occupied widths against a fresh bar with independently measured full status width. Vary prior hint, prior readout, resize direction and on/off state. Examples that fail a full-width reference now include `rect` at 640 and 900, `marked` at 900, `face` after the reply at 900 and `facewide` after it at 1320. A comparison of two settled histories alone would miss these. File and close exits are passing controls.
* **`bar_fit`** should judge the drawn status after the readout is installed and after the face answer, with the full-width piece oracle and the actual visible area. The current check runs inside the status write, before Finish installs the readout. Assert whole words and numeric tokens, explicit ellipsis, maximal fitting prefix, no overlap and at most three rows. The three “14” cases fail, as do the hidden `tangent` status and the omitted `marked` notice. Include `words` at 900 and `long` at 1320 to protect the third status line. Exercise down, all moves and release in the constrained point case with the actual viewport and painted row count. Both dimension gestures are controls.

## Evidence and limits

* Release build of `solid` and `solid-remote-client` offline, [build output](build.txt). All Cargo runs used four build jobs and four test threads. [Final temporary probe](probe-final.rs), [output](probe7.out) and [measurements](probe7.txt). Five probe tests passed, 1341 filtered out. They collect evidence, without asserting the proposed repair. An exploratory run [failed](probe4.txt) because the probe unwrapped a rejected self-crossing path. I then tried moving a point on a legal outline. Both crossing and retracing moves were rejected. The unchanged documents were excluded from the main counts. I repeated the final probe with output streams separated after a test runner line interrupted a record.
* The probe drew the real bar and its fonts in `UiCheckTarget` through 640 → 900 → 1320 → 640, four draw/refit passes per size. Height and measured line counts agreed. I matched both label strings and status line counts for the 102 settled cells against hidden GPU windows and checked returns to 640. The other 30 are the pre-answer states measured before draining the actual face query. Whole glyph advances bound the readout prefixes, so the exact last partial stroke is best judged in the PNG. The words in the accessibility node alone cannot diagnose this failure.
* [Reviewer replay and free drag](first.txt), [other drags](drag.txt), [document windows](windows.txt), [additional windows](windows2.txt), [frames](frames/), [aggregation](count.py). Every one of 41 hidden launches ended by remote quit and was confirmed gone by PID with pgrep. No full suites, demos, volume runs, repair or rule-outs in this measurement stage. The temporary test module and declaration were removed. The worktree is clean.

---

# barfit2 · Stage 2 · N-330

14 December 2026 · branch `barfit2` · base `3ccd0a9a` · head `9f52daeb7473738851e14aab69bb41727d594a01`

* `13dffc09` added the drawn-bar tests, history sequences and constrained drag.
* `20c2e76f` added the nine digit boundaries and checked the bottom edge.
* `9f52daeb` repaired the layout and fit, and updated the untagged v0.34.5 entry only.

## What changed

The readout used to take its natural width in the outer row. The status was fitted in whatever the previous layout had left its box. A full string could remain inside an offscreen label. The readout itself had no word cut at the window edge.

Finish now stores the whole readout separately, hides the ordinary hint and requests a new fit. The face answer preserves the readout. Ordinary messages, file-operation text and held-close text discard it. Writing either whole message invalidates the fit. The available width comes from the bar and its padding, with the same horizontal allowance as the ordinary hint giving back its space. No label or status box supplies the fit width.

Both labels stand on the same paint-only ground. The status keeps its three-line fit. The last row's advance excludes hanging spaces. If the readout fits beside that row it stays there. Otherwise the ground lifts one more row if one is free. With three status rows the readout gets only the remaining space. The label measures whole tokens and the ellipsis, showing nothing when no word and ellipsis fit. The view, camera, pointer handling, ordinary hint calculation and `status_text()` are unchanged. The changelog records the v0.34.4 wrong digit and both open issues.

## Tests and baseline

[All 177 failing cells with their before and after text](stage2/before-after.tsv) · [original label strings, rectangles and expectations](stage2/baseline.tsv) · [baseline results](stage2/baseline.out) · [diagnostics](stage2/baseline.err).

The original production code was run at `20c2e76f`. The tests draw the real labels. They measure a fresh bar with a zero-room ordinary hint. They enumerate the status alternatives and legal readout prefixes, measure text on the labels, and inspect visibility, row counts, complete text, run truncation, baseline, gap and bounds. The reference never calls `fit_bar`, `bar_shows`, `hint_room`, `fit_status` or `cap_status`. The ordinary history table also uses the independent reference. The extra width probes use each name's measured “1…” and “14…” ends.

| Group | Cells | Failed before | Failed on head |
|---|---:|---:|---:|
|34 documents at Finish plus 10 positive face answers × three widths|132|132|0|
|Three names × room for “1…”, just short of “14…”, enough for “14…”|9|9|0|
|15 routes × prior hint or readout × narrower or wider × three widths|180|36|0|
|Earlier seven makers × lengths, notices, hint changes and resizes|1575|0|0|
|Total|1896|177|0|

The 132 include the stage 1 measurements of 55 absent statuses, 16 shortened statuses, 21 extra wraps and 40 cases with unchanged status words and lines. The last group failed the new full-width or placement checks. Across all groups, 52 of the 177 failures were geometry only. The before/after sheet uses stage 1 complete glyph advances where the readout was clipped. For the nine new widths the old text passes “14” and clips in “degrees”. The sheet marks the affected word rather than guessing the last partial stroke. Blank readouts on the repaired side are marked “hidden”.

The history table measures Finish before the reply, a real positive reply and a real negative one. These account for the 36 failures. Each of the seven ordinary writes and five substitutions (Save, Open, Import, close after save, quit after copy) interrupts a pending query. These controls passed before and after. The file and close cases supply pending state through a test channel. They do not open system file panels.

## Put-backs

Each run started with a clean worktree, changed just the indicated code and ran the same five tests, including both history tables and the drag. Each finished before the change was reversed. Git status was empty between runs. The links give every failing cell and its actual and expected content. The failures were assertions on the drawing, with no expired wait.

| One fault restored | Fit / 132 | Digits / 9 | New history / 180 | Total failures | Seconds |
|---|---:|---:|---:|---:|---:|
|[Sibling layout](stage2/sibling.diff) · [cells](stage2/sibling.tsv)|128|9|36|173|23|
|[Last drawn box width](stage2/lastwidth.diff) · [cells](stage2/lastwidth.tsv)|4|3|0|7|36|
|[Cut at any glyph](stage2/glyph.diff) · [cells](stage2/glyph.tsv)|30|6|12|48|25|

The sibling lost 23 statuses entirely and changed 96 line counts. Another 54 failed geometry checks. The box width admitted extra text in six cells, including “14…” at 663, 923 and 1343 just before it fits. It also misplaced the face-circle answer at 1320. The glyph cut showed “has 1…” for 14 at 656 and 663, 916 and 923, 1336 and 1343. The constrained drag and earlier 1575 history cells passed throughout.

## Hidden release windows

[Complete window text and geometry](stage2/window-text.tsv) · [remote replies and PID checks](stage2/windows.out) · [frames](stage2/frames/) · [parts](stage2/parts/). The final run used 14 private hidden windows, each ended by remote quit and checked gone with pgrep. It captured 78 frames. All 36 settled comparisons at 640, 900 and 1320 matched the reference. All 12 returns to 640 matched the initial reading. Heights were 900 throughout.

For the first three, Properties still says 14. Each readout ends after “holes” with an ellipsis. For w200 I drew the closed Line rectangle on Front and pressed Finish Sketch. For the other parts I selected the sketch, edited it and finished. The seven requested frames each have the complete status on the first line and the readout on the second.

| Frame | Status | Readout |
|---|---|---|
| [number640-640](stage2/frames/number640-640.png) | Top Rear adjustment retainer with centre holes: 1 closed outline. Extrude makes a body from it | An under-constrained sketch can still be extruded. Top Rear adjustment retainer with centre holes… |
| [number900-900](stage2/frames/number900-900.png) | Forward Deck mounting plate, removable insert, Left adjustment retainer with upper holes: 1 closed outline. Extrude makes a body from it | An under-constrained sketch can still be extruded. Forward Deck mounting plate, removable insert, Left adjustment retainer with upper holes… |
| [number1320-1320](stage2/frames/number1320-1320.png) | Removable front Deck mounting plate and removable insert with holes for two pins and a pair of stops in the long slot, Left adjustment support with centre holes: 1 closed outline. Extrude makes a body from it | An under-constrained sketch can still be extruded. Removable front Deck mounting plate and removable insert with holes for two pins and a pair of stops in the long slot, Left adjustment support with centre holes… |
| [finish-640](stage2/frames/finish-640.png) | Sketch 1: 1 closed outline. Extrude makes a body from it | An under-constrained sketch can still be extruded. Sketch 1 has 4 degrees of freedom left. Point 1… |
| [finish-900](stage2/frames/finish-900.png) | Sketch 1: 1 closed outline. Extrude makes a body from it | An under-constrained sketch can still be extruded. Sketch 1 has 4 degrees of freedom left. Point 1 can still move |
| [marked-900](stage2/frames/marked-900.png) | Sketch 5: 1 closed outline. Extrude makes a body from it. Extrude 1 failed. 12 features wait for it | An under-constrained sketch can still be extruded. Sketch 5 has 4 degrees of freedom left. Point 1 can still move |
| [tangent-1320](stage2/frames/tangent-1320.png) | Sketch 1: 2 closed outlines. The hole only touches the plate's edge, which would leave a wall of no thickness. Move it in, or let it cross the edge: Extrude will refuse this sketch | Sketch 1 has 7 degrees of freedom left. Circle 1 can still change radius. The hole only touches the plate's edge, which would leave a wall of no thickness. Move it in, or let it cross the edge: Extrude will refuse this… |

The three-line examples [words at 900](stage2/frames/words-900.png) and [long at 1320](stage2/frames/long-1320.png) put the shortened readout in the last row's free space. [long at 640](stage2/frames/long-640.png) has no word's room.

The constrained corner drag at 640 kept the canvas at (231,121), 158 × 738, from down through seven moves to up. The painted lines still went 1 1 1 2 2 1 1 2 2. Compare [move 2](stage2/frames/locked-2-move.png), [move 3](stage2/frames/locked-3-move.png) and [release](stage2/frames/locked-8-up.png). The test asserts the viewport rectangle and that the live explanation grows and shrinks. Neither Value-field selection nor dragging the canvas dimension label changed the canvas rectangle.

## Runs and hand-back

All Cargo commands were offline with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, including the demo script. Runs were serial. [Wall seconds](stage2/times) are differences of `date +%s` around each command, including compilation.

| Run | Result | Seconds |
|---|---|---:|
|[Original production code with final tests](stage2/baseline.out)|2 tests passed, 3 failed as expected, 177 cells failed|36|
|[Last width](stage2/lastwidth.out) / [glyph](stage2/glyph.out) / [sibling](stage2/sibling.out)|2 / 3 / 3 tests failed respectively, as expected|36 / 25 / 23|
|[Both bar modules](stage2/tables.out) · [cell counts](stage2/tables.err)|14 bar_fit and 2 bar_history tests passed, 0 failed, all 1896 counted cells passed|19|
|[Release app and remote client](stage2/build.err)|Built|4|
|[Hidden GPU windows](stage2/windows.out)|14 starts and 14 exits, 78 frames|19|
|[Filtered app crate](stage2/app.out) · [build output](stage2/app.err)|1277 passed (1270 unit and 7 integration), 0 failed, 4 ignored, 73 filtered|1690|
|[All demos](stage2/demos.out)|34 passed, 0 failed|699|

Final commands, from the worktree root with the exports above:

```sh
cargo test --release --offline -p solid --bin solid -- refresh::tests::bar_fit refresh::tests::bar_history --nocapture
cargo build --release --offline -p solid -p solid-remote-client
R="$D" python3 -u "$D/verify.py"
MAKEPAD_HIDE_WINDOWS=1 cargo test --release --offline -p solid -- --skip refresh::tests::health_table --skip refresh::tests::orders --skip refresh::tests::meanings
MAKEPAD_HIDE_WINDOWS=1 tools/gate/demos.sh
```

Here `D` denotes the stage2 subfolder beside this report. [Window driver](stage2/verify.py) · [window checks](stage2/evidence.py) · [failure extraction](stage2/failures.py). The drivers set private data and lock paths, use the release client with the remote PID and wait for observed UI state. Stage 1 is preserved above. The application crate still warns about an unused variable in `refresh/tests/field_numbers.rs`.

The first multi-filter Cargo invocation placed the second filter before the harness separator and was rejected. I corrected the invocation. The original code failed the new tests. Early repair attempts failed the drawn checks while I adjusted the overlay, including a changed ordinary status height on the first attempt. The final runs above supersede those attempts. A preliminary release check also replayed w200 and confirmed its process had exited.

Skipped as requested: the three modules named in the command. Four tests retained their ignore marks (manual timings and a reference-solver replay). No separate volume gate, model or engine suite, full workspace run or tag rebuild in stage 2. The tag attribution follows N-330. No change to `vendor/`, the shared checkout or `docs/notes/`. All commits are local. `git diff --check 3ccd0a9a HEAD` passed. The branch is clean and all my sessions have exited.
