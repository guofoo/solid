# finishsay1, stage 1: the hand-back (the Codex engineer of `barfit4`, resumed; 2026-12-15 06:46 to 07:18)

A measurement on branch `finishsay1` at `11fd8bb0` in `.worktrees/new/port1`; no source
changed. Below: the engineer's last message, then its `report.md`, both as received.
The links in them point into the session's scratch folder; the tables and the parts are
kept beside this file in `finishsay1-stage1-evidence/` (parts under the name
`.solid.unchecked`, decision N-131). The 241 MB of per-window frames are not kept.

## The last message

[Report and evidence](</private/tmp/claude-501/s/283008210176/scratchpad/codex/finishsay1/report.md>) · `finishsay1` at `11fd8bb04d3b4671b9b90a13bb330eb4683799e6`

## 1. Refused features

[268 paired cases across all 16 tools](</private/tmp/claude-501/s/283008210176/scratchpad/codex/finishsay1/tools.tsv>). **40 lost the retry**, including 36 at Return. Of 83 typed values, 50 remained, 24 disappeared and nine were committed. Three attempts saved failed features. Nine answers gave misleading directions, premises or numbers. Overall, 216 cases passed the checks defined in the report.

The losses included eight Fillets, eight Chamfers, five Shells, five Extrude Cuts and four Ribs.

On the by-hand part, Top, Fit, Fillet, click (650,539), Radius 5.5, Return:

> The face of Extrude 2 is 5 mm wide beside this edge. A 5.5 mm fillet needs 5.5 mm.

The edge, field and tool disappeared. Undo said “Nothing to undo”. The file was unchanged. Correcting 0 to 4 on the same edge worked without another pick.

`apply_feature_pick_with_axis` restores immediate refusals. A worker refusal lets `settle_visit` discard the operands. Standalone Extrude and Hole at sketch points can insert before evaluation. Both produced saved failures.

**Proposed law.** A refused creation keeps its tool, valid lit picks and exact input available for correction until success, cancellation or invalidation, without creating an edit.

This is the largest repair. It spans picking, visits and feature replies. Today's visit table explicitly requires worker refusal to close the visit.

## 2. Sketch on Face

[61 cells](</private/tmp/claude-501/s/283008210176/scratchpad/codex/finishsay1/faces.tsv>) gave 24 adequate answers, 36 generic answers and one false diagnosis. The [adjacent audit](</private/tmp/claude-501/s/283008210176/scratchpad/codex/finishsay1/refusals.md>) maps 56 messages to their guards.

A cylinder wall gets the compound requirement tool-first and the ordinary starting prompt selection-first. During a Chamfer rebuild, a verified flat-face click produced:

> The displayed part changed while solving the sketch. Pick it again

No sketch was being solved. `needs_picks` discards the diagnosis, `picked_face` combines several causes, and deferred input misnames the rebuild.

**Proposed law.** Both routes report the specific obstacle established by the click or build and give the next usable action.

Medium repair. Existing tests miss the interaction between input order and mesh replacement.

## 3. Inaccessible marked rows

[94 row attempts](</private/tmp/claude-501/s/283008210176/scratchpad/codex/finishsay1/rows.tsv>) included 88 marked rows. **42 refused selection**, all under hidden body roots. All 42 worked after showing their part. Rolled-back rows remained selectable.

Of [46 closings](</private/tmp/claude-501/s/283008210176/scratchpad/codex/finishsay1/directions.tsv>), 21 worked and 25 failed. The worst loop was “Hidden objects cannot be selected. There is more: select a marked row in the tree to read it”.

**Proposed law.** Following the closing from the current state must expose every omitted notice, including any necessary tool exit or visibility change.

Small-to-medium repair in status composition and fitting. The existing table follows directions but lacks hidden owners.

I did not force worker exhaustion, ambiguous exact faces or transient checking marks, or reproduce the generic rebuild refusal on a verified flat hit.

**All 751 hidden windows quit and were confirmed gone.** [Verification](</private/tmp/claude-501/s/283008210176/scratchpad/codex/finishsay1/verified.txt>) passed. The worktree is clean. No source changes, commits or remaining processes.

## report.md

# finishsay1 · Three sentences in the release window

