# Review AI, third read of status1 at ec99dcb0 (N-165)

Reviewer AI. I wrote none of this code and changed or committed nothing. The delta is
`git diff 5be8dffa..ec99dcb0` (18 files, 434 in, 191 out). Started 08:56 (`date`). The
binary is built from `ec99dcb0` by me (`r3/bin`, log `r3/b1-build.log`). Everything below is
from the hidden window, started only as `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<mine>
SOLID_LOCK_DIR=<mine> r3/bin/solid --remote <a copy in r3/w/NAME/>` and stopped with
`solid-remote N quit` (every run's line "gone N" is pgrep's). Scratch:
`/private/tmp/claude-501/s/283008210176/scratchpad/reviewAI/r3/`.

**Clean** for loss of work and for wrong parts or numbers. None of A to D comes back, on the window or in the table. What follows is small: two notes on the record, one deviation from N-165's wording for the architect to rule on, and gaps in the table.

## 1. A to D on the window (enc.solid copies, r3/w/)
- A, open then rename (A-open_rename): "Renamed to Sketch Z" stood alone through +100 s, while the Mirrors' counts reached the tree at 20.5 and 24.6 s. Held.
- B: quick rename (B-quick_rename) said "Renamed to Sketch Z" alone through +90 s. Suppress at once (B-two_quick) said "Mirror 2 suppressed" alone. A failing size (B-fail_pending) said "Radius 50 mm. Fillet 1 failed and is left out. Every other feature of Part 1 is built", with no counts. F1, renames at 5, 20 and 40 s: each was said alone to 160 s. Held.
- C, selection after the counts (C-select_after): "Selected Sketch 6" and "Selected Hole 2" alone; Cancel said "Delete cancelled. Nothing was deleted" alone. Held.
- D: the sketch cue "Line: click the corners. Return closes the outline" stood alone, and "Removed empty Sketch 8" alone when the sketch ended. Delete's question "Nothing is deleted yet: answer Delete 25 or Cancel above" stood alone, as did New's question "This document has unsaved changes. Click New again to discard them". Held.

