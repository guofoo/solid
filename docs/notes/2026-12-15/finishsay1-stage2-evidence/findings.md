# finishsay1 · N-372

The branch began this stage with a fast-forward of main to `fc9d1bb9`. All changes are local. The three remaining creation examples are in the changelog. Retry, restoration of a feature form, visits and feature replies have no implementation changes here. The Save test fixture changes only Loft with nothing picked.

**Final results.** All 61 measured F cells and both added cases passed, as did the 198 H cells and the direct refusal, the three small window cases and the separate roundoff check. The bar and finish run passed 144 tests, the guards 35, the engine 463, the app 1390 with four ignored. All 34 demos passed and all 39 volumes matched. There were no failures on the final restored build. The isolated removals failed on content, as required. The run ledger includes the earlier failed build.

## F · What stopped the sketch

A press now keeps the failed support check in `FeaturePicker::needs_picks`. The press and the tool click use `State::sketch_support`, with `State::sketch_face` also serving placement. Neither route installs a hidden row as a selection. Its refused click leaves the row ID on the receipt, consulted only for an empty pick on the same document revision. The picker stays open for another try. `app/src/finish/support.rs` writes the following words in one exhaustive match. P below stands for “Click a flat face or a plane to start a sketch on it.”

| Obstacle | Answer, using examples from the fixtures |
|---|---|
| No viewport hit while picking | No face here. P |
| Nothing selected before pressing | P |
| Multiple picks | More than one item is selected. Click one flat face or one plane. |
| Named curved face | The wall of Cylinder 1 is curved. P |
| Curved face with only an origin | That face on Fillet 1 is curved. P |
| Edge | You picked Box 1 edge (front / top). Click inside a flat face. |
| Body or failed feature row | You clicked the Box 1 row. P · You clicked the Fillet 2 row. P |
| Part heading | Part 1 is a heading. P |
| Sketch selected first | Sketch 6 is a sketch. P |
| Hidden part | Part 1 is hidden. Show Part 1, then click a flat face. |
| Past Roll Back | Fillet 1 is rolled back. Roll forward, then click a flat face. |
| Body with no result | The selected body could not be built: Cannot build this sketch because two outlines overlap. |
| Still building | Wait for the selected body to rebuild, then try the command again |
| Unresolved plane | Wait for the plane, or repair its face with Use Pick |
| Body changed before completion | The body changed. Pick a flat face again. |
| Pick lost | The face is no longer selected. Click a flat face. |
| Input not displayed separately | Box 1 is not displayed separately. Click a face on the displayed part. |
| Mesh replaced during a solve | The displayed part changed while solving the sketch. Pick it again |
| Mesh replaced during a rebuild | The displayed part changed while it was being rebuilt. Pick it again |

`deferred_input.rs` remembers a rebuild through replay, even after the waiting flag clears. The control, edited field, focus, action and stale mesh messages use that distinction, as do the two busy messages. The source guard checks the writer, the picker entries and the old compound sentence. `face_first` expects the diagnosis on the opening press as well as on the refusal. Its generated edge 0 is front/right. The measured click in the other document is front/top.

The table sends toolbar, grouped tree and viewport widget actions with hits taken from each document's actual mesh. It reads the bar at 760, button and picker, editor and document JSON. The separate hidden-window checks use pointer positions and whole JSON nodes. The 29 target pairs cover box, rolled stock, visible and hidden plane, cylinder top, nested feature face, flat import, flat triangles, cone, imported frustum, cylinder wall, sphere, blend, patterned hole wall, curved triangles, two misses, hidden row, past Roll Back, edge, corner, rim, two sketch rows, heading, body, failed Fillet, broken plane and unbuilt Extrude. Three Chamfer orderings complete the 61. The display answer is held and released by the test. The successful clear-first case releases the new mesh before the click. An extra test clicks before release, which correctly asks the person to wait. Another selects two rows.