Measured on 15 December 2026 on finishsay1 at `11fd8bb04d3b4671b9b90a13bb330eb4683799e6`. This report concerns that build alone.

| Question | Measured | Result |
|---|---:|---|
| Can I correct the feature here? | 268 paired cases | 40 lost the retry, including 36 at Return. Three saved a newly failed feature. Nine had a wrong direction, premise or number. |
| What was wrong with the face? | 61 route and target cases | 24 adequate answers, 36 generic answers, one false diagnosis of a sketch solve. |
| Can I reach the missing notice? | 56 statuses | 10 fit in full. Of 46 closings, 21 worked and 25 directed me to at least one inaccessible row. |

These are deliberately chosen cases, not estimates of frequency. The tables overlap in subjects and measure different things. Each law below is a proposal.

## 1 · A refused feature

**Proposed law.** Until creation succeeds or the person cancels, changes command or invalidates the inputs, a refused creation should keep the tool, valid lit picks and exact field text ready for correction, explain what must change, and create neither a row nor an Undo step.

### What I measured

[All 268 cases](tools.tsv) · [counts by tool](totals.tsv) · [fixtures](parts/) · [individual windows](windows/)

The class comes from `app/src/commands/picking.rs`, specifically `FeaturePicker::from_command`, `needs_picks`, `field`, `count`, `opens_form`, `feature_pick_actions` and `apply_feature_pick_with_axis`, plus Plane and standalone Extrude. The press decides whether there will be a field at all.

* Fillet (Radius), Chamfer (Size), Shell and Rib (Thickness), Extrude Cut (Depth), Mirror (optional plane name), Linear Pattern (Spacing and Count), Circular Pattern (Angle and Count), Sweep and Loft (picks only) have Apply forms. Return in Spacing or Angle goes to Count even with bad text. Return in Count performs validation.
* A preselected edge for Fillet or Chamfer or face for Shell runs the default immediately. A body alone can still lead to a form. Sketches selected before Sweep or Loft can go straight to validation. Where a selection triggers the command, a first typed size on that route is impossible.
* Hole, Revolve, Revolve Cut and Sketch on Face ask for clicks. With the picker waiting, Return repeats the prompt. Revolve can go on to an axis question. Plane has its own click, Shift-click pair and single Shift-pick plus Return routes in `planes.rs`. Extrude acts on the selection on press. A later pick following an empty Extrude is an ordinary selection.

The columns below count outcomes. Armed includes waiting for the right pick. Direct means the attempt ended without an active picker and without losing an operand from an open form. Other includes six moves to Count, five intermediate reference questions and six ordinary selections after a command. Saved failures are separate from ordinary creations. Words overlaps one lost retry and one otherwise successful creation. Clear excludes the lost retries, Plane cancellation on a wrong edge, saved failures and the nine word flags. It means the particular checks here passed, including controls, not that every sentence explained the click.

| tool | cells | T | S | armed | direct | lost | cancel | other | created | failed | words | clear |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Fillet | 26 | 17 | 9 | 9 | 2 | 8 | 0 | 0 | 7 | 0 | 0 | 18 |
| Chamfer | 27 | 17 | 10 | 9 | 2 | 8 | 0 | 0 | 8 | 0 | 0 | 19 |
| Shell | 30 | 16 | 14 | 17 | 3 | 5 | 0 | 0 | 5 | 0 | 0 | 25 |
| Hole | 22 | 12 | 10 | 5 | 4 | 0 | 0 | 0 | 11 | 2 | 0 | 20 |
| Extrude | 11 | 6 | 5 | 0 | 3 | 0 | 0 | 5 | 2 | 1 | 0 | 10 |
| Extrude Cut | 18 | 10 | 8 | 10 | 3 | 5 | 0 | 0 | 0 | 0 | 1 | 12 |
| Revolve | 9 | 5 | 4 | 5 | 3 | 1 | 0 | 0 | 0 | 0 | 0 | 8 |
| Revolve Cut | 11 | 6 | 5 | 5 | 4 | 2 | 0 | 0 | 0 | 0 | 0 | 9 |
| Sweep | 14 | 7 | 7 | 4 | 5 | 1 | 0 | 0 | 4 | 0 | 1 | 12 |
| Loft | 10 | 5 | 5 | 3 | 5 | 2 | 0 | 0 | 0 | 0 | 2 | 6 |
| Rib | 16 | 9 | 7 | 10 | 2 | 4 | 0 | 0 | 0 | 0 | 1 | 11 |
| Mirror | 14 | 9 | 5 | 4 | 4 | 2 | 0 | 3 | 1 | 0 | 0 | 12 |
| Linear Pattern | 21 | 17 | 4 | 10 | 3 | 1 | 0 | 3 | 4 | 0 | 2 | 18 |
| Circular Pattern | 21 | 17 | 4 | 13 | 2 | 0 | 0 | 5 | 1 | 0 | 1 | 20 |
| Plane | 12 | 8 | 4 | 4 | 4 | 1 | 1 | 1 | 1 | 0 | 1 | 10 |
| Sketch on Face | 6 | 3 | 3 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 6 |
| All | 268 | 164 | 104 | 114 | 49 | 40 | 1 | 17 | 44 | 3 | 9 | 216 |

