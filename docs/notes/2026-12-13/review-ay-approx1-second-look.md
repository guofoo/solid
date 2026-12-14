# Review AY's second look: `approx1` at `2c39d25f` (Codex), 2026-12-13, 21:46 to 22:11: clean by N-101

The reviewer's report-2.md, word for word (its links point into its own evidence folder,
`look2/`, in the session's scratchpad, which is not kept here). Its prompt:
`review-ay-approx1-second-look-prompt.txt`. What followed: the merge `46e4a361` and
decision N-318.

---

Clean by N-101

# Review AY, second look at approx1, 2c39d25f

No lost work, wrong part, wrong number or red test on the submitted head. I found gaps in coverage and wording. All requested probes ran.

## Findings in order of weight

1. **The new guard silently skips some future variants.** In a private copy insert `#[allow(dead_code)] AyMarked,` at the start of Command in state.rs without registering it. Run `routes_come_from_the_code_s_list` with the runtime enum isolated as below. [It passes](look2/attributed.out). The parser in approx1.rs strips only `#[default]` before reading an identifier. A leading # otherwise gives an empty name. The current 58 are all accounted for.
2. **Three excluded commands or results can restore a failed or approximate view.** In two hidden windows sharing a private lock folder, open the same failed link copy, then choose [Open Anyway](look2/win/other-prompt-1.txt) in the second. It [opens failed at 20318.584](look2/win/other-anyway.png). Contrary to “nothing is read”, file_commands.rs lines 181–191 read the bytes before FileResult::Elsewhere. Approval reads again or continues recovery at lines 200–207. This is as much a path as SaveConflict → Reload. On the shaft at spacing 5, select Chamfer 1 → Edges. The [plain shaft](look2/win/exits-cancel-during.png) gives way to the patterned shaft both on [Cancel Edges](look2/win/exits-cancel-after.png) and on [W for Move](look2/win/exits-tool-after.png). Select Linear Pattern 1 and [both give about 28300 with the kernel reason](look2/exits.out). The latter two restore a view without editing the recipe. Count Elsewhere's Open arm, CancelEdges and Tool during a visit as unheld under the question's screen criterion.
3. **The bar can retain earlier wording.** Open the failed link and pick Fillet 1 as soon as the failure appears. Wait for dimensions. [The panel names Line 2 but the bar still says “beside an edge”](look2/win/early-firstclick.png). [Reselect](look2/win/early-secondclick.png) to get the name. Same on the flange for Circle 1 and on the link via Open Anyway. No false edge or number. Already recorded for the link at CHANGELOG.md lines 185–186.
4. **Two passages in the untagged entry disagree.** Read lines 14–22 alongside lines 206–208. The latter still call the old 5.5 discrepancy current. Also, “the part before it” describes a last-row failure. Add the table's 1 mm Chamfer after Fillet 1, then type 5.5. Fillet 1's own panel gives 20318.584 while [the finished part](look2/win/later-root.png) retains the chamfer at 20211.932. The failed feature is omitted and later features can still build.
5. **Two small record qualifications.** Read cells 69–72 and 81–82. The Shell 20 case reports a later Up to Next obstruction. For the enclosure fillet the typed radius 35.5 is half a millimetre over the per-side allowance, with two fillets needing 71 across the named 70. The cap case names wall height. “Just over the limit” fits the eight probes more precisely than “over the width its failure names”. The hand-back's 88 failures include four unchanged Shell messages.

## Evidence by request

### 1. Merge and scope

I read the first review, N-313, the closing message and hand-back, then compared the trees. [audit.py](look2/audit.py) and [its output](look2/audit.out) use the merge base `dbf8c594`, parents `fb9e4389` and `29429fef`, and merge `fe5792df`. The [file ledger](look2/merge-files.tsv) includes modes and object IDs for all 293 paths. All 283 paths unique to main and six unique to approx1 match their respective parent. On the four shared paths, each parent's added and deleted lines match its contribution as measured from the other parent. I found no main work lost or altered.

- `app/src/refresh/tests.rs` registers approx1, bar_fit, rename_exits and field_numbers. Both sides of the reported conflict survived.
- `app/src/combine.rs` keeps the main changes and adds the preview decision. `app/src/replies.rs` keeps main's changes and consults the decision.
- `CHANGELOG.md` keeps both entries, including a contradictory known problem discussed above.

The diffs from [parent one](look2/diff-1.txt) and [parent two](look2/diff-2.txt) exclude docs. Main at `55da3e89` had advanced only in docs. [Rechecked at 05b5cd75](look2/later-main.out) with the same result. [Main to head](look2/head.stat) excluding docs gives ten files, +988/−2. Production changes comprise `BuildList::takes_preview` and one call each in replies.rs and replacement.rs. The closing commit changes tests, their record and the changelog. No change under vendor or new kernel type in app. Tagged changelog bytes match main.

### 2. Words, figures and history

