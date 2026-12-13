# `seed1`, round 4: the fresh engineer's hand-back (Codex), 2026-12-12, head `147ebad7`

Its final message, then its whole report (`report.md`), as they reached the architect at 21:25. The brief it answers: `seed1-round4-brief.md` (decision N-255). What followed: decision N-258, review AT (Opus, fresh).

---

**Repaired and committed on `seed1` at `147ebad7`.** Worktree clean.

**A.** `App::show_tree` now samples typed marks immediately before publishing rows, after selection retention and build preparation. The test-only assertion compares published idle marks with `idle_seen`. Changes can arise from document edits, history, rollback, selection, visibility, anchor deletion, replacement, rebuilds and worker failure or recovery replies. Restoring the old order fails both reviewer probes with `[]` versus `[(3,2),(4,2)]`.

**B.** 84 entries × 9 starts = **756 cells**, plus supplemental checks. Use Pick enables the Hole and clears both marks. Removing A fails Sphere, Pick and generated Add Box. Separately repaired duplicate announcements across temporary worker failures, with a failing regression demonstrated.

Undriven entries require file operations, window lifecycle, edge editing, sketches, extrusions, Rib or round-face Hole geometry. Replacement tests cover Open, Recent and Recover separately.

**C.** 54 name checks passed. The old predicate rejects “waiting room”.

**D.** Token scanning covers 23 widget names and five formatting probes. The old scanner misses spaced calls. Adding `ids! (review_probe)` now fails inventory.

**Hidden window**

- “Added Sphere 1. Linear Pattern 1 and Mirror 1 repeat nothing while Hole 1 is suppressed”
- “Renamed to Other”
- “Renamed to waiting room”
- “waiting room suppressed. Linear Pattern 1 and Mirror 1 repeat nothing while it is”

All five windows exited cleanly.

| Run | Passed/ignored | Real/user/sys seconds |
|---|---:|---:|
| Focused | 170/1 | 832.82/2980.86/528.00 |
| App | 1134/4 | 1707.73/7243.87/877.98 |
| Notices | 7/0 | 82.37/129.02/22.47 |

No final failures. Skipped whole status tables, demos, volumes and separate model/engine suites. Clipping remains with `smalls2`.

[Full report, exclusions and rule-out timings](</private/tmp/claude-501/s/283008210176/scratchpad/codex/seed1b/report.md>)
---

## The report

# seed1 round 4

Started on seed1 at 3dd33e4c. Read N-242, N-253, N-255, both AR reports, their probes, the original brief and the two round 3 handbacks. All runs are local, release, offline, four jobs and test threads. Timings and commands are in the adjacent transcripts.

## A

Three window paths publish rows. Document changes go through refresh_panels, ordinary worker takes through refresh_rebound_selection, and independent root updates through take_independent_display. Selection retention can discard rollback during refresh, on visibility and on part selection. Explicit backward/forward, deletion of the anchor and clearing builds on replacement can change it too. Suppression, editing a repeat or its seed (including Use Pick), creation, deletion, duplication, and history change the chain itself. Replacement starts a new baseline. Failure takes precedence over idle, including checking and waiting. Root and nested build preparation invalidate failures and history. Rebuild, root and nested replies and installed recovery histories can clear or set failures. Building alone has lower priority than idle.

3c911308 unifies the three calls to set_rows in App::show_tree. One walk supplies the receipt and the rows, after selection retention and build preparation. The test-only assertion compares the kept (row, cause) pairs with the typed idle marks on ObjectRow just before set_rows. The existing reset in replace_document remains. Before repair, both AR probes failed on the missing sentence, "Added Sphere 1" and "Selected Box 2". Afterward 6 passed. Restoring early sampling (order.diff) fails both at the handoff with [] versus [(3, 2), (4, 2)].

## B