Of 204 attempts ending with no new row outside those 17 intermediate or control cases, 114 remained armed, 49 were direct, 40 lost the retry and one cancelled Plane on an edge (044). Of those 204, 156 had neither a retry/cancellation fault nor a flagged direction or premise. Of the 49 direct cases, 48 still showed the original row or subpart and 004 began empty. Of 146 Return sequences including empty prompts and the second Return in patterns, 86 stayed armed, 36 lost the retry, 20 created a feature and four asked for a reference. The other four losses were axis choices 103, 262, 263 and the second Shift-click in 204. A subsequent Return in 204 was idle. The losses split 33 tool-first and seven selection-first. In all seven the original blue body remained. It did not restore the form.

The 83 typed values divide into 50 still in the input, 24 gone with the form and nine committed. Of the 50, six had only advanced to Count. Eleven got a positive-value rule, 20 a parse diagnosis, eight the whole-count range, one the mirror choices, one a spacing minimum and two an angle bound with separation. One had a missing Shell face. The **guide** column distinguishes a bound from a local width. No refused build here supplied a checked replacement size. A 90 mm depth or thickness can reach a miss or an open rib end first. The actual answer, not the intended provocation in **probe**, determines that result.

### Reproduction and cost to the person

1. Open a private copy of [a-done](parts/a-done.solid) at 1320 × 820, Top, Fit. Press Fillet, click (650,539). Properties says “Picked: 1 edge, 100 mm in all”. Type 5.5 in Radius, confirm its value, Return. [Before](windows/U209/pre.png) and [after](windows/U209/post.png). The bar reads “The face of Extrude 2 is 5 mm wide beside this edge. A 5.5 mm fillet needs 5.5 mm.” The orange edge and gold Cut 1 disappear. Properties says “Nothing selected. Add a shape from the toolbar, or click one to select it.” Undo says “Nothing to undo”. Save is byte-identical to the baseline. With the same pick, 4 gives “Created Fillet 2” (210). Chamfer behaves the same at 5.5 and 4 (211–212). In [two corrective retries](controls.txt), going from 0 to 4 worked without re-picking. The face width explains a limit. It does not prove that every smaller size works.
2. On [thin](parts/thin.solid), Front, Fit, click (650,446) before pressing Fillet. The default fails with “The face of Box 1 is 1 mm wide beside this edge. A 2 mm fillet needs 2 mm.” Selection and orange edge survive, with Box properties and no Radius form (081). Reversing the order and using Return loses the edge (080). On [none](parts/none.solid), selecting Box 1 before Fillet, then clicking (650,409) and entering 90 leaves Box 1 selected but loses the edge and field (154). In [prior](windows/prior/), rename Box 1 to Earlier edit, Escape, fail the same fillet. Undo says “Undo edit to Earlier edit. Nothing selected”. There is no refusal step to undo.
3. On [overlap](parts/overlap.solid), select Sketch 6 (two radius-3 circles centred at (14,24) and (16,24)), press Extrude. “Created Extrude 1. Extrude 1 failed. Cannot build this sketch because two outlines overlap. Nothing of Part 2 is shown”. [The file](windows/S240/after.solid) contains Extrude 1. Reopening confirms it. Undo says “Undo creation of Extrude 1. Selected Sketch 6”. The matching cuts and revolves refuse without insertion (225, 241, 262–263, 267–268).
4. On [drill-away](parts/drill-away.solid), Sketch 6 has a loose point at (80,90) away from the box. Select it then Hole (269). “Created Hole 1: at the point of sketch 6. Hole 1 failed. Hole 1: Point 1 of Sketch 6 is not over the part: its axis misses it. Showing Box 1”. Tool first (264) also inserts a failed Hole and keeps asking for the next hole. Both [saved](windows/S264/after.solid) [copies](windows/S269/after.solid) reopened failed. Undo removes the creation. The selected failed row offers “Press Use Pick, then click the new flat face” even though the point missed. I did not test that repair. On [pin](parts/pin.solid), Hole then (650,450) instead says “The cut removes the entire base body. Click a flat or cylindrical face to drill there, or pick a sketch with points”. The tool and face remain (265). Selection first keeps the face and ends the command (270).
5. An existing feature is a different contract. Create the 4 mm Fillet or Chamfer on a-done, then change its own field to 5.5. Both rows remain failed with the new value in the file and an earlier body shown. Undo reverses the edit. See [retry results](retry.txt) and the valid and failed files in [editFillet](windows/editFillet/) and [editChamfer](windows/editChamfer/). These are additional controls outside the creation counts.

