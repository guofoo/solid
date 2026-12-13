# Review AR's second read of `seed1` (Codex), 2026-12-12, at `3dd33e4c`: not clean; no lost work, no changed volume or bytes

The reviewer's final message, then its whole report, as they reached the architect at 20:14. The prompt: `review-ar-seed1-second-read-prompt.txt`. What followed: decision N-255 (a fresh engineer).

---

**Not clean.** No lost work, changed volume or changed file bytes found.

[Full report and evidence]( /private/tmp/claude-501/s/283008210176/scratchpad/codex/review-seed1/report-2.md )

**Findings, worst first**

1. **Code — receipt class, fresh engineer required.** Suppress Hole 1 beneath Linear Pattern 1 and Mirror 1. Roll Back before Hole 1. Add Sphere. Both idle marks return, but the receipt says only “Added Sphere 1”. Rename it Other and the missing sentence appears after “Renamed to Other”. Selecting another part reproduces it. `idle_seen` is recorded before selection can cancel rollback.
2. **Code — oracle class.** Rename the seed “waiting room”. The oracle rejects the correct idle mark.
3. **Code — generator class.** `ids! (review_probe)` escapes the inventory check. Without the space it fails correctly. New Command and Field variants fail compilation.
4. **Code — table classification.** Hole Use Pick can re-enable its seed.

**Earlier findings gone.** All three creations measure 64000 mm³ and claim no copies. Duplicate, enabling, mixed notices and live-caption rejection pass. Clipping remains with `smalls2`.

Open, New, Recent, recovery, Reload, refusal, repeated suppression and Undo/Redo across Save passed. Command-first creation, Delete only, Remove, Combine, menu suppression and explicit Roll Forward passed. Implicit rollback exit also fails during operand picks.

**Runs:** app 135 passed, one ignored, 322.36 s. Model 23 passed, 469.78 s. Rule removed, 9/15 earlier and 13/18 current cells failed. All 1,269 files checked, 64 idle files settled without new notices. All 15 byte comparisons passed.

Skipped file panels, Backup, edge-edit commands, remaining sketch controls and excluded fields, whole suites, other tables, demos and volume gate. Detailed omissions in report.

Worktree clean. All 104 private processes gone.
---

## The report (`report-2.md`)

# Second review of seed1 at 3dd33e4c

Started Sat Dec 12 19:42:57 PST 2026. Not clean. The receipt for an implicit Roll Forward can arrive on the next unrelated edit. No lost work or changed part, volume or file bytes observed. Earlier creation, Duplicate, enable, slot and forged-notice defects are gone. The original live-caption fault is caught, with a separate name collision below. Tree and panel clipping remain with smalls2. Private evidence in second/.

## Findings, worst first

1. **Code, receipt class, stale idle_seen on implicit Roll Forward. Needs a fresh engineer under N-242.** Use second/win/auto-add.solid (two boxes, an off Hole on the first, then Linear Pattern and Mirror). Select Hole 1, Roll Back, add Sphere. Both rolled rows immediately read “(Hole 1 is suppressed)” but the bar says only “Added Sphere 1”. Fit says “Fit to view”. Select Box 2. The bar now says “Selected Box 2. Linear Pattern 1 and Mirror 1 repeat nothing while Hole 1 is suppressed”. Same delay replacing Add by selecting Box 2, its heading or Select All. See side.txt and win/auto-*-{back,after,fit,next}.txt. In refresh.rs:221 say_newly_idle runs before retain_visible_selection, which calls check_rollback_selection (selection.rs:241, history.rs:211) and can drop rollback after idle_seen is recorded. Explicit Roll Forward is right. Hide Part 1 is right because set_visible already retained selection. This also contradicts the table’s Never classification of Add, Pick, PickHeading, SelectAll and Visibility. Its controls start with the Hole off and no rollback.

The shipped table already has a suitable assertion. In second/blind.rs, use its chain, suppress Hole 1, select it, Roll Back, settle, then call checked on Add(Sphere). It fails at table.rs:115 on “Added Sphere 1”. Add a second Box before the rollback and call checked on Pick of that Box instead. It fails there too (“Selected Box 2”). Both are content failures on the unmodified production code. The change of rollback should be accounted for before recording this refresh's idle set.