The [cell comparison](look2/cells-audit.tsv) checks every key in order and the full state and size strings, including the final approximation's reason. For failure text the script reverses only the added edge wording, then requires exact equality. Both records contain 92 distinct cells, each equal to its own document's Open. Of 88 failed cells, 84 gained edge names. Four Shell cases retain their original words. Four approximate shaft rows lost trailing spaces. Only the 16 Union cells gained two fields. The actual test uses recorded Open for every route including Open. I independently compared the [fresh run](look2/actual/) with its own fresh Opens using [compare.py](look2/compare.py).

In `app/src/refresh/tests/approx1.rs`, `the_typed_route_takes_no_preview_after_its_final_failure` steps the display replies. It finds the unnamed refusal with pending [7, 8], requires another answer and a kept body with the failure through all remaining display replies. Once history and repair replies run, the body must be current and exact at 20318.584, the edge named and nothing pending. Fresh Open must give no approximate display answer and end on the same line.

The [typed intermediate frame's text](look2/win/link-result-3.txt) really says “beside an edge this fillet runs on to from the edge picked” in both bar and panel. The final name is “Extrude 1 edge (Line 2 / top)”, reached from Line 1 / top. The interim explanation is less specific and still true.

### 2, 4 and 6. Hidden windows

I used private file copies and the head release binaries. [Window checks](look2/windows.out) and [additional checks](look2/side.out) contain the row, measure and reason comparisons. The [captures](look2/win/) include Solid's own window grabs and remote text. The cells record state, size and failure reason. They do not specify the full status receipt or advice. Each of the following showed “Fillet 1 (failed)” with the recorded size and cause in the panel. On settled row selection the bar included the same cause.

| Document and route | Volume in mm³ | Face width and edge |
| --- | ---: | --- |
| Link 5.5 TypedNear | 20318.584 | 5 mm, Line 2 / top, reached from the pick |
| Link 6 Rebuild (Ctrl+B) | 20318.584 | 5 mm, Line 2 / top |
| Bracket 50 Redo | 95984.584 | 10.7 mm, Line 4 / Line 5 |
| Flange 8 Open | 103623.549 | 7.5 mm, Circle 1 / top, after reselection |
| Link in Union 5.5 UndoBack, Open and TypedNear | 20318.584 inner, 44318.584 outer | 5 mm, Line 2 / top |

For UndoBack I typed 5.5, returned to 4 and undid the repair. Open used a copy of that save. [UndoBack](look2/win/union-undoBack-final.txt) and [Open](look2/win/inneropen-result-final.txt) both showed “Fillet 1 (failed)” and “94 x 10 x 24 mm, volume 20318.584 mm3”. Selecting Union 1 showed “94 x 20 x 73 mm, volume 44318.584 mm3”. Immediately after typing or UndoBack the bar summarized “Fillet 1 failed and is left out. Every other feature of Part 1 is built” and the disjoint Union. Selecting Fillet 1 again gave the named reason and “Union 1: The bodies do not touch”.

At 5.5 and 6, after settling, I selected Mirror 1 and then Fillet 1 at [640](look2/win/link-selected640.png) and [1320](look2/win/link-selected1320.png) wide. The edge count notice was whole. The separate failure readout at 5.5 initially ended at “A 5.5 mm fillet needs” at both widths. At 6 I scrolled the readout at both widths to [the final advice](look2/win/width-scrolled640.png). This matches the fixed-height scrolling described at CHANGELOG.md lines 137–138. The bar showed the full reason and “Type a smaller radius” in two lines at 640 and one at 1320. Undo to 4 cleared all failure words from tree, panel and bar and restored 19598.262 at both widths.

### 3. Guard and coverage

I independently matched all 40 Command, nine Discard and nine FileResult names in state.rs to the 18 routed, 20 excluded and 20 uncovered entries. The test reads the actual file via `include_str!` and `code_alone`. It also verifies the listed routes exist. The mappings are manual. The guard cannot tell whether a route actually exercises the command attributed to it.

I used a private archive with its own target. [inject.py](look2/inject.py) compiled the runtime against an unchanged copy of the enums during the three additions and the attribute probe. This let the unchanged guard read the mutated state.rs without Rust rejecting nonexhaustive matches first. The duplicate and repair probes use the ordinary module again.

| Mutation | Guard output | Seconds |
| --- | --- | ---: |
| [Command](look2/AyCommand.out) | Command::AyCommand is in 0 lists | 11 |
| [Discard](look2/AyDiscard.out) | Discard::AyDiscard is in 0 lists | 4 |
| [FileResult](look2/AyFileResult.out) | FileResult::AyFileResult is in 0 lists | 4 |
| [Rebuild in two lists](look2/duplicate.out) | Command::Rebuild is in 2 lists, routed and not held yet | 13 |
| [Attributed Command](look2/attributed.out) | Passed despite the omission | 4 |

I read the six exclusion groups.

- Save, Save As, both exports and their replies do not themselves change the geometry. NewPath remembers a path and says “Ready” (file_commands.rs line 329). Its group's reason “it writes a file” does not describe it. Entering 5.5 and pressing Save without Return committed 5.5 and showed the correct failure at 20318.584. The field loses focus before dispatch (actions.rs), a variation on typing outside the table.
- Close and Quit end the window. Discarding a backup leaves the document as it was.
- Elsewhere can lead to Open Anyway. See the finding above. The Save Anyway arm continues a write.
- Section, Display, Fit, View and Perspective are view operations. Colour changes the saved colour without changing the solid's recipe.
- Tool and CancelEdges leave the feature definition alone. An Edges visit temporarily asks for a different view. It sets repair_view (edge_edit.rs line 328), and ending it clears that view and calls document_changed (visit.rs lines 70–86). A tool change can end the same visit (commands.rs line 141).

All prior named omissions are accounted for. The third list covers New, Recent, Import and Imported, Add, Combine, Finish, Pattern, Sketch, Plane, Duplicate, DeletePart, RemoveFeature, EditEdges, FinishEdges, TakeAwayLostEdge, UsePick, SelectAll, PickHeading and Part. The changelog translates these and separately mentions drags and sketch and hole edits, which need not be enum variants.

### 5. Repair removed in isolation

With the disjunct `!self.s.root_builds.takes_preview(id)` removed at replies.rs line 378 and every registration present, [the private run](look2/lineout.out) had 23 passes and eight failures in 293 seconds. No timeout was involved.

- `the_link_typed_to_5_5_and_the_same_file_opened_show_the_same_failure` and `the_typed_route_takes_no_preview_after_its_final_failure` saw a current approximate 19126.400, no failure and ultimately no pending work.
- `table_link_at_5_5_{0,1,3}` and `table_link_at_6_{0,1,3}` account for ten cells. At both radii TypedNear, UndoBack, Redo, HeldFar and HeldRepair ended at “about 93.989 x 10 x 24 mm, about 19000 mm3” with no reason. All fresh Open answers stayed unchanged. See [both live comparisons](look2/comparison.out).
- The guard still passed. The engineer also unlisted Rebuild, explaining the ninth failure. [Byte comparisons](look2/restored-files.txt) confirmed the restored sources used for the [rerun](look2/restored.out).

### 7. Changelog against the runs

The old failure was reproduced by the first review on the tag and again here with the single check removed. Typing and opening now agree in all measured cases, including the Union. Both body publication sites consult the same decision. The record has 16 routes for four links, four routes for three more cases including Shell and the shaft, and two routes for eight other width or height limits. The [per-case text](look2/case-check.txt) shows the qualifications above. The three omitted no-width finishes are shaft Chamfer 1, cap Fillet 1 and cap Chamfer 1. The “not checked” list covers all 20 current third-list entries, with the additional gestures described earlier. It inherits the classification gap in finding 2.

The table checks the settled answer. It cannot by itself rule out every transient on the eight width cases. The stepped test covers the link's reply sequence. On the bracket I typed 2 for Chamfer 1. [The first display](look2/win/preview-edit-1.txt) said “about 98504 mm3”, “(approximate)” and “(checking exact geometry)” without a cause, then [the exact display](look2/words.out) gave 98504. The final approximate shaft instead explains that the exact kernel could not verify the shape.

## Runs and closeout

[Times](look2/times) are whole seconds from date, including compilation where applicable. Four build jobs and four test threads, offline, one heavy run at a time.

| Run | Result | Seconds |
| --- | --- | ---: |
| [Head release build](look2/build.out) | app and remote built | 24 |
| [Whole app test compilation](look2/compile.out) | all four executables built | 26 |
| [Head refresh::tests::approx1](look2/table.out) | 31 passed | 247 |
| [Private build](look2/private-build.out) | built | 208 |
| Five guard probes above | four intentional failures, one missed omission | 11, 4, 4, 13, 4 |
| [Private line removed](look2/lineout.out) | 23 passed, eight failed as detailed | 293 |
| [Private restored](look2/restored.out) | eight plus guard passed | 60 |
| [Source guards](look2/sources.out) and [demo source](look2/demo-source.out) | 21 and two passed | 2 and 0 |
| [solid-model --test approx1](look2/model.out) | one passed | 14 |
| [Volumes](look2/volumes.out) | 39 matched, none omitted | 171 |
| [Gate demos](look2/demos.out) | v0.4, v0.11, v0.21 all passed | 107 |
| Windows, side checks, wording, corrected shaft exits | completed | 37, 24, 13, 5 |

The compiler warns about an unused `field` in field_numbers.rs line 63, unchanged from main. Three discarded attempts at the extra shaft observer are preserved. I aborted [the first](look2/visits.out) with an output-directory marker when it expected two separate labels in one string (65 s). [The second](look2/returned.out) retained a record delimiter (3 s). [The third](look2/returns.out) requested “Cancel” instead of “Cancel Edges” (4 s). [The corrected observer](look2/exits.py) checked both labels after each exit. These were errors in my observer. Every window closed by remote quit.

**Skipped by number** — None of 1–7. I did not rerun the excluded full app suite or unrelated demos. The evidence for all 92 cells is from the test binary, with direct hidden-window samples as detailed above.

[Final checks](look2/closeout.txt) show detached HEAD at 2c39d25f, a clean worktree and all 18 directly driven windows confirmed gone by PID. No tracked edits or commits. No remaining app, demo or test process of mine.