### Words and light

Five instructions fail their own next step. Sweep with Sketch 6 and Shift-Sketch 7 on Loft (105) says “Sketch 7 has no path. Press Return or Apply to make the Sweep.” Rib with the closed sketch and Box 1 (110) says “Rib needs one open line or one connected chain of lines. Press Return or Apply to build the rib.” Two boxes in Linear and Circular Pattern (114–115) offer Return for default direction or choice of axis. Extrude Cut with only Sketch 7 on line (170) offers Return to cut. In all five, Apply repeats the refusal without doing the promised thing. [First retries](retry.txt) and [other retries](last.txt) cover 23 cases, including invalid fields where correction is clearly requested first.

Four more answers have a wrong premise or number. Loft with zero accepted sections (009, 034) says “Pick another closed sketch section for Loft.” Plane, Shift-click Front (650,450), change to Top, Fit, Shift-click (650,430) on the box (204) says “The two plane faces are no longer parallel.” They never were. See `planes.rs::take_plane` and `crates/engine/src/face_plane.rs` reference validation. Linear Pattern of Box 1, Spacing 0.000001, Return twice (208) says “Linear Pattern 1: 3 of Box 1 along X, 0 mm apart”. The field and file keep 0.000001. `patterns.rs::Creation::status` uses `fields.rs::show_number` with three decimals. The 13 **compound** tags in the table are examples of broad eligibility wording, excluded from these nine.

I read Properties plus the tree row fills in saved GPU frames (gold tool pick, blue selection) and counted exact orange outline pixels in the central viewport crop. The crop and sampled colours are in [lights.py](lights.py) and [overlay.py](overlay.py). A zero alone cannot establish loss. On the 40 lost retries, 35 had gold visible in the pre frame, none after, and 22 went from a positive orange count to zero. The 5.5 mm Fillet went from 1976 to zero. In 079 and 084 the whole body remained blue with its outline. In 19 **still armed** cases the orange body outline went away while “Picked: Box 1” and gold remained (026, 036, 066–069, 073–076, 144, 147–149, 151–153, 255–256). These are visual changes, not lost operands. `picks.rs::after_tree_row` and `parts.rs::highlighted_parts` add a visual feature highlight separately from actual picked subparts. For a click that itself runs the command the pre frame may already be the answer.

### Why, scope and tests