The generator keeps the exhaustive Command match and the lists of fields and properties. It distinguishes what can be driven, redirects and unavailable controls. It makes no judgement about what a driven command should change. The oracle compares row IDs in the typed idle marks and groups the new IDs by the cause in the after marks. It checks the immediate bar and every observed take through settlement. Extra cells keep the two original AR witnesses, the next selection, the first suppression, enabling above an off row, and Undo and Redo. Commands use a second Box so picks, headings and Select All can change parts. Finish starts with an empty selection and then gets a pick, with the pick and Apply checked separately. Hole Use Pick gets a top face on the suppressed Hole outside rollback. The product's repairable() disallows rollback and a healthy enabled Hole, so other starts exercise the command without a replacement face. The suppressed Hole is enabled, both marks clear and Undo restores them. Combine checks acceptance outside rollback. Delete Alone on this dependent chain is a refusal.

For rolled states, a locked panel cannot accept input. Controls use an editable chain on the stock below the rolled chain. Typed fields use the stock Box and a part heading. The rolled part's own heading is locked, so the second heading's pick and the following edit are checked separately. The extra slot sweep also uses the three chain rows, including choice fields.

Inventory limits. Open, Recent, Recover are covered separately by existing replacement tests. Save and Save As, Import and both exports need file destinations or dialogs. Reload needs a disk conflict, Close and Quit end a window and Backup discards a recovery file. EditEdges, FinishEdges, CancelEdges and TakeAwayLostEdge need a Fillet or Chamfer and edge state. Sketch is represented by New XY, without a tour of subcommands. Suppressed, Rebuild and the eight colour swatches route through their commands. Reverse direction, Separate body and Both sides require an extrusion or a sketch-point Hole, Sketch marks an open sketch, Rib flip a Rib, Cylinder other end a round-face Hole. Viewport is a focus target. Driving, Outline, Point, Dimension, AxisMeasure, RoundMeasure and ExtrusionEnd need sketches or extrusions.

The first matrix run found an extra case outside the reviewer's list. With Pattern off, narrow Box 1 to 7 mm. Hole 1 fails, Mirror 1 temporarily reads "(checking)" and its idle mark returns. Comparing only adjacent takes repeated the sentence from a previous edit. b2.txt records that failure. 2eb8043e keeps the original set at the first mark change on EditStatus. The addition is recomputed against that set for the rest of that receipt, even while State::idle_seen follows every tree. The independent four-repeat regression holds back history until after display and nested replies. Before the change the test failed on "Width 7 mm. Linear Pattern 2, Mirror 1 and Mirror 2 repeat nothing while Linear Pattern 1 is suppressed". Afterward the gated test and the 162 field-exit cells passed. This additional finding has its own commit and regression.

a20c7dec contains B. 60 command cases, 6 controls and 6 field kinds with 3 exits each make 84 entries across 9 starts, or 756 cells. The first 540 command cells passed. The generator now also checks Finish Apply for Fillet, Chamfer and Shell, and Undo of the Hole repair. Six controls by nine starting states gave 54. Six field variants by three exits by nine starts gave 162. Counts exclude the extra original probes, command stages, controls for history and the sweep of individual fields.

Restoring the early order with the handoff assertion removed (orderbar.diff) fails three bar checks. AR's two say only "Added Sphere 1" and "Selected Box 2". The generated table fails on Add(Box) with "Added Box 3" and marks going from [] to [(3, 2), (4, 2)].

## C

00753e28. The typed mark travels with ObjectRow in tests only. The assertion at set_rows now reads the actual row marks directly, as do the generator and the health and notice oracles. Captions are still checked against the cause from the model, including the separate faulty Union and forged notice cases. The names “waiting room”, “failed attempt” and “is suppressed)” by nine states before and after a further rename give 54 checks. The first compile had a quoting error in the diagnostic (c.txt), fixed in c2.txt. Restoring the old predicate failed on "Linear Pattern 1 is not idle and reads … (waiting room is suppressed)".

## D

147ebad7. Chose token scanning to reuse the source guards' existing Rust comment and string handling without changing production widget dispatch. The guard covers names used directly in ids! in property_actions, not wrappers elsewhere or dynamic IDs. 23 inventoried names. Five probe calls across spacing, nested braces, comments, line breaks and delimiters, with a quoted brace, string, comment and adjacent function excluded. The old scan returned plain, comment and string. Inserting the actual spaced check_box read with ids! (review_probe) now fails the inventory with review_probe extra. All deliberate reversals were serial, with originals restored before the next run.

