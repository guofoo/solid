Clean, with one failed run to weigh: an app test (rolled_back_the_chamfer_alone_reads_failed) failed once in the whole-crate run and passed 19 of 19 alone; cause not settled (finding 1).


# Review AA: `delete4` at `ac7ef2f7` (read-only)

Reviewer: Claude (Opus 5.5), wrote none of the branch. Worktree `.worktrees/tester` detached at
`ac7ef2f7`, built 21:24. Scratch: this folder (`probes/` driver scripts `r.sh`, `start.sh`,
`s5.sh`, saved files `*-before/after/undo/redo.solid` and frames; `parts/` copies; `src/` the
private copy for faults put back). Every window probe was on the hidden window, with private
data and lock folders, each app stopped with `solid-remote N quit`.

## Findings, worst first

1. **One app test failed in the whole-crate run on this head** (failed run, CONFIRMED once;
   cause SUSPECTED, not settled). `refresh::tests::rolled_back_the_chamfer_alone_reads_failed`
   failed at `app/src/refresh/tests.rs:219` in `cargo test --release --offline -p solid` at
   22:14 to 22:30 (load about 17): the settled status after rolling back to Cut 1 and typing
   Chamfer 1's size 15 did not name Chamfer 1. It passed 3 of 3 alone and 16 of 16 run eight at
   once (22:29, 22:49). The test file is identical on holes6 (`770d6065`) and on this head; every
   log of it in today's notes (other heads) says ok, and the engineer's run of this head passed
   it. It is in this branch's area: the failed mark now reads `failures`, kept by the resync in
   `next_job`, and `install_history` now says nothing for a history whose root has a parent
   (`app/src/history.rs:143`), which a rolled-back part's displayed stock is. I could not run the
   crate again or build holes6 to compare in the time. It is a status that leaves a failure
   unsaid, not a wrong part, a lost file or a false button; by the brief's measure it does not
   make the branch unclean, but the suite was red once and that is for the architect to weigh.
   Not run: the same whole-crate run on holes6.
2. **A notice unchanged by the delete is said again after every Delete, Undo and Redo** (small,
   CONFIRMED, holes6 the same): about 50 statuses over my session; in 5 of 5 step-5 cases the
   notice after the receipt was unchanged and true; in 2 of them (S1, S3) it had never been said
   before, so it first appears right after an unrelated delete and reads as its consequence
   ("Removed Chamfer 1. Cut 1: The cut removes no material"). No receipt lost or cut, no false
   notice of this branch's.
3. **Wrong part on `main`, not this branch's** (CONFIRMED on main, holes6 and this head): the
   by-hand-5 enclosure with its mirrored Hole 1 suppressed still cuts two holes through Mirror 2
   (78150.489 mm3, against 78209.394 with no Hole 1 at all; "Mirror 2 (2 of 2 cut)"). Details in
   step 3. Does not hold this merge.