* `commands/picking.rs::apply_feature_pick_with_axis` takes the picker. If `start_picked_feature` refuses immediately, it restores the picker and appends `next_pick`. That helper reasons from row count and broad kinds, even when the command just rejected the pair. Empty Loft also uses the fewer-than-two branch. Pending builds leave the picker taken.
* `replies.rs::apply_feature_reply` delivers a result. Once no pick, question or build remains, `visit.rs::visit_live`, `settle_visit` and `complete_visit` end the visit and discard its operands. The persistent selection is separate. See `finish.rs::finish_modifier`, `features.rs::finish_extrusion/finish_revolve`, `sections.rs::finish_section`, `patterns.rs::advance_pattern`. Hole keeps picking. Circular can ask again. Plane restores the earlier pick for a capture error but the later parallelism error returns without restoring it. 
* `features.rs::make_feature_at_depth` calls `doc.extrude` immediately for standalone Extrude. `finish/hole_points.rs::hole_at_selected_sketch` wraps the body immediately. Their subsequent evaluations can fail after insertion. These are real edits, clearly reported as creations plus failures. A modifier check abandoned for time can also insert unchecked by N-088. I did not force that path. A decision to preflight these optimistic creations would be a separate, larger change. I would preserve the existing edit and deferred-check policies unless ruled otherwise.
* Largest repair. Keep a retryable request until a matching refusal, success or deliberate exit. Restore fields and valid operands only on the still-current refusal, distinguish an error from the next question, and cover immediate preselection, axis and Plane paths separately. Keep stale replies from resurrecting cancelled tools. This spans the picker, visit, reply dispatch and feature-specific completions. The test matrix costs more than a wording change. `visit/tests.rs` stages WorkerRefused only for Fillet and Revolve Cut and line 499 explicitly fails a still-open visit. Its goal is isolation of selection and Delete. `commands/picking/tests.rs` covers successful jobs, refusal of picks and switches. `finish/reach_table.rs` follows the run and its receipt. None requires correcting a measured size after a refused build without picking again, then checking light, Undo and saved content on both routes.

### Reading the evidence

For id 209, for example, [U209](windows/U209/) takes Undo immediately. [S209](windows/S209/) starts from another copy, saves a normalized baseline and saves again after the attempt. All 268 answers agree across the pairs. 221 pairs have identical saved bytes and 47 add a row. In tools.tsv, T means tool first and S selection first. Start Front, Fit unless the probe says thin top or rebate (Top, Fit). Click named rows or the listed window coordinates in order, with Shift for subsequent picks. **bodythen** presses the tool between the body and the subpick without Shift. **twice** means advance to Count then confirm, **circle** continues to Y axis, **vertical** chooses Vertical axis, **shift** holds Shift on the first plane face. See [toolsweep.py](toolsweep.py), [extra.py](extra.py), [class_more.py](class_more.py), [further.py](further.py). Unused ids 213–214 and 220–222 were empty duplicates. The input column distinguishes an idle Return from an application. **open** uses the cancellation on Undo alongside the panel. **source** gives a route into the code, with the common branches above. The window JSON and frames are the primary evidence.

## 2 · Sketch on Face

**Proposed law.** On either route, report the one obstacle established by the click or current build, give the next usable action, and say when an accepted support can only make a fixed sketch.

[61 cells with intermediate words, final words, Properties and proposed responses](faces.tsv) · [56 neighbouring messages with their source guards](refusals.md) · [228 candidate strings](grep.tsv)

The class is support kind × route × current availability. Here S selects then presses and T presses then clicks. I used 29 paired targets and three rebuild sequences at 1320. I judge the tool's response separately from appended health. An instruction describing an eligible input can be literally true and still leave the person guessing. In particular the status may append an accurate failure even when the tool says only what to pick. I classify a fresh prompt after a genuinely empty preselection as adequate.

| Observed outcome | S | T | What it means |
|---|---:|---:|---|
| Sketch opened | 9 | 9 | Includes the two correctly disclosed fixed sketches |
| Empty selection, ordinary start prompt | 2 | 0 | Empty space or where a hidden body used to be |
| Correct cancellation or specific obstacle | 0 | 4 | Two sketch rows end the tool, one broken plane and one unbuilt body explain the problem |
| Initial prompt in place of a diagnosis | 19 | 0 | Press after a rejected or unsuitable pick |
| Compound requirement after a click | 0 | 17 | Several different causes get the same requirement |
| False cause and discarded click | 0 | 1 | A rebuild described as solving a sketch |

The last three rows account for 37 inadequate responses. Only one explicitly asserts a cause that did not happen. No file-loss test is implied by this table. The stale viewport action was discarded. The two cancellations explicitly say what happened.

### Targets and exact examples