The original failures were the seven curved targets, hidden and rolled rows, three edge hits, heading, body and failed row on both routes, two misses only with the tool up, two sketches, broken plane and unbuilt body only with selection first, and the discarded queued hit. That is 36 paired failures and one stale click. The 24 previously correct results include nine openings per route, with one fixed sketch on each, two plain prompts, two cancellations and the two specific refusals. The first experimental run recorded 38 mismatches because its clear-first press still had the old mesh at the click. See [the first attempt](redF.txt) and [the corrected ordering](redTargets.txt).

## H · Getting to an omitted notice

`picks.rs` shares the root's visibility check with `refresh.rs`. A receipt remembers a refused tree target. The bar carries each hidden owner’s row, part ID and heading with its pieces, including on a refit. Each candidate prefix looks only at its own omitted suffix. It lists each part once and excludes the notice already in Properties from the rows to visit.

| Omitted destinations | Example ending |
|---|---|
| One hidden owner | There is more: show Part 1, then select Linear Pattern 1 in the tree |
| Already in Properties plus hidden | Read the notice in Properties. Show Part 2, then select Union 1 in the tree |
| Mixed visible and hidden without Properties | There is more: show Part 1, then select the marked rows in the tree |
| All hidden on two parts | There is more: show Part 1 and Part 2, then select their marked rows in the tree |
| Active feature picker | There is more: leave the tool, show Part 1, then select Linear Pattern 1 in the tree |
| Refused click | Show Part 1 to select its rows. Then select Linear Pattern 1 in the tree to read the notice |
| Refused click with another omitted notice in Properties | Show Part 2 to select its rows. Read the notice in Properties, then select Union 1 in the tree |

When the omitted suffix is visible, the prior Properties, other marked rows, another marked row, a marked row and leave-the-tool endings still apply. No closing is charged when everything fits. The companion to `every_omission_leads_to_the_whole_notice` uses P6U, P12U and P12 at 760, 1000 and 1320, before or after hiding either or both parts. It starts empty, on a pattern, on a Union, inspecting dimensions, or with Fillet up. It prices literal expectations, reads Properties first where directed, uses Escape for the tool, checks the visibility boxes, clicks the actual list rows and checks each whole notice. A separate refused click verifies the selection stays empty. The 56 measured states originally had 25 incorrect directions. There were 90 more failures in 142 extended states. See [the original failures](redH.txt). The first green traversal made 76 and 184 notice visits respectively. A follow-up test exposed the duplicate show step when the refused ID arrived after the first fit. The receipt now carries that ID before fitting.

## Three smaller changes

* Loft asks “Pick the first closed sketch section for Loft.” With one section it still asks for another.
* `planes.rs::take_plane` checks the proposed pair with `SketchFrame::midway`. Both engine paths use the same geometry. New pairs get “The two plane faces are not parallel.” Existing references that turn get “The two plane faces are no longer parallel.” The engine test builds a parallel pair before turning one support.
* `fields.rs::keep_nonzero` uses the engine’s finer drill reading only where a three-decimal reading or six-decimal field would otherwise say 0. This also corrects the former field expectation at 0.0000001. Actual signed zero still reads 0. Precision increases to nine decimals, then scientific notation for magnitudes below 1e-9. The pre-existing uncertainty rounding of body measures stays in force. Sketch closing and circular copy names retain the original half-thousandth threshold independently of the label. The sketch tests use that numeric boundary as their oracle.
* Affected wording includes all three Linear Pattern spacing receipts (axis, picked edge, cylinder), Fillet and Chamfer run lengths, Move and Rotate, sketch coordinates, dimensions, segments, joins, rounding and tangent radii, measurements of gaps, angles, diameters, areas and edges, and mass, density and export readings where those formatters would have erased the number. The six-decimal field fallback also reaches accepted or refused field-value sentences. [Call sites](formatters.txt) list the scope. The directly replayed tiny receipt is “Linear Pattern 1: 3 of Box 1 along X, 0.000001 mm apart”.