2. **Code, status oracle class, false failure for a valid seed name.** Rename Hole 1 to “waiting room” and suppress it, or rename it while off. Linear Pattern 1 correctly reads “Linear Pattern 1 (waiting room is suppressed)” on the hidden window. The private review_valid_name cell in second/blind.rs fails in notices.rs:86 with “Linear Pattern 1 is not idle”. Lines 76–86 still derive state from a caption beginning “ (waiting” or “ (failed”, excluding a real idle row before checking the model. See second/fault-adjacent.txt and win/words-idle.txt. The product says the right thing here. A typed row state independent of a user name would distinguish the two cases.

3. **Code, generator class, missed widget.** In property_actions add a check_box read using ids!(review_probe). The inventory assertion fails as claimed. Insert a single space, ids! (review_probe), valid Rust for exactly the same read, and it passes with no entry. boxes_read in table.rs splits on literal text. The unqualified changelog promise about any new box is too broad. Both Command::ReviewProbe and Field::ReviewProbe cause E0004 in the table (lines 176 and 269) as well as elsewhere. See second/generate.py and generator-*.txt.

4. **Code, table classification, Use Pick.** The description that this command changes no switch is wrong. On an off Hole with two idle repeats, Use Pick and a flat face switch it on and clear both idle marks (second/win/hole.solid and hole-changed.txt). Undo recreates both marks and names them. The table need not expect an idle addition for that repair, but it does change the kept set.

## Replay and fault trials

Private release builds, offline, four jobs and test threads. Build 16.20 s. Evidence and per-run real/user/sys times in second/. Window replays settled.txt, nearby.txt and cases.txt show the three creation receipts all say “Created [row]. [row] repeats nothing while Hole 1 is suppressed” at 64000 mm³, including the indirect Mirror. Link Mirror names Cut 1 at 21323.893 and gives no plane advice. Duplicate of the idle chain names Linear Pattern 2 and Mirror 1 copy against Hole 2.

Original mixed.rs deliberately hands a forged bar to the oracle after verifying the actual bar. Its panic there is expected on this head. All fault runs below use a private git archive and restore the file on exit.
- original-mixed 19:45:23 to 19:46:17 (exit 101) test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 1192 filtered out; finished in 1.76s / real 53.15 / user 107.53 / sys 4.77
- one-rule 19:46:17 to 19:47:16 (exit 101) test result: FAILED. 5 passed; 13 failed; 0 ignored; 0 measured; 1176 filtered out; finished in 50.37s / real 59.76 / user 264.95 / sys 33.11
- guard 19:47:16 to 19:47:28 (exit 101) test result: FAILED. 0 passed; 3 failed; 0 ignored; 0 measured; 1191 filtered out; finished in 2.67s / real 11.65 / user 25.51 / sys 2.10
- reset 19:47:28 to 19:47:36 (exit 101) test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 1192 filtered out; finished in 2.00s / real 8.42 / user 11.67 / sys 1.20
- caption 19:47:36 to 19:47:43 (exit 101) test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1193 filtered out; finished in 0.38s / real 6.46 / user 5.40 / sys 0.91
- cap 19:47:43 to 19:47:50 (exit 101) test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1193 filtered out; finished in 0.22s / real 7.49 / user 11.15 / sys 0.92
- reset-transcript 19:47:54 to 19:48:04 (exit 0) test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1193 filtered out; finished in 0.30s / real 9.07 / user 15.10 / sys 1.01

Enabling Linear Pattern 1 on the off Hole gives “Linear Pattern 1 enabled. Linear Pattern 1 repeats nothing while Hole 1 is suppressed”. Settled creations took 8.63 s, Duplicate 2.64 s, chain 5.59 s, width 13.66 s. In win/long-panel.png the panel ends at “makes” and the tree after “Circular Pattern 1 (Hole ” with a sliver of a digit. Assigned to smalls2, excluded here.

Removing say_newly_idle fails all nine earlier seed_off tests and four more on this head. The table stops on Undo with “Undo edit to Hole 1. Selected Hole 1”. One failure is the empty baseline assertion, the others are missing words. With only the guard out the receipts assert “Hole 1 repeated 2 times”, “Hole 1 repeated once” and “Change the mirror plane or offset to move the copy” alongside the idle explanation. Reset removal wrongly appends the explanation at file open and Recent. The extra reset-transcript run prints instead of stopping on that assertion and shows the same error at recovery. Its green exit is diagnostic only. Reverting to caption-based idle excuses the live Union when the bar just says “Renamed to Plate”. The mixed cell loses Union 3 to “1 more row has a notice” if an idle row consumes a slot. My original mixed.rs stopped on the deliberately forged sentence at three Unions. The shipped equivalent catches that panic and goes on to four. Both shipped oracle cells passed in that run.
- fifteen 19:48:04 to 19:49:47 (exit 101) test result: FAILED. 6 passed; 9 failed; 0 ignored; 0 measured; 1169 filtered out; finished in 88.32s / real 103.80 / user 316.15 / sys 47.84

Earlier count reproduced with the two 3a153107 test modules in the head archive, 9 of 15 fail with the rule out. All six earlier notices cells pass.

## State and other paths

state.txt (2.58 s) and recover.txt (5.84 s). File launch with both repeats idle says “Opened idle.solid”. First rename says only “Renamed to Bore”. New says “New document”. Recent over New opens silently about idle rows and adding a Box stays silent. Over an idle document, Recent opens an active chain with the same IDs. Its first suppression names both rows. The reverse switch to an idle chain adds nothing, enabling says only that it enabled and suppressing again names both. “abc” as diameter is refused. Its next suppression and the same suppression after Undo each name both. Save with both idle, Undo, Redo gives both names only on Redo. After observing the off Hole in the recovery file, remote crash, relaunch and Open Recovered say “Opened recovered document with unsaved changes”. A private external replacement and a Save conflict allow Reload twice. Recovery and Reload carry the marks, no extra words, enable normally and name both on suppression.

first.txt (4.19 s), no selection, command first, pick the off Hole, Apply (the window's finish control), choose Right plane or Y axis as needed. All three receipts correct at 64000. On the link without Mirror 1, pick Cut 1 and Plane 1 in either order after Mirror and Apply. Correct at 21323.893. Before Apply the prompt still asks for a reference plane after both picks. side.txt (11.94 s) also covers the tree menu and panel, which agree. Union accepted on Mirror and Box 2 with each chain member off in turn, “Union 1 of 2 bodies”, saved and undone. Delete on off Pattern with a dependent Mirror offers Delete 2 or Cancel only. Remove says to remove the Mirror first. Off Mirror alone deletes or removes normally and Undo restores a suppressed row.

Reproduced the delay from a live part as well. In more.txt (11.18 s), suppress Hole 1, roll back before it, add Sphere, then rename it Other. Both idle marks are present on Add. The bar reads “Added Sphere 1”, then “Renamed to Other. Linear Pattern 1 and Mirror 1 repeat nothing while Hole 1 is suppressed”. The same happens by selecting and renaming Box 2. Compare win/delay-add-restored.png with win/delay-add-unrelated.png. Hide on the same setup gives both immediately.

Delete and Remove on an off top Pattern and on an off top Mirror over an off Hole both work, including Undo and Redo. They do not add idle rows. With Pattern off, deleting Hole asks for all three, Undo names the newly restored idle Mirror against the Pattern. With Mirror off, deleting Pattern asks for both, Undo stays silent about the suppressed Mirror. No Delete alone was offered for these dependent chains. Remove refused both dependent cases.

edges.txt (7.13 s), axis2.txt (2.12 s). Axis Z and Plane Front preserve the off input. Counterbore refused on recess depth, M6 tapped accepted. No seed selector found. For a Circular Pattern, Use Pick and clicking the off tree row cancels. The first edge pick asked to wait for exact. Repeating after exact accepts the back/top edge and the saved pattern still names source 2, off. Linear and Mirror had no Use Pick. Hole Use Pick on the box face re-enables it (so the reason given for excluding UsePick in table.rs is inaccurate), Undo restores both idle receipts. Centre and From two edges place the Hole without changing the idle set.

## Additional probe runs

- Generator Command 19:51:35 to 19:51:40 exit 101 ['   --> app/src/refresh/tests/seed_off/table.rs:176:11', 'real 5.35', 'user 4.81', 'sys 0.32']
- Generator Field 19:51:40 to 19:51:46 exit 101 ['   --> app/src/refresh/tests/seed_off/table.rs:269:11', 'real 5.34', 'user 4.83', 'sys 0.32']
- Generator Box 19:51:46 to 19:52:00 exit 101 ["thread 'refresh::tests::seed_off::table::the_table_holds_every_entry' (176220911) panicked at app/src/refresh/tests/seed_off/table.rs:308:5:", 'test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1193 filtered out; finished in 0.00s', 'real 14.31', 'user 29.70', 'sys 1.08']
- Generator SpacedBox 19:52:00 to 19:52:06 exit 0 ['test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1193 filtered out; finished in 0.00s', 'real 5.44', 'user 4.80', 'sys 0.82']
- adjacent 19:52:06 to 19:52:14 (exit 101) test result: FAILED. 0 passed; 3 failed; 0 ignored; 0 measured; 1194 filtered out; finished in 2.47s / real 8.18 / user 14.56 / sys 2.13
- corpus 19:52:14 to 19:52:16 (exit 101) real 1.62 / user 1.17 / sys 0.26
- corpus 19:52:21 to 19:52:37 (exit 0) test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1194 filtered out; finished in 8.54s / real 15.99 / user 18.85 / sys 1.11

The first custom corpus probe referenced an out-of-scope helper (E0425, corpus-compile.txt), corrected in the private test. The second parsed all 1269 tracked .solid files, ran replace_document and compared the bar immediately before and after say_newly_idle. No addition, 64 documents with 88 idle rows. This isolates the rule, without settling geometry on the other 1205 documents.

## Designer files and tag comparison

Real hidden release windows, second/parts.txt (50.21 s) and extra.txt (59.48 s), tag binary main-bin-v0.34.3. Six enabled-file comparisons (reopened Save and original), six suppressed saves reopened in the other build and saved unchanged, three independent suppressed writes. All 15 cmp exits were 0. Independent calculations in figures.txt.

| Part | Enabled mm³ | Suppressed mm³ | Observation |
| --- | ---: | ---: | --- |
| link | 20318.584 | 21323.893 | (70 × 24 + π × 12²) × 10 less two radius-4 bores through 10 |
| shaft | 28279.78 | 29374.939 | Both windows show 28279.78. Independent chord integration gives 28279.781528, the basis of 28279.782. |
| flange | 103329.314 | 113745.579 | Fillet 1 is the final body. Circular Pattern alone reads 103623.549 and 114039.813. |

With the off Pattern or Mirror inside a Union (alone.txt, 1.55 s), Delete directly removed just that row and Remove Feature also worked. Undo/Redo had no new idle rows.
- open64 19:54:37 to 19:59:29 (exit 0) test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1194 filtered out; finished in 283.94s / real 291.15 / user 377.02 / sys 11.07

The full app open path in the private test (open64.py) used TempPlace copies of all 64 tracked files containing idle rows, the simulated file answer, the status oracle at each take and final worker settlement. All 64 passed (291.15 s). No new idle sentence. 58 said only Opened and six also showed “Cut 3 and Sketch 5 failed and are left out. 1 feature waits for them”. These six are three pairs with identical SHA-1 values. Tag check below.

### app group

Sat Dec 12 20:04:51 PST 2026
Exit 0 for -p solid --bin solid -- refresh::tests::seed_off refresh::tests::health_table::notices patterns:: combine:: recent

test combine::time_row_selection_and_one_box_edit ... ignored, controller timing on a release build
test result: ok. 135 passed; 0 failed; 1 ignored; 0 measured; 1058 filtered out; finished in 293.58s
real 322.36
user 1271.56
sys 141.66

### model group

Sat Dec 12 20:12:41 PST 2026
Exit 0 for -p solid-model --test seed_off --test opens_as_main --test sketch_file_roundtrip -- --nocapture

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.42s
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 456.70s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.14s
real 469.78
user 568.12
sys 12.82

The head app count breaks down into 18 seed_off, 7 notices, 68 patterns, 30 combine and 12 Recent-related successes. The ignored test measures controller time. The model includes every_tracked_part_round_trips, 380 product files and 889 old files. Nine seed routes report 231 cells each and zero wrong. Review AB reports 46 files and zero wrong.

## Final window checks

- second/only.txt (1.33 s). On f3-pc0-copy-8-apart and clevis from by-hand-6, suppress Linear Pattern 1 or Mirror 1 respectively, press Delete and choose “Delete Linear Pattern 1 only” or “Delete Mirror 1 only”. Both answers remove only the named row. Undo and Redo correctly omit an idle receipt for the suppressed row.
- second/frozen.txt (0.81 s) caught the initial Opened before geometry finished. Discarded as an endpoint. second/checktag.txt (11.98 s) waits for the failure and waiting count. Frozen v0.34.3 gives the same two failures and one waiting feature in each of C, L and M-seedsup. Each has a byte-identical twin verified by cmp. These are existing file failures, no extra notice.
- second/last.txt (3.19 s). The redundant plane prompt before Apply also occurs on the tag. With Plane 1 then suppressed Cut 1 picked, Return on the tag gives “Cut 1 repeated once”. The branch names the idle Mirror correctly. After Hole Use Pick, suppressing the now live Hole names both repeats again.
- second/finish.txt (4.62 s) and finish2.txt (4.61 s). The receipt defect extends to command-first operand picks during rollback. Select Box 2 for Fillet. The tree regains both idle marks while the bar still says “Picked: Box 2” and the instructions. Apply gives “Building Fillet. Linear Pattern 1 and Mirror 1 repeat nothing while Hole 1 is suppressed”. Chamfer and Shell also return the marks at the pick, with only “Created Chamfer 1” or “Created Shell 1” seen after Apply. Sketch on Face picked the top of Box 2 and returned the marks. Hole refused that pick and kept the rollback. Sketch Front and Finish Sketch on an empty sketch kept it too. These are observations of the pick and immediate answer, not a check of the resulting fillet geometry.

## Limits and cleanup

No Open button, Save As, Import STEP or exports, no pathless Save, no Close or Quit command in the product UI, no recovery Backup discard. All file probes used private copies. Launch, Recent, recovery, Reload and a simulated Open answer covered replacement. No separate button labelled Finish for a repeat was present. Apply and Return were the finish actions. No way to retarget the seed via Use Pick was found. No Delete only button where it would orphan a repeat. The refusal probe used a bad diameter, not a synthetic Suppress with no selection.

Skipped the individual Edit Edges, Finish Edges, Cancel Edges and Take Away Lost Edge commands, sketch subcommands beyond entry and exit, Reverse direction, Sketch marks, Separate body, Both sides, Rib flip, Cylinder other end, Hole points and the seven excluded field kinds (Driving, Outline, Point, Dimension, AxisMeasure, RoundMeasure, ExtrusionEnd). By inspection these do not change the repeat input or suppress a row. Did not exhaust every alternate pick, subcommand, rollback combination or failure order. No full crates, other status tables, demos, volume gate or arc1 review. No separate real window for every corpus file. Only the 64 with idle rows had the complete app open round. The other files had the model, byte and initial receipt checks.

At 20:14:12 PST, 104 private window PIDs recorded and 104 absent checks, none still running by pgrep. One intentional remote crash for recovery. Private mutation files compared equal to head after restoration. Worktree detached at 3dd33e4c with empty git status --short. No commit or repository change.