* [Cylinder](parts/cylinder.solid), Front, Fit, (650,450). S first says “Selected the wall of Cylinder 1”. Press Sketch on Face and it says “Click a flat face or a plane to start a sketch on it.” T gives “To sketch on a face, pick a flat face of a part of its own”. This cylinder already is a part of its own. I would say “That face is curved. Pick a flat face or a plane.” The same pair covers the cone wall, sphere, fillet blend, patterned hole wall, imported frustum and curved triangle surface. The top of the cylinder succeeds on both routes.
* The flat box front, a flat imported bracket face, a flat face made by an earlier Extrude in the finished part, the top available while rolled back before Fillet 1, the cylinder top and both visible and hidden reference plane rows open the editor. “Line: click the corners. Return closes the outline”. The hidden plane is still a usable reference by row. A plane whose referenced Curve 999 is gone instead gets “Wait for the plane, or repair its face with Use Pick” on T, with the failure appended. A body with no result gives “The selected body could not be built: Cannot build this sketch because two outlines overlap.” A failed Fillet row with a surviving box gets the general requirement plus health.
* [Approximate body](parts/approx.solid), Front, Fit, (550,500). Both routes say “Sketch fixed where the face is now. The face has no lasting name because its body is built from triangles. It will not follow the part. Use Replace Reference when the face can be named.” This is a successful creation. A missing lasting name and a curved face require different answers.
* The box edge, a corner that resolved to that edge and the blend rim need “That is an edge. Pick inside a flat face.” The heading, body row and failed row are row clicks. Say to click the face in the view. A hidden part gives no viewport hit. There is no evidence there of which object the person intended. A click on its row does identify the hidden part. For the row beyond Roll Back, suggest rolling forward. Clicking a free or failed sketch row with the picker up ends it, e.g. “Selected Sketch 6. Sketch on Face cancelled”. All coordinates, orientations and per-case alternatives are in the TSV.
* [Rebuild](parts/lc2.solid), Top, Fit. Select Chamfer 1, type 2.8 over 3, verify, Return, press Sketch on Face while Chamfer is still selected, click actual top material at (500,430). [FlatHotTFalse](windows/FlatHotTFalse/) says “Waiting for the body of Chamfer 1 before running the command” then “The displayed part changed while solving the sketch. Pick it again”. No sketch was being solved. Say “The displayed part changed while it was rebuilding. Pick its face again.” S at the same point waited and opened Line. Escape to clear the selection before T gave “Finding the sketch face” then Line. See [three traces](flat.txt). These are observed orderings, not a guaranteed race outcome. In the earlier opening probes [Early1S and Early0S](resolved.txt), the flat imported bracket waited and succeeded, the cone waited then asked for a flat face. My earlier (650,420) hit on lc2 was over a cutout. Its generic message does not establish a refusal of a valid flat face during rebuild. I did not reproduce the by-hand generic answer on a verified flat rebuild hit.

### Where the reasons go

1. `commands/picking.rs::FeaturePicker::needs_picks` converts `sketch_support().is_err()` to a decision to open the tool. The reason is lost. In the opposite order `accept_sketch_support` takes the part or row and displays the error, clearing the temporary operand. `visit.rs::belongs_to_visit` handles unrelated sketch rows. `selection/topology.rs::take_tool_part` and `parts.rs::pickable_body` check a viewport hit earlier.
2. `finish.rs::sketch_support` checks a plane or calls `picked_face`. One known failed body without fallback and a known noncurrent body can be diagnosed by `require_built_input`. Wrong cardinality and failure of `flat_pick` converge on the same sentence. No current mesh, edge and curved face can all lack a flat normal. There is no “part of its own” test inside that fallback. `planes.rs::start_plane_sketch` uses the resolved frame directly.
3. `commands.rs` and `deferred_input.rs::pending_command_body` can queue the press on pending selected geometry. In `apply_deferred_input`, `After::Actions` compares captured and current drawn mesh identities. A mismatch removes the viewport action but always says “while solving the sketch”. Rejecting the stale click is sound. The reason needs to reflect the wait.
4. `finish/face_sketch.rs::start_face_sketch`, `take_face_sketch`, `Prepared::new` and `apply_face_sketch` wait for names, retry on a changed mesh, and attach or explain a fixed placement. Source-only branches include “this piece cannot be told from another” on an ambiguous exact mesh, “The body changed. Pick a flat face again.”, “Pick a flat face, then try again.”, “The geometry worker stopped before finding the sketch face” and “The sketch placement is invalid”. Changed intent, revision, editor or mismatched body can silently retire the pending result. I did not induce these, a failed document attachment, id exhaustion or a worker stoppage. Earlier guards can also answer “Wait for the body to rebuild before picking a part”, “Pick a visible part of its own” or “Wait for the selected body to rebuild, then try the command again”.

