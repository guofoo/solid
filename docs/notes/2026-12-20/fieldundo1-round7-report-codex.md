# fieldundo1 round 7

**A first click could lose the earlier Size before there was even a starting point.** With Line, Circle, Rectangle, Centre Rectangle and Slot, replacing the good size with `abc` before that click left `abc` after Undo at `ac506024`. The retry saved none of the intended geometry. Today’s main and the repaired branch recover 7 or 30 × 20. I also found 20 losses after saving a valid, unapplied draft.

**All 77 losses relative to main are repaired.** Final head `6336528c` passed 639 module tests with zero failures and one expected ignore. The 56 known failures inside the dimension ask remain open under N-616.

Times from `date`, 20 December 2026 PST. Turn 1 ran 08:02:39–08:17:14. Turn 2 started 08:55:34, finished testing 10:50:36 and checked both trees at 10:51:20.

## Comparison

[Cell results]($D/cells.tsv) include Undo, expected text, status and saved figures. [Red cases and panic locations]($D/red.tsv) list each failure individually, including take-outs. All logs are beside [this report]($D/report.md).

| Build | Earlier entry back | Lost where main recovered | Neither recovered |
|---|---:|---:|---:|
| Main `3852fa17` | 147 | 0 | 0 |
| Before `ac506024` | 70 | 77 | 0 |
| Repaired `6336528c` | 147 | 0 | 0 |

The other 27 cases are separate.

- **23 departures without submission.** Main recovered all 23. The old branch ended 22 visits and head ends all 23. These cover Tab, Fit, tree, four toolbar Undo sequences, Select and Dimension first picks, and 14 unrelated gate inputs including nine constraints. In the widget test, toolbar Undo followed by gated Line Return revived 7 on the old branch. CT saw 9 in the window. Head keeps 9 and saves the end at (−52.512, −55.008). I did not replay a native window.
- **Three replacements.** Both builds clear Size on Escape and restore 3 after saving −1 by Save or Cmd+S following a valid 3. Neither brings back the discarded draft.
- **One branch-only record check.** Line must clear a prior Size refusal. This makes 174 branch cases and 173 shared cases. The two additional tests for ended records and a later press are outside those counts.

The table uses the field lists, gate inputs, tools, copy and relation commands. It checks the actual Undo before retry and reads the saved document. A click that ignores Size is checked against the geometry it made. The gate classification rows retry a guide line. F3 drives the exits with support held unchecked.

## Red at the table commit

All eight failing tests collected their rows at `outcomes.rs:52:9`. There were 82 distinct red cells, 78 text mismatches and 68 file mismatches, with overlap. The following groups name every red case. Four had only a table error.

| Test under `law_u_h_` | Red | Cases |
|---|---:|---|
| drawing | 15 | CD1/F1 Line, F4 Circle, F5 Rectangle and Centre Rectangle, F6 Slot, each click with zero or abc, using 0 20 for rectangles. Also Centreline abc, Path 0, Arc second 0, Trim 9 and Point 9. |
| first_point | 6 | The same five sized tools clicked with abc, plus Centre Rectangle Return, a figure error. |
| picks | 12 | CD2/F2 missing Fillet and Offset by Return with 9 or abc, F7 Fillet wrong line, F8 Fillet button with line selected, F9 Offset wrong centre, both misses and blank Offset. Offset button 9 and geometry 0 had only ordering errors. |
| support | 4 | CD3/F3 Line click, Offset button and Offset pick during the check, plus Line Return after toolbar Undo. |
| other_pick_commands | 10 | Missing Convert, Horizontal, Vertical, Parallel, Perpendicular, Tangent, Equal, Coincident, Fix and Midpoint. |
| input_kinds | 14 | Gated Fillet, Mirror, Row, Ring, Offset and clicks with Line, Rectangle, Circle, Centreline, Slot, Path, Trim, Centre Rectangle and Point. |
| save | 20 | Save and Cmd+S for each of FilletRadius, PatternCount, PatternSpacing, RowCount, RowSpacing, RowDirection, RowSecondCount, RowSecondSpacing, FilletPicked and OffsetPicked. |
| open_forms | 1 | RowCount no pick by Apply Row, a retry targeting error. |

Main and head save F1 at (6.261, 3.130), length 7 mm. F2, F7 and F8 give Fillet radius 7. F2 and F9 Offset give radii 4 and 11. F3 gives the 7 mm end near (−54.176, −56.117) and radii 4 and 11. F4 gives diameter 7, F5 gives 30 × 20 and F6 gives width 7. The five ignored clicks recover 7 even where the file was already right.

Both builds kept the no-pick Fillet 3 and Linear Pattern 4 by Return and Apply, Cut with body alone 12 and one item, Row with no pick 4, Offset with point selected 7 giving radius 11, oversized Fillet back to 7, the Size Returns and the wheel case. Row Spacing oops recovered 14 and saved (29, 10). Count 1 recovered 4. Three Undos after 4, 1, x showed 1, 4, 2.