## Release window on 147ebad7

The release build succeeded with the pre-existing unused row_notes warning. replay.py used fresh files, data and lock folders, no dialogs, Makepad remote only. See replay.txt, windows/*/*.txt and the saved frames. All five remote quit commands succeeded, with pgrep absence checks after exit.

- auto-add.solid.unchecked copy, Roll Back before Hole 1, Sphere. "Added Sphere 1. Linear Pattern 1 and Mirror 1 repeat nothing while Hole 1 is suppressed". Then "Fit to view", "Selected Box 2".
- hole.solid.unchecked copy, suppress in the window, Roll Back and add Sphere. Same receipt, then "Renamed to Other". The full receipt is visible on the captured frame. The tree clips long captions as already assigned to smalls2.
- Pick Box 2 directly after rollback. "Selected Box 2. Linear Pattern 1 and Mirror 1 repeat nothing while Hole 1 is suppressed". Then "Renamed to Other".
- Rename while off. "Renamed to waiting room", both tree marks name waiting room, then "Selected Mirror 1". Rename before suppression. "waiting room suppressed. Linear Pattern 1 and Mirror 1 repeat nothing while it is", then "Selected Mirror 1". Both show 64000 mm3 with the Mirror selected.

Skipped the three whole status modules, the demos, volumes and separate model and engine suites per the brief. No edits to guard, model, kernel, platform or layout.

## Verification on the final head

Local seed1 at 147ebad7c475891e2f4d12c7ec612768156fbc2c. The worktree is clean and git diff --check from 3dd33e4c passed.

- narrow had 170 passes, 0 failures and 1 ignored.
- app had 1,134 passes, 0 failures and 4 ignored.
- notices had 7 passes, 0 failures and 0 ignored.

The app counts include integration tests. The four ignored checks are three manual timings and the demo replay. Notices ran separately after the app. No failed final tests.

## Run ledger

Each line gives the transcript name, base HEAD at invocation, exit code, real / user / sys seconds, then (passed, failed, ignored) by binary. Local edits including deliberate reversals are described above. Each transcript contains the dates and command.

```
before 3dd33e4c 101 9.90 / 15.10 / 1.20 [('1', '2', '0')]
a 3dd33e4c 0 13.30 / 35.94 / 1.65 [('6', '0', '0')]
order 3c911308 101 7.47 / 12.31 / 0.93 [('0', '2', '0')]
b1 3c911308 0 417.73 / 513.46 / 17.58 [('1', '0', '0')]
b2 3c911308 101 409.58 / 1031.16 / 72.41 [('4', '1', '0')]
transient-before 3c911308 101 15.50 / 18.22 / 1.16 [('0', '1', '0')]
transient-after 3c911308 0 66.76 / 99.01 / 10.48 [('6', '0', '0')]
orderbar a20c7dec 101 45.59 / 57.58 / 6.54 [('0', '3', '0')]
c a20c7dec 101 1.90 / 1.39 / 0.27 []
c2 a20c7dec 0 32.74 / 60.55 / 2.97 [('3', '0', '0')]
oldnames 00753e28 101 5.03 / 4.02 / 0.93 [('0', '1', '0')]
d 00753e28 0 9.64 / 19.46 / 1.19 [('10', '0', '0')]
oldscan 147ebad7 101 8.91 / 14.46 / 1.11 [('0', '1', '0')]
space 147ebad7 101 9.02 / 18.28 / 1.03 [('0', '1', '0')]
release 147ebad7 0 8.18 / 16.49 / 0.91 []
replay 147ebad7 0 7.50 / 4.63 / 2.72 []
narrow 147ebad7 0 832.82 / 2980.86 / 528.00 [('170', '0', '1')]
app 147ebad7 0 1707.73 / 7243.87 / 877.98 [('1127', '0', '2'), ('0', '0', '1'), ('2', '0', '1'), ('5', '0', '0')]
notices 147ebad7 0 82.37 / 129.02 / 22.47 [('7', '0', '0'), ('0', '0', '0'), ('0', '0', '0'), ('0', '0', '0')]
```

Completed Sat Dec 12 21:25:31 PST 2026.