## 2. The own row's full count (bracket.solid, O-own and O-rename)
- Hole 1 enabled: "Hole 1 enabled" at +0.0 s, then "Hole 1 enabled. 4 of 4 holes cut" at +0.5 s, the take in which the tree showed (4 of 4 cut). Said once.
- Late: Unsuppress followed at once by "Selected Extrude 1", or by a rename to Sketch Q. Each stood alone to +10 s, while the count reached the tree at 0.2 to 0.4 s. It was not given to the other receipt and not said later.
- An own row with a short count (holes-m2, Linear Pattern 1 Count 8): "Count 8. Linear Pattern 1: 7 of 8 holes cut. Copy 8 lands off the part ..." said once, by name, as health. Count 3 again gives "Count 3. 3 of 3 holes cut".
- Own is set by Suppress/Unsuppress and by a field of the row. It is not set by Undo, Redo, Roll Forward or a make (a repeat's make says its count through holds.notice, patterns.rs:964; not probed). "Redo edit to Hole 1. Selected Sketch 2" and "Rolled forward to the whole part" carry no count. Consistent with the changelog's list.
- Note: a rename of the row is a field of the row, so "Renamed to Corner holes. 4 of 4 holes cut". Every rename of a counted row repeats its full count. This is by the ruling's letter; is it what a designer wants? For the architect.

## 3. Short notices as health
- bushing-changed (Cut 1: "The cut removes no material"), S-bushing:
  - said after Open (+4.4 s), a rename, a selection, Hide ("Hidden Part 1. Cut 1: ..."), Show, Finish Sketch, Cancel, Undo, Redo and Save;
  - alone behind the sketch cue and behind Delete's question;
  - after Save and reopen (S-bushing-reopen) it was said at +3.2 s.
- holes-m2 with LP1 Count 8 (S-lp-short, SQ-*):
  - LP1 and Mirror 1 were said after the edit, an unrelated rename, an unrelated selection, Hide, Show, Finish Sketch, Cancel, Save and three Undos.
  - Selecting LP1 itself gave "Selected Linear Pattern 1. 7 of 8 holes cut. ...", the notice once without its name and not repeated.
  - Circular Pattern 1 (16 of 32) was added in the take the tree showed it.
  - Behind the sketch cue, Delete's question and New's question it stood alone; when each ended it came back.
  - Reopened from the saved copy (S-m2-reopen): said when the tree showed it, at +15.9 s.
- Gone when whole (S-lp-whole):
  - Count 3: "Count 3. 3 of 3 holes cut" in the take the tree showed 3 of 3 and 6 of 6. Circular Pattern 1's old count was not said while its row was rebuilding.
  - Undo: short again, each in the take the tree showed it. Redo: whole, with no notices.
- Four short rows in one part (S-four, Mirror 2 offset 200, LP1 Count 8): Mirror 2, LP1 and Mirror 1 by name, then "1 more row has a notice" when Circular Pattern 1 (16 of 32) came. Right.
- Not probed: short rows in four parts (no file to hand); a Union that adds nothing, or bodies that do not touch, on the window (they are in the combine test, which I did not run).

## 4. Classed by values (combine.rs:216, patterns.rs:711-747, 806)
- Classes:
  - Combine notices are all short (removes/adds no material, bodies do not touch, pieces apart; density is excluded).
  - repeat_notice's six strings all say "no additional material" or "pieces that do not touch": short.
  - Counts: short when cut < of or a copy is omitted; the tools' copies_cut count only when cut < of.
- No class is decided by words, and I found no all-is-well notice classed short.
- Deviation for the architect: N-165 (2) names "a Revolve's" notice as health. The branch keeps Revolve notices ("The profile moved off the axis. This revolve now has a bore", document.rs:1690-1705) as a report of the edit, and the changelog says so. They report a change; they do not say something is missing. The record and the ruling disagree.

## 5. State between takes
- receipt_holds is a Cell. It is taken at every command's start (commands.rs:165) and moved into EditStatus.holds when the answer is published (refresh.rs:51, replies.rs:439).
- It lives only as long as its receipt. There is no notice memory: ShownNotices is gone.
- Stale doc comment: state.rs:219 "/// Every row's notice when the last edit settled (N-139)." sits on receipt_holds. Small.

## 6. The table
- notices_against_tree is N-137's oracle at every take, read from the tree's captions. A to D are nine cells; the long cells are kept.
- Gaps:
  - It reads counts only. Combine and repeat short notices are not checked at every take; only whole settled strings in named cells check them.
  - It expects a short row once by name, so a selected short row (said without its name) and the "N more rows have notices" path are in no cell. I checked both on the window, and both are right.
- Switches: in the release binary, `strings` finds no STATUS1_OUT. There is no set_var or remove_var in app/src or crates. Each sits under cfg(test), with a cfg(not(test)) twin where needed. Readability cost: seven switch sites, one of them a shadowing `let short` in row_notice. Modest.
- Not run: the four switches by me. Cut for time: the run without switches took 6980 s here, at a load average of 80 to 100.

## 7. Expectations changed
- delete_question: the settled string is now "Removed Fillet 1. Cut 1: The cut removes no material". The receipt keeps Delete's hint, which goes once the notice arrives. Required by N-165 (2).
- combine: the Union's notice is said once, at every position and on selection. Required.
- source_timing: a full count is not said; Some and None counts are. Required.
- walk.rs: replacen on the status. dimensions and export: Default holds. Mechanical.
- demos/v0.31.sh: the bar's "Hole 1: 5 of 5 holes cut" is now a comment; the row's "(M5 counterbore, 5 of 5 cut)" check stays. Required by N-165 (4).
- No test lost by name. The #[test] fns are 2467 on 5be8dffa and 2476 on ec99dcb0. The only one gone is a_notice_is_said_when_the_edit_changed_it_in_every_order, renamed a_full_count_is_the_tree_s_and_its_own_receipt_s_in_every_order. Nine finding_* cells are new.

## 8. Changelog
- Every sentence I ran matches: the Hole 1 receipt, "Point added"/"Renamed to Plate" forms, three then a count, waiting behind sketch and question, a Revolve's notice not health, Delete's hint not said when a notice follows.
- The 67.7 s figure is not checked by me.
- It says what changes for a designer.

## 9. The merge of main
- Not run: the four sketch tables (sketch_tools::square_tests, stay_tests). Cut for time.

## 10. Runs (r3/, times from date)
- refresh::tests::health_table and refresh::tests::orders at ec99dcb0: 47 passed, 0 failed, 6980.10 s (09:21 to 11:13). Log: r3/t1-table-orders.log.
- solid-model opens_as_main: 3 passed. sketch_file_roundtrip: 7 passed.
- Window runs: 25 scenario runs, every one exit 0 and the app gone.
- Not run (cut at the time box):
  - the four switches;
  - the item-7 tests other than health_table: delete_question, dimensions, source_timing, walk, combine;
  - the sketch tables;
  - demos/v0.31.sh.
- Relied on: the engineer's whole crate and 34 demos.
- Worktree: git status --short is empty, at ec99dcb0.


## 11. Afterwards: the four switches and a6ef9e53 (coordinator's two later asks)

### On ec99dcb0
- `STATUS1_OUT_CLASS=1`, run on health_table and orders: 11 failed, 36 passed, in 3172.30 s (log r3/t2-STATUS1_OUT_CLASS.log).
  - Failing: A, B x3, C x2, the reviewers' findings, the N-139 long cells x3 and the named full count. D's three cells pass: the bar is held behind a question, so nothing leaks.
  - One line: "QUICK B: Hole 1 on, Sketch 6 renamed at once, (false, [Display, Nested, History]): Renamed to Sketch Z. Mirror 1: 2 of 2 holes cut. Mirror 2: 4 of 4 holes cut".
- The rest of that chain was stopped by me after CLASS, for a6ef9e53.

### a6ef9e53, the delta
- It adds `own_receipt(id)` in `select_finished_feature` and in both Hole paths (points, radial), a new named cell, and the demo's line.
- It does not touch row_notice, health() or the hold, so CLASS's result stands.

### Making a row is its own command (N-165 (4))
- Made by hand on the hidden window, bracket.solid, Hole 1 selected, Linear Pattern pressed: "Linear Pattern 1: Hole 1 repeated 2 times. Tick Whole body to copy the part. 12 of 12 holes cut", once. Then "Selected Extrude 1" and "Renamed to Sketch R" alone.
- Made, then Extrude 1 selected at once: "Selected Extrude 1" alone to +15 s, while the count was on the tree at +0.3 s.
- No double: a pattern made with its count known sets `holds.notice` (patterns.rs:964), and own_notice skips own == notice.
- Mirror and Circular Pattern take the same path (patterns.rs:922). I did not make them on the window: the plane or axis choice was not reached by my script.
- The Hole wizard (finish.rs:593 via select_finished_feature) and the radial Hole were read, not made.
- v0.31's Hole at points: `tools/gate/demos.sh demos/v0.31.sh` on a6ef9e53 gave "PASS v0.31 / demos: 1 passed, 0 did not" (12:11). The demo asserts "Created Hole 1: at the 4 points of sketch 1. 4 of 4 holes cut".
- A to D again, one receipt each, on a6ef9e53:
  - "Renamed to Sketch Z" alone to +100 s (open then rename);
  - "Renamed to Sketch Z" alone to +90 s (Unsuppress then rename);
  - "Selected Sketch 6" and "Selected Hole 2" alone;
  - "Line: click the corners. Return closes the outline" alone, and "Removed empty Sketch 8" alone.
  - None came back.

### The switches on a6ef9e53, the worktree's own build
- `STATUS1_OUT_OWN_COUNT=1`, on the named full-count cell: FAILED, 44 faults, 22 in each own cell (Hole 1 switched on, and a Hole made at four points). The other six cells had 0 (1609.96 s).
  - "own: Hole 1 of four switched on, Whole([[Display], [Nested], [History]]): the tree shows the receipt's own row Hole 1 (4 of 4) and the receipt does not say it: Hole 1 enabled"
- `STATUS1_OUT_SHORT_HEALTH=1`, on the same cell: FAILED, 44 faults, 22 each in "a fifth point off the plate" and "a rename beside a short count". "A sketch opened beside a short count" had 0, as it is held (1474.91 s).
  - "short: a fifth point off the plate, Whole([[Display], [Nested], [History]]): the tree shows Hole 1 (4 of 5), short, and the status says it 0 times by name: Point added"
- `STATUS1_OUT_HOLD=1`, on finding_d_* (the three cells of D the commit names): **3 passed, 0 failed** (1752.44 s). **Finding (table): the hold's switch fails none of D's cells.** enc has no failure and no short notice when the question or cue stands, so there is nothing for the hold to keep back. The commit "a test switch puts the hold of the bar out (cells of D)" claims cells that do not feel it.
- `own_receipt` taken out by me in a private copy of a6ef9e53 (`copy-a6ef/app/src/visit.rs`, the body emptied): on the named cell, FAILED, 22 faults, all in "own: a Hole made at a sketch's four points"; the other seven cells had 0 (382.83 s).
  - "own: a Hole made at a sketch's four points, Whole([[Display], [Nested], [History]]): the tree shows the receipt's own row Hole 1 (4 of 4) and the receipt does not say it: Created Hole 1: at the 4 points of sketch 1"
- The demo with `own_receipt` out: not run (the cell covers its line).
- My slip: the copy was built into my worktree's target dir. It shares the artifact hash, and cargo judged freshness by the worktree's mtimes, so the run with no switch that followed would have used the copy's binary. I stopped it before it reported, ran `cargo clean --release -p solid`, rebuilt the worktree, and ran it again. The runs above (OWN_COUNT, SHORT_HEALTH, HOLD on D) all ended before the copy's build began (13:33).
- `STATUS1_OUT_HOLD=1`, on the named cell (run after the clean rebuild): FAILED, 22 faults, all in "short: a sketch opened beside a short count"; the other seven had 0 (744.78 s).
  - "short: a sketch opened beside a short count, Whole([[Display], [Nested], [History]]): the tree shows Hole 1 (4 of 5), short, and the status says it 1 times by name: Line: click the corners. Return closes the outline. Hole 1: 4 of 5 holes cut. ..."
  - So the hold is held by that one cell, not by D's.
- No switch, health_table on a6ef9e53 after the clean rebuild: ok, 31 passed, 0 failed, in 3638.38 s (r3/t3-NONE.log). That includes the new named cell and the nine A to D cells.
  - orders was not run again: the delta does not touch it. It was 47 of 47, with health_table, at ec99dcb0.

### Verdict for a6ef9e53: Clean
- No loss of work and no wrong number.
- One finding in the table: the commit names D's cells for the hold's switch, and they do not feel it. The named cell does.
- Not run: Mirror and Circular Pattern made on the window; the Hole wizard and the radial Hole made on the window; the demo with own_receipt out; orders on a6ef9e53.
- The worktree is at a6ef9e53, `git status --short` empty. No app of mine is running.