## Merge and table corrections

`7874560b` merged `3852fa17` cleanly. The batch changed history omissions, free-sketch support and replies, entry tests and the source guard’s tap accounting. The merged build succeeded. I found no regression attributable to the batch.

At that head every text check passed. All 13 remaining red cells were table faults. Commit `8e243e30` corrected them.

- Seven Offset pick cases and two saves sorted formatted radii as 11 then 4. Sorting numbers preserves the hand figure 4 then 11.
- Both Centre Rectangle first-point cases also store the construction diagonal √1300 ≈ 36.056 alongside sides 20, 20, 30, 30.
- Row’s retry at (17, 10) hit the centre within the 8-pixel tolerance. At (18, 10) the test checks Curve 1 and the same four centres from (15, 10) to (45, 10).
- Missing Convert leaves the stored guide unchanged. Six points from a solved pose were an incorrect expectation. The test now compares the entire original geometry and checks for no new points.

In trialA, `main-tests.diff` applied cleanly. I added the same figure corrections and changed the departure expectations for toolbar Undo, Tab, Fit, tree and unrelated gate inputs to main’s earlier entry. The patch already accounted for projected picks and omitted the branch-only record. I reversed the test changes and committed nothing there.

## Exit inventory and mechanism

I count **13 routes and 39 grouped endings**. Before, 21 answered explicitly, six ended by widget or lifecycle and 12 lacked an answer. After, 36 answer explicitly and three end by widget or lifecycle. [Detailed inventory]($D/list.md) includes the separate ask handoff.

| Route | Outcome |
|---|---|
| 1. Viewport drawing click | Size consumed into a corner, join, outline or slot ends the visit. Bad syntax, range, geometry, close, support wait or an unused Size now keep it. |
| 2. Size Return or Enter | Add, Slot, Path, Preview and CheckJoin take it. Wrong stage, missing start, value and geometry refusals keep it. |
| 3. Begin sketch picks | Opening Fillet or Copy with insufficient selection now keeps Size. The same command can cancel. |
| 4. Sketch command or pending copy Return | Clearing Size takes it. Failed radius, chain, direction, count, distance, pick or model checks keep it, now including erased Size. |
| 5. View pick | Wrong, missing, incomplete and waiting-for-distance picks now keep Size. Ready picks proceed to Apply. |
| 6. Apply picks | Fillet and nonpattern Copy answer by edit. Missing immediate picks and ignored Size in Convert or Relation now keep it. Stale sessions close. |
| 7. Support gate | TypedSize, Picks and ApplyPattern retain their answers. Drawing Click, size Command and waiting Pick now answer too. Other inputs carry no unheld text. |
| 8. Row or Ring | Apply or final Return answers for Count, Spacing, Direction and second fields. Selection, layout, parse, range, seed, pivot and model errors refuse. Identical or applied settings end the visit. Earlier Returns advance. |
| 9. Pattern cancellation | Cancel, Escape and command switches close the form. |
| 10. Feature Return, Apply or axis pick | Value and Count stay for absent picks or invalid operands, IDs, value, count, plane or axis. A pending build or pattern takes them. Sweep may defer before reading. |
| 11. Copy name Return or Save Copy | Empty name and disk error refuse. Success, cancellation or replacement closes. The file worker answers disk failure. |
| 12. Save or Cmd+S | Unchanged and valid open-form drafts now keep Undo. Valid text becomes the fallback. Restoring the fallback closes the invalid draft. |
| 13. Escape in Size | Widget replacement clears Size or the open form cancels. |

The six disabled placement fields have no submission. Rust requires an outcome on every return from drawing and pick helpers. Command and feature helpers return optional answers for delegation or deferral. Their callers answer once. The gate matches every input kind. A drawing consumes Size into its draft before the worker may write. A later press cannot claim an earlier departure. An existing refusal is remembered separately for the last edited field.

The guard follows all module declarations and production `#[path]` references. Exemptions require file and function. `viewport_actions` and `enter_form` came off the list. `size_action` names its actual delegates. A text scan cannot follow aliased field IDs or prove that the returned answer is correct.

## Runs and take-outs

Release, offline, four build jobs and four test threads, serial foreground runs. CPU limits were 3,600 seconds and 43,200 for modules. Seconds below are wall time from `date`, including builds. P/F/I means passed, failed and ignored. Turn 2 built the app test binary **31 times and ran it 36 times**. Turn 1 added five successful no-run builds of 34.58, 15.61, 18.53, 21.69 and 15.77 Cargo seconds.