**Cost and tests.** Medium. Share a specific support diagnosis between both entries, keep the choice to start picking independent of the reason, and fix the deferred action wording. No geometry change looks necessary. Existing `finish/face_sketch.rs` tests supply mesh hits and pending state, including anonymous exact pieces, and check placement and cancellation. A route table must enter at the actual command and viewport or tree click and hold the replacement mesh across both orderings. The adjacent audit is broader than this repair. It distinguishes shared guards from legitimate choices and numerical domains. Examples include a good plane that lacks a name, two valid independent bodies passed to Pattern, a sketch already selected for a point Hole, and a count error conflating syntax and bounds. It is a source inventory of the listed families, not a count of observed false messages across the app or an exhaustive expansion of model and engine strings.

## 3 · A direction to a hidden row

**Proposed law.** Every omitted notice must be readable by following the closing from the current state, including leaving a tool or showing a hidden owning part when either step is needed.

[94 row attempts](rows.tsv) · [56 statuses](directions.tsv) · [76 checks of individual destinations](visits.tsv) · [recovery controls](controls.txt)

### Which rows are accessible

The class in `app/src/combine/tree.rs::marked_rows`, `mark` and `tree_rows` includes RolledBack, Suppressed, Waiting, Checking, Failed, Idle, Building and Built, with counts, edge changes, build notes and separate notice marks. `combine.rs::row_notice` supplies counts, repeats and combinations. A tree label is not necessarily an omitted health piece. For example a full count, suppression, rollback or idle repeat alone does not put a shortfall on the bar.

| Visible mark or label | Selected | Refused |
|---|---:|---:|
| Separate notice next to Union or Mirror | 10 | 10 |
| 2 of 6 cut | 2 | 4 |
| 2 of 12 cut | 10 | 4 |
| 4 of 4 cut | 2 | 2 |
| Failed | 8 | 6 |
| Waiting for Sketch 3 | 2 | 2 |
| Edge split | 2 | 2 |
| Ends elsewhere | 4 | 6 |
| Suppressed | 0 | 4 |
| Idle because Hole 1 is suppressed | 0 | 2 |
| Rolled back | 6 | 0 |
| **Marked** | **46** | **42** |
| Unmarked controls | 6 | 0 |

Each width contributed 23 successful marked clicks, 21 refusals and three successful controls. All 42 refusals had a hidden **body root**. All 42 selected after showing that root, including four replays on fresh copies with both parts hidden at load. A hidden failed reference plane still selected. A child flagged invisible inside a visible root also selected. Roll Back before Linear Pattern 1 leaves the row selectable and removes its cut notice from that state. Clicking Union 1 on the other part rolled forward. The first two scripts expecting a Roll Forward button after that click failed at both widths. I excluded their incomplete cases and recorded the transition in [Roll760 and Roll1320](more.txt). I did not hold transient checking or building marks or induce an exact-timeout label.

### What following each sentence did

| Actual ending | All omitted details reached | At least one blocked |
|---|---:|---:|
| The rest is in Properties | 2 | 0 |
| The rest is in Properties and at the other marked rows in the tree | 6 | 6 |
| There is more: select another marked row in the tree to read it | 3 | 3 |
| There is more: select a marked row in the tree to read it | 5 | 8 |
| There is more: leave the tool, then select a marked row in the tree to read it | 5 | 8 |
| **All closings** | **21** | **25** |

At 760, 13 worked and 16 failed. At 1320, 10 statuses fitted in full, eight closings worked and nine failed. Of 76 destinations, all 14 already in Properties were readable. Of 62 row clicks, 37 worked and 25 failed. I checked panel node text for the full count and every off-part sentence through Copy 6 or Copy 12, or “The bodies do not touch”. This measures available panel text, including scrollable text. The rows.tsv table measures selection by the resulting Name field. The two tables have different denominators. Some consecutive clicks entered dimension inspection. The table keeps the observed text and [separate single-click runs](another.txt) isolate “another”.