4. Small, all the same on the frozen holes6 build (not this branch's): "Every other feature of
   Part 1 is built" while two rows are "(waiting for Sketch 2)" (a false sentence); "Nothing is
   deleted yet: answer Delete 6 or Cancel above" when a third button "Delete Union 1 only" is
   there; "Undo deletion of Cut 3 and what is built on it (3 rows)" for a Cut's own tool;
   "Sketch 4: 2 points. Hole 1 drills at each" while Hole 1 fails (in the changelog's known
   problems).
5. Small, this branch's: Sketch 4's Properties say "Press Edit Sketch, click the lost curve ..."
   while Sketch 4 is being edited; the receipt "Removed Union 1 with its tool Extrude 2, Sketch
   2" lists two rows without "and"; after "Delete ... only" leaves a Hole measured from an end
   that moves (`bu.solid`), the bar names the end and its maker but not that the Hole will move
   (it lands as with the Fillet suppressed, as the changelog says); the table's withheld cells
   are checked against the same call that withholds them (step 3), so the table cannot find a
   withheld "only" that could be taken.

## A mistake of mine first

At 21:27 I ran `target/release/solid --help` in the tester worktree to look for command-line
options. It is not a help flag: it started the app with a visible window and no `--remote`.
I could not stop it with `solid-remote` (no endpoint) and did not kill it. Its log shows it was
closed through the window system at once ("asked to quit ... from pid ... ScreensharingAgent"),
so a window appeared on the owner's screen and someone closed it. It held no document and saved
nothing. Also, two of my own driver loops (shell loops, not apps) spun on a wrong pid for three
minutes each and were stopped with TaskStop; they started nothing. And one hidden app of mine
(`bu.solid`, pid 69457) was left running for about an hour by an oversight; it was stopped with
`solid-remote 69457 quit` at 22:29. No app of mine is running now.

## 1. The designer's four findings, by the designer's steps, on the hidden window

- **6 (bushing's foot Fillet and groove): gone.** `bushing-changed.solid`: Fillet 1, Delete:
  no question, "Removed Fillet 1. Shift+Delete removes the whole part", then settles at
  "Removed Fillet 1. Cut 1: The cut removes no material"; Hole 2 kept; exact 48974.71 mm3.
  The groove Cut 1: "Delete Cut 1 together with Revolve 2 and Sketch 2?" [Delete 3 | Cancel]:
  Hole 2 is not asked about; Delete 3: "Deleted 3 rows: Cut 1, Revolve 2 and Sketch 2",
  49074.2 (the groove lies in the bore and removed nothing: right).
  Before the exact build (Delete pressed as the part opens) it asks "Hole 2 is measured from
  an end of a round face that what goes may make" [Delete 2 | Delete Fillet 1 only | Cancel];
  "only" gives the same bytes as the plain delete and 48974.71 (as the changelog's known
  problem says).
- **4 (plate, the lost curves' words): gone.** `plate-built.solid` (by-hand-8), Delete Union 1:
  [Delete 6 | Delete Union 1 only | Cancel]; "only": "Removed Union 1 with its tool Extrude 2,
  Sketch 2. Rib 1 and 3 other features failed. Showing Fillet 1", 35280 exact. Sketch 4 selected:
  "... Press Edit Sketch, click the lost curve, then press Delete to remove it"; in Edit Sketch:
  "Sketch 4: Extrude 2 (removed) edge (Circle 1 / top) is gone. Click the lost curve, then press
  Delete to remove it". The toolbar has Delete and no Release/Replace Reference, and the words
  name neither. Clicked each lost circle ("Selected construction curve. Press Delete to remove
  it"), Delete, Finish: "Hole 1 (2 of 2 cut)", Sketch 4 unmarked, 34940.708 exact. On the
  frozen holes6 build the same sketch still says "press Release Reference ... or Shift-click a
  new edge and press Replace Reference".
- **5 (Rib 1's mark; Hole 1's words): gone.** On `plate-delonly-rib-unmarked.solid` and on the
  plate after "only": Edit Sketch 4 and Finish with nothing changed, also after first selecting
  "Hole 1 (failed)" then another row (the engineer's route): "Rib 1 (failed)" stays, the four
  marks stay. Selecting "Hole 1 (failed)": "Selected Hole 1. Hole 1: its sketch Sketch 4 failed.
  Select Sketch 4, press Edit Sketch, click the lost curve, then press Delete to remove it. Press
  Use Pick, then click the new flat face", and it stays so (watched until settled; Rib 1's
  failure is not said over it).
- **17 (receipts): gone.** Loft (`hf.solid`): "Delete Loft 1 together with Sketch 3 and Sketch 4?
  That is all of Part 2, as Shift+Delete" [Delete 3]: "Deleted 3 rows: Part 2 (Loft 1), Sketch 3
  and Sketch 4"; Sweep likewise "Part 1 (Sweep 1)". Union only: "Removed Union 1 with its tool
  Extrude 2, Sketch 2" (no "... stays"). After a delete the receipt stands first and a build
  notice follows it (see 5).

## 2. No loss of work: the deletes

Each: Save before; the delete with the button named; wait for the exact body; Save after; the
saved file opened in a second hidden app (rows, status, volume); Undo, Save, `cmp` with the
bytes before; Redo, Save, `cmp` with the bytes after; Undo. Files in `probes/<tag>-*.solid`.
Every button did what its words say; every saved file opened with the same rows and volume;
**Undo gave the bytes before in all 15 cases checked, and Redo the bytes after in all 14
checked** (E5 had no Redo check).

Designer's parts (`bushing-changed`, `plate-built`, `block-changed`, `hf`):
- A, bushing, Revolve 2 (a Cut's tool body): "Delete Revolve 2 and what is built on it: Cut 1?
  Sketch 2 goes with them. Revolve 2 cannot go alone: Cut 1 is built on it" [Delete 3]: 49074.2.
- B1, bushing, Fillet 1 (no question): 48974.71.
- B2, bushing, Hole 1 (a pattern's seed): "... Hole 1 cannot go alone: Circular Pattern 1
  repeats it" [Delete 2]: 50480.8 (= Hole 1 suppressed: right).
- B3, bushing, Sketch 3 (a sketch with features on it) [Delete 3]: 49710.28, the notch gone.
- P1, plate, Union 1 [only]: 35280, four rows failed each with its reason; file reopens failed
  the same way.
- P2, plate, Union 1 [Delete 6]: 35280, "Rib 1 failed and is left out".
- P3, plate, Extrude 3 (the slot's tool) [Delete 3]: 40435.319.
- K1, block, pocket Cut 1 [Delete 3]: 63419.14; K2, Mirror 1 (no question): 64235.58;
  K3, Hole 3 (a pattern's seed) [Delete 2]: 63473.5.
- Loft and Sweep of `hf.solid`: deleted and undone (no byte check).

Parts not the designer's (I did not build five parts of my own in the time; I used another
designer's by-hand-5 enclosure `enclosure-utn.solid`, a shelled box with a boss, Hole 1 and two
Mirrors standing on it, and made `bu.solid`, the bushing with its grease hole measured from the
Fillet's end, by editing one field of a copy):
- E1, Union 1 [only] (a row with a mirror standing on it): 72177.536; Hole 1, Mirror 1, Mirror 2
  failed, each with its reason ("Mirror 1: Hole 1 failed, so there is no feature to repeat").
- E2, Mirror 1 (a row a mirror stands on): "Mirror 1 cannot go alone: Mirror 2 repeats it"
  [Delete 2]: 78150.489.
- E3, Shell 1 [only]: 386949.693; Sketch 2, Hole 1, Mirror 1, Mirror 2, Cut 1 failed with
  reasons; Union 1 and Extrude 2 "(waiting for Sketch 2)".
- E4, Shift+Delete on Hole 2: "Delete Hole 2 together with ... That is all of Part 1, as
  Shift+Delete" [Delete 21]: "Deleted 1 part: Part 1"; the empty file opens; Undo/Redo bytes.
- E5, Delete while a build runs (Fillet 1 suppressed, at once Union 1, Delete, only): the
  question and the result as E1 with the Fillet suppressed (73261.595); two Undos give the
  bytes before.
- E6, Delete with a tool open: Fillet tool open, tree row Hole 2 pressed: status "Selected Hole
  2", tree lights Hole 2, Delete removes Hole 2. Fillet tool open, a face clicked: "Selected the
  blend of Fillet 1", Fillet 1 lit, Delete removes Fillet 1. Hole tool open on the plate, tree
  row Chamfer 1 pressed: the status keeps the Hole tool's prompt, the tree lights Fillet 1 (the
  selection before the tool) and Properties show Fillet 1; Delete removes Fillet 1 ("Removed
  Fillet 1. Hole tool closed"). The three agree each time (N-105); the status naming no
  selection in the last case is the tool's prompt.
- bu.solid, Fillet 1 that makes the grease hole's end: "Hole 2 is measured from the end of its
  round face that Fillet 1 makes" [Delete 2 | Delete Fillet 1 only | Cancel]; only: Hole 2 stays,
  is measured from the end that is there and builds, 48974.707, identical (volume, area,
  centre) to Fillet 1 suppressed. Pressed again at once after Undo, the question falls back to
  "may make" (not a stale answer).

## 5. The status after a Delete, one rule

Script `probes/s5.sh`: open a copy, wait for the exact body, select a row that has nothing to do
with the standing notice, Delete (answer if asked), print every distinct status until it stays
the same and nothing builds, Undo, the same. Run on this head and on the frozen holes6 build.

| Case | Standing row | Delete | This head, settled | holes6 frozen, settled |
| --- | --- | --- | --- | --- |
| S1 bushing-changed | Cut 1 removes nothing | Chamfer 1 | "Removed Chamfer 1. Cut 1: The cut removes no material" | "Removed Chamfer 1. Hole 2 is the part's last feature now. Cut 1: The cut removes no material" |
| S2 plate after only | Rib 1 and 3 failed | Fillet 1 | "Removed Fillet 1. Rib 1 and 3 other features failed. Showing Cut 1" | "Removed Fillet 1. Cut 1 stays in the part. Rib 1 and 3 ..." |
| S3 bushing-cp-axisY | pattern 3 of 6 cut | Fillet 1 | "Removed Fillet 1. Circular Pattern 1: 3 of 6 holes cut. The copy turned 120° ... (about 400 characters)" | the same with "Revolve 1 stays in the part." |
| S4 enclosure after Union only | Hole 1 and 2 failed | Cut 3 [Delete 3] | "Deleted 3 rows: Cut 3, Extrude 5 and Sketch 5. Hole 1 and 2 other features failed and are left out. Every other feature of Part 1 is built" | the same |
| S5 enclosure after Shell only | Sketch 2 and 4 failed | Hole 2 | "Removed Hole 2. Sketch 2 and 4 other features failed and are left out. Every other feature of Part 1 is built" | the same with "Union 1 stays in the part." |

In order, every case goes: the receipt alone (for a single row with "Shift+Delete removes the
whole part" after it), then the receipt with the build's notice after it; no receipt was lost
or cut in any case, on either build. What this branch changed against holes6 is only that the
"X stays in the part" / "X is the part's last feature now" sentence is gone (ruling 4).

- **Notices said again: in all 5 cases the notice that follows the receipt is unchanged by the
  delete**, true at that moment, and is said again; after each Undo it is said once more. In
  S2, S4 and S5 it had been said on opening; in S1 and S3 it had never been said before
  (`report_combination_notices` says a combination's notice only once something can be undone),
  so a person first reads "Cut 1: The cut removes no material" right after deleting Chamfer 1,
  as if the delete caused it. Over all my window work, roughly 50 statuses (every delete, Undo
  and Redo on the bushing, the block and the enclosure) re-said an unchanged notice ("Cut 1: The
  cut removes no material", "Circular Pattern 1: 6 of 6 holes cut", "Mirror 1: 2 of 2 holes
  cut", "Linear Pattern 1: 4 of 4 holes cut"). Small, and the same on holes6.
- **A false sentence, the same on holes6 (not this branch's):** S5's "Every other feature of
  Part 1 is built" while Union 1 and Extrude 2 are marked "(waiting for Sketch 2)" and are not
  built. Small, pre-existing.

## 3. "Only" offered wherever it can be taken

Read: `plan_deletion_measured` now offers "only" exactly when `build_snapshot().delete_rows`
accepts the selected rows, and otherwise adds "X cannot go alone: <delete_rows' refusal>". The
refusals are structural (a row with a parent that is not a modifier: a base body, a Boolean's
tool, a feature's own sketch; a seed a repeat names). The table's check of a withheld cell
(`delete_table.rs` around line 630) accepts it when the bar has a "cannot go alone" sentence and
`delete_rows` refuses, which is the same call the plan makes: for the 76 withheld cells the
table asserts the words and that one call, not a saved file or a built body. It cannot find a
withheld "only" that could have been taken; only a hand probe can. The other cells (after
"only") do assert the saved file opening as the same bytes, the parts' volumes against the
oracle, the failed rows' reasons and Undo's bytes. The count of withheld cells is printed, not
asserted.

By hand, twelve withheld deletes: bushing Revolve 2, Extrude 1 (Cut tools), Sketch 1, 2, 3
(features' sketches), Revolve 1 (first feature), Hole 1 (seed); enclosure Extrude 2 (Union
tool), Sketch 2, Hole 1 and Mirror 1 (seeds); pillow Plane 1 ("Plane 1 cannot go alone: Sketch 4
refers to it"). "Suppress the row and look" can be done only for features: bodies and sketches
have no Suppressed box. Suppressing the seeds: the bushing's pattern stands and repeats nothing
(50480.8, no mark, no notice); the enclosure's Mirror 1 stands, and Mirror 2 still says "2 of 2
holes cut". None of these is a row a saved file could hold with its seed or base gone, so I
found no withheld "only" that could have been taken. One judgement for the architect: a sketch
on a Plane that goes is withheld (the code's comment names it), where SolidWorks leaves the
sketch dangling; the file has no way to hold a sketch whose plane is gone, so it is within
ruling 1 as written.

**Side finding, not this branch's (WRONG PART, CONFIRMED, on `main` too):** the by-hand-5
enclosure (`enclosure-utn.solid`: Hole 1, one M3 tapped hole, Ø2.5 × 12; Mirror 1 of Hole 1
across YZ; Mirror 2 of Mirror 1 across XY). Hole 1 suppressed: the tree shows "Mirror 1" (no
count) and "Mirror 2 (2 of 2 cut)", the status "Hole 1 suppressed. Mirror 2: 2 of 2 holes cut",
the part 78150.489 mm3 with its centre at x = -0.317. With Hole 1 and both Mirrors deleted it is
78209.394: so with the seed suppressed two holes (58.905 mm3 = 2 × π·1.25²·12) are still cut, by
Mirror 2. The `main` build (5cf94c13) gives the same 78150.489 (its status: "Mirror 1: The copies
remove no additional material"); the holes6 build the same as this head. Frame:
`probes/w4-hole1-suppressed.png`. It does not hold this merge; it is a wrong part on `main`.

## 4. The failed mark, on the window

The designer's plate after "Delete Union 1 only" (Rib 1, Hole 1, Sketch 4, Chamfer 1 failed),
after each way a build runs again with nothing changed: Edit Sketch 4 and Finish (also after
first selecting the failed Hole and then another row); Fillet 1's Edges and Escape ("Fillet 1
kept its edges. Edges cancelled"); Chamfer 1's Use Pick and Escape; Suppress and Unsuppress of
Fillet 1; Undo then Redo; Save and reopen. Each time: the four marks stay, the status's count
is "Rib 1 and 3 other features failed", Rib 1 says "Rib is open at its first end: the line does
not reach the part.", Hole 1 says its own reason, Chamfer 1's Properties say its edge is gone.
No mark lost, no wrong words.

Two words seen on the way, the same on the frozen holes6 build (not this branch's): Finish
Sketch on Sketch 4 with its curves still lost says "Sketch 4: 2 points. Hole 1 drills at each"
while Hole 1 fails (in the changelog's known problems); and the "Nothing is deleted yet: answer
Delete 6 or Cancel above" hint names two of the three buttons when "only" is offered.

## 6. The merge's resolutions, read

- `app/src/combine/tree.rs`: the mark reads `self.failures.get(&item.id)`, keeps holes6's
  "(failed, {cut})" for a repeat with copies cut, and the waiting/checking cases before it.
  Right.
- `crates/engine/src/exact.rs`: `InvalidFeature(_) | MissingPick | LostCurve | Cancelled |
  MeshFinish => false`, both new kinds in one arm. Right.
- `app/src/replies.rs`: holes6's whole (no line of delete4's left); `app/src/refresh.rs`:
  holes6's `keep` rule, plus delete4's part-sketch bar now shown where `lost_curve_repairs`
  offers Release. `app/src/history.rs` keeps delete4's silence for a nested root's history
  ("selecting Hole 1 said why Rib 1 failed").
- Tests either side had that the head lacks: four app tests of delete4's base
  (`finishes_wait_for_the_failed_mirror...`, `a_failed_first_row_keeps_the_placed_seed...`,
  `a_failed_feature_row_keeps_the_placed_seed_on_redo...`,
  `reopening_an_edited_failed_row_restores...`) are gone, but holes6 renamed them in
  `c25a5326` (to "partial" and "measured" names), so nothing is lost in the merge. Relative to
  holes6 no test function is removed. delete4's `receipt_status` and its stopping of a repeated
  notice went with their code (as the hand-back says); its bushing app test now holds the
  settled status "Removed Fillet 1. Cut 1: The cut removes no material" through holes6's
  `tests::status::receipt`.
- The bushing case where an "only" leaves a Hole measured from an end that moves
  (`a_hole_measured_from_an_end_a_row_makes_is_asked_about_by_the_end_and_that_row`) asserts the
  question and the button, not where the Hole lands after "only"; on the window it lands as with
  the Fillet suppressed (step 2, `bu.solid`).

## 7. The final Edit Sketch words, replayed on the window

Done (step 1, finding 4): in Edit Sketch of the plate's Sketch 4 after "only": "Sketch 4:
Extrude 2 (removed) edge (Circle 1 / top) is gone. Click the lost curve, then press Delete to
remove it"; Properties: "... Press Edit Sketch, click the lost curve, then press Delete to
remove it" (said while the sketch is already being edited: small). The toolbar holds Delete and
no Release or Replace Reference. A sketch on a face with a lost curve (where Release and Replace
should be named and shown) was not replayed: I had no such part at hand.

## 9. `770d6065`, the 100-hole ring

The commit changes one file, `crates/model/tests/review_h_ring.rs`: the 100-hole ring now takes
the display worker's final answer (a helper `final_answer`, also used by the 24-hole ring, which
did so before) and asserts `exact` and 54089.1350 within 1e-3. No product file changes: the
repair is in the test only.

Hand figure, worked myself: plate 100 × 10 × 60 = 60000 mm3; 100 discs r = 2.5 on R = 19;
neighbours at d = 2R sin(π/100) = 1.193609 (discs overlap up to the fourth neighbour, but for
points evenly on a circle each point's Voronoi cell is a wedge bounded by the bisectors of its
two neighbours, and each disc loses beyond each bisector exactly half the lens with that
neighbour, the two pieces disjoint), so the union is 100 (πr² − L(d)) with
L = 2r² acos(d/2r) − (d/2)√(4r² − d²) = 13.724089; union 591.086496 mm2; volume
60000 − 10 × 591.086496 = **54089.135 mm3**. A numeric check (polar grid over one wedge, five
nearest discs) gives 591.0881 mm2 (54089.119), within its grid's error. The test's figure is
right.

Runs, alone, one after another, at 22:12 on a loaded machine (load about 17): 10 of 10 passed
(10.9 s to 13.9 s each). It also passed inside the model crate's whole run.

## 8. The runs, once, one at a time, on `ac7ef2f7` (machine shared, load 11 to 20)

- Engine (`-p solid-engine`), 21:24 to 21:30: **445 passed, 0 failed**.
- Model, whole crate (`-p solid-model`), 21:30 to 22:11: **759 passed, 0 failed** (71 test
  binaries), `review_h_ring_counts` among them.
- App, whole crate (`-p solid`), 22:14 to 22:30: **921 passed, 1 failed, 2 ignored** in the unit
  binary; cargo stopped there, so the three integration targets were run after it: 7 passed, 2
  ignored. In all 928 passed, **1 failed**:
  `refresh::tests::rolled_back_the_chamfer_alone_reads_failed`, panicked at
  `app/src/refresh/tests.rs:219` (`assert!(status.contains("Chamfer 1"), "{status}")`): after the
  part is rolled back to Cut 1 and Chamfer 1's size is typed as 15, the status the round settles
  on does not name Chamfer 1. My run's filter kept the panic line but not the status it printed.
  Run alone three times at 22:29 it passed 3 of 3 (4.7 s each). The test is not touched by this
  branch; every earlier log of it in `docs/notes/2026-12-05/` (reviews R, T, W, on other heads)
  says "ok". See the findings for what it may mean.
- `tools/gate/volumes.sh`, 22:34: **39 bodies compared, all as recorded**.
- `tools/gate/demos.sh`, every demo: see below.
- `tools/gate/demos.sh`, 22:35 to 22:48: **demos: 34 passed, 0 did not** (exit 0).
- `review_h_ring_counts` alone ten times: 10 of 10 (step 9).

## Faults put back (private copy `src/`, its own target `target/`)

- **"Only" (step 3):** `probes/putback.py only` puts the rule before delete4 back whole in
  `delete_plan.rs` (the old "left behind and repairable, no measured Hole" test, and no "cannot go
  alone" sentence). `delete_table` then: "319 cells: 186 real (393 answers), 133 cannot be
  built", **84 faults**, all of one kind: "'only' is withheld and the bar does not say why"
  (`probes/only-out-faults.txt`, full log `run-only-out.txt`). So the table holds the rule, and
  it counts 319 cells and 186 built as the hand-back says. My put-back removes the reason
  sentence too, so its 84 is not the engineer's 29 (the engineer's put-back must have kept the
  sentence); the 29 was not replayed as such.
- **The resync in `next_job` (step 4): not run.** A cold build of the app's tests in a private
  target did not fit before the deadline after the runs of step 8.

## Not run, and why

- The resync put-back and its failed-mark table faults (time).
- The engineer's exact "only" put-back (29 cells): mine differs as said.
- The app's whole crate on holes6 (or again on this head) to say whether finding 1 is this
  branch's (16 minutes a run on this machine; time).
- `delete_table` on this head with its output shown (the 76 withheld cells and their reasons):
  the table passed in the model crate's run, but its printed counts were not captured.
- Five parts built by me: I used another designer's enclosure and an edited copy of the bushing.
- A sketch on a face with a lost curve, to see Release and Replace Reference named and on its
  toolbar (no such part at hand).
- Step 4's ways on a second kind of document (only the designer's plate).

---

## After the report: the red test, read by the branch's engineer, and the architect's reading (23:04)

Asked at 23:03 to explain the red run by reading (no runs). As received:

delete4 on rolled_back_the_chamfer_alone_reads_failed: I cannot settle it by reading in the time, and I ran nothing.
**What reading shows**
- My line returns early only for a history whose root has a parent.
- Rolled back at Cut 1, the displayed root is Hole 1 (id 9, stock of Cut 1). Hole 1 does not fail, so it never gets a history and the line is not reached.
- `rolled_back_rows(Cut 1)` holds Cut 1, Fillet 1 and Chamfer 1. A rolled row reads "(rolled back)", so "Chamfer 1 (failed)" means the full part, root 14, was built.
- Root 14 has no parent, so its history summary ("Chamfer 1 failed…") is written as before.
**Answers**
- Q1: I do not know when the rollback ends.
- Q2: so I cannot name an order in which my line matters.
- Q3: I lean towards the test's sampling, but that is not shown.
**What I would run:** the test alone, 20 times under load, with the assertion printing `seen` and an eprintln of each install_history root and parent. Then once more with my line removed.

The architect's reading (decision N-125):
- **Clean by the measure**: no loss of work in 15 deletes with byte checks, the
  designer's four findings gone at their figures (48974.71, 35280, 34940.708), no wrong
  part or number of this branch's. `delete4` goes into the candidate for v0.34.1.
- **The red test** is the third of one module (`app/src/refresh/tests.rs`) to fail once
  under load, each on another tree: `the_designers_bracket_chamfer_too_large_names_only_the_chamfer`
  before `holes6` (exact2's run), `a_first_solid_that_cannot_build_is_the_one_failure_and_what_stands_on_it_waits`
  on the `holes6` build alone (the architect's loops at 23:01), and this one. The
  branch's one change in that path is not reached in this test. The cause is not
  shown. The release check runs the whole suite alone and decides whether `main` moves.
- **The architect's own mistake**: to compare the two builds I started ten test
  processes at once (five loops on each build); the load went above 300 for two
  minutes and I stopped them. Nothing was measured that a figure can be put on, beyond
  the one failure above on the `holes6` build.
- **The wrong part on `main`** (a Hole suppressed under a Mirror of a Mirror is still
  cut twice): not this branch's. The review of the whole runs it on the build of
  v0.34 and scopes its class (`review-ab-brief.md`, part 3b); N-125 says what follows.
- **The reviewer's own mistake** (`solid --help` opens a real window): every brief that
  lets an agent start the app now forbids any form but the hidden one and the two
  exports; the owner was told at 22:50. An unknown flag that prints the usage and exits
  is on the next batch's list.
- For the words piece: finding 2 (a notice said again after every Delete, Undo and
  Redo, about 50 times in one session; twice it had never been said before and reads
  as the delete's consequence), finding 4 ("Every other feature of Part 1 is built"
  while two rows wait; "answer Delete 6 or Cancel" with a third button there) and
  finding 5.
- The table's withheld cells are checked against the same call that withholds them, so
  the table cannot find a withheld "only" that could be taken (finding 5): next batch.