| Run | Exit | P/F/I | Seconds |
|---|---:|---:|---:|
| Table commit | 101 | 5/8/0 | 39 |
| Merged | 101 | 8/5/0 | 71 |
| Corrected figures | 0 | 13/0/0 | 30 |
| Head with typed geometry equality | 0 | 13/0/0 | 25 |
| Main | 0 | 12/0/0 | 75 |
| Record and later-press controls | 0 | 2/0/0 | 8 |
| Restored table and controls | 0 | 15/0/0 | 30 |
| Guard pair by name | 0 | 2/0/0 | 1 |
| Sources | 0 | 27/0/0 | 2 |
| Seven guards | 0 | 54/0/0 | 58 |
| Ask ends, visits, edit gate, sketch copies | 0 | 144/0/1 | 1171 |
| Restored pattern checks | 0 | 1/0/0 | 15 |
| Final requested modules, once | 0 | 639/0/1 | 4995 |

Each of the 22 take-outs below ran alone and exited **101**. I restored the tree after each. The last two pattern checks followed the focused run. In the panic column, T means the collected cell assertion at `outcomes.rs:52:9`. Other bare locations are in `outcomes.rs`.

| Removed | P/F/I | Seconds | Panic or broken cells |
|---|---:|---:|---|
| Drawing Refused | 0/1/0 | 8 | T, 15 drawing |
| Drawing Took | 0/1/0 | 7 | 615:9 SketchSize retained its refusal |
| Pick Refused | 0/2/0 | 8 | T, 11 picks and 11 other commands |
| Pick Took | 0/1/0 | 6 | 615:9 FilletPicked retained its refusal |
| Pick Closed | 0/1/0 | 7 | 635:5 closing the stale pick session left Size refused |
| Command Refused | 0/2/0 | 13 | T, 2 picks and 4 forms |
| Command Took | 0/1/0 | 6 | undo.rs:487:5 the refused Size record survived Line |
| Feature Refused | 0/2/0 | 13 | T, 5 open forms and 10 forms |
| Feature Took | 0/1/0 | 7 | 615:9 FilletRadius retained its refusal |
| Save Refused | 0/1/0 | 8 | T, 20 unapplied drafts |
| Save Closed | 0/1/0 | 7 | 624:5 Save restored 2 but retained the rejected Radius |
| Gate Pick | 0/1/0 | 14 | T, 1 support |
| Gate Click | 0/2/0 | 39 | T, 1 support and 9 inputs |
| Gate Command | 0/2/0 | 29 | T, 1 support and 5 inputs |
| Gate TypedSize | 0/1/0 | 12 | T, 1 support |
| Gate Picks Size | 0/1/0 | 13 | T, 1 support |
| Button departure | 0/1/0 | 23 | T, 4 toolbar cases |
| Later press | 0/1/0 | 9 | 647:5 a second press resurrected the departed field, 7 instead of 9 |
| All declarations | 0/1/0 | 6 | sources.rs:636:5 both.rs excluded |
| Production path | 0/1/0 | 8 | sources.rs:637:5 tests/child.rs excluded |
| File qualification | 0/1/0 | 8 | sources.rs:668:5 another.rs accepted clear_size |
| Gate Picks pattern | 0/1/0 | 16 | T, 1 Row gathering picks |
| Gate ApplyPattern | 0/1/0 | 16 | T, 1 Row and 2 Ring |

All six earlier 3,816-cell tables reported zero writes after Undo. The only ignored test was `law_u_e_the_asks_refused_text_keeps_its_visit`. The companion measurement still reports 56 of 64 broken. The requested filters selected 640 tests. Round 6’s 708 included 112 finish and two deferred-input tests outside these filters. I ran no whole crate, ignored test, window, demo or extra round 6 filters.

## Changelog and repository

The old entry tied lost history to taking text, promised Undo generally after refusal, said Save restored applied values and used Direction Q. The new wording explains simple departure, refusal of the last edited field including ignored Size, and Save leaving an open form out of the file. Radius 3 stays 3 and becomes the fallback after −1. Spacing “oops” replaces Direction Q. The ask warning is unchanged.

[Full 96-line `git log --oneline c11e1b9d..HEAD`]($D/git-log.txt) includes the merged history. The branch commits are

```
6336528c Check refusal records at each take and stop a second press reopening a visit
8e243e30 Read circle radii numerically, target the Row seed and check both stored sketch layouts
7874560b Merge branch 'main' into fieldundo1
8c0341cf Describe field departures, refused entries and what Save keeps in an open form
b693e05d Check every module declaration and scope field reader exemptions by source file
fce67bbf Answer for Size from the click, command and pick outcome and keep unapplied form drafts
ac506024 Exercise unheld field exits through Undo, retry and Save before the repair
```

`git status --short` was empty in runE at `6336528c` and trialA at `3852fa17`. The branch diff against merged main passed `git diff --check`. The wider check from `c11e1b9d` exited 2 for whitespace in imported docs only. Nothing was pushed.
