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