1. At 760 on [P6U](parts/P6U.solid), hide Part 2. “Hidden Part 2. There is more: select a marked row in the tree to read it”. Click Linear Pattern 1. “Selected Linear Pattern 1. The rest is in Properties and at the other marked rows in the tree”. Its copies are there. Click marked Union 1. “Hidden objects cannot be selected. The rest is in Properties and at the other marked rows in the tree”. Properties remains on the pattern. Showing Part 2 and clicking Union 1 exposes “The bodies do not touch”. [Replay](windows/D-P6U-760-Part2/).
2. Hide Part 1 instead. Click Union 1 once. “Selected Union 1. The bodies do not touch. There is more: select another marked row in the tree to read it”. Clicking Linear Pattern 1 gives “Hidden objects cannot be selected. The rest is in Properties and at the other marked rows in the tree”. [Replay](windows/FollowOne760-P6U-True/). P12U repeats it at 1320.
3. On [P12](parts/P12.solid), select the pattern. “Selected Linear Pattern 1. The rest is in Properties”. Hide Part 1. The panel clears. “Hidden Part 1. There is more: select a marked row in the tree to read it”. The only such row answers “Hidden objects cannot be selected. There is more: select a marked row in the tree to read it”. Starting Fillet and following “leave the tool” with Escape still cannot select it. Showing Part 1 first breaks the loop. [Visibility sequence](windows/Last760/) and [tool sequence](windows/Follow760-P12-1/).

**Cause and cost.** `health.rs::health_pieces` takes short notices and failures from the tree regardless of root visibility. `refresh.rs::show_edit_status` and `StatusPieces::closing` price the omitted owners by Properties and picker state. `picks.rs::pick_item` rejects descendants of a hidden body before selection. No other mark-specific refusal was needed to explain any of the 42. Small to medium if the selection rule stays. Carry visibility of owning body roots into the omitted suffix, including grouped owners, and price the actual closing at each prefix. For the single hidden owner try “Show Part 1, then select Linear Pattern 1 in the tree”. For mixed ownership keep the Properties direction and identify which parts must be shown. Preserve the tool exit when needed. A separate read-only inspection path would touch selection and command semantics and cost more. I have not fitted proposed words.

`refresh/tests/bar_answers.rs::every_omission_leads_to_the_whole_notice` does click real row actions and check panel text. Its notice kinds, one to three rows, panel states and widths lack a hidden owning part. Add visibility before and after selection and follow each priced direction, including the visibility toggle, Escape and the actual row click. `bar_fit` and `bar_history` alone cannot prove that a marked destination accepts selection.

## Method and limits

Release build in the assigned worktree, with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo build --release --offline -p solid -p solid-remote-client`. [Build output](build.txt) reports 1.83 s with configuration warnings. No other revision built, no test suites or demos run, no source or tracked files changed, no commit. Fixtures are private copies and variants of the by-hand parts, barfit4 evidence and saved review parts. For imported geometry I opened existing Solid documents containing the imports. I made small private fixture variants for dimensions, shape, placement, visibility, failed references and sketch contents. Some probes are synthetic boundary conditions.

[Driver](driver.py) and [capture helpers](study.py) use hidden release windows with their own file path, data and locks. Sizes were 1320 × 820 and for directions also 760 × 820. I used whole JSON nodes for status, panel and field values, and read typed values back before Return. The trace previews shorten replies. The per-state JSON is the evidence for the words. The ledger includes mapping, retry and control windows as well as the counted samples. [All 751 launches](closed.txt) have a remote quit in the trace, exit 0 and a gone check by pgrep. The final worktree status was empty and no app of mine remained.

Scope is the listed command paths and reachable examples, not every mathematical cause of geometry failure. There is no invented numeric cell for a tool without a first-entry size. Some probes intentionally reached an earlier check or succeeded. In particular the large Cut and Rib inputs also encountered geometry errors, so they do not establish size limits. The face table uses settled replays for the named surfaces. I excluded duplicate opening probes, misses, and a presumed wall that actually selected a flat face. I counted the edges and empty clicks according to what the window identified. There was no induction of stale revisions, out-of-process crashes or resource exhaustion. This is measurement only.

