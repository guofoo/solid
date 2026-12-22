# Review DN: `mirrorfuse1` round 4 (`71c540f5`) on today's `main`: the third read, by a fresh reviewer. The brief (Opus), 2026-12-22 (decisions N-592, N-619, N-629, N-630, N-636, N-692)

You review code you did not write. You change no product code and commit nothing: you write probes, tables and a report. Your first line is the verdict, "Clean" or "Not clean". A review is clean when it confirms no loss of work and no wrong part or number. A fault that `main` has too, the same, is listed apart and is not a finding against this branch.

Two hours. Do the items in their order; what the time does not reach is listed at the end as not run.

## What it is

A sketch, a Hole or a Plane can be put on a face of a copy that a Mirror or a Pattern made. The row remembers which copy it stands on (a mark). When an edit makes the copies touch, their faces join into one, and the row must still be placed on the copy that was picked. On `main` such a row fails ("the end of Extrude 2 is gone") or, without a mark, moves with no word.

The law, as ruled over three rounds (`notes/mirrorfuse1-round4-message.md`, its section "The law, made exact"):

- After a join, the face the pick stands on is the part of the joined face that lies inside the seed's face carried to the picked copy.
- Where that part is the seed's face whole, the seed's measure places the pick. Where it is less than whole because of something that is no copy of the same repeat (the stock, a Cut or another feature after the repeat), that part's own extent places the pick: the hole stays where it was. Where another copy of the same repeat has taken part of it, or the engine cannot tell the two cases apart exactly, the row fails in `main`'s words.
- Whole means whole over the face, not at sample points. The measure is continuity: the place after the join is the place before the join carried with the copy, or the row failed in `main`'s words. A place that differs with no sentence shown is the fault, whatever the cause.
- A pick fixed to a repeat that is later removed names it: ", a copy of <its name at removal> (removed)". A pick with no mark reads as on `main`.

Round 4 is the answer to the second read of another reviewer (`notes/review-cs-mirrorfuse1-report2.md`: nine placements that moved silently where the seed's face was trimmed from outside the repeat, and two red tests of the app). The engineer's report is `notes/mirrorfuse1-round4-report-codex.md`: 352 placements at creation, edit, Undo, Redo and reopen, 1,760 states, none silent elsewhere and none lost from `main`; six states refused where a copy crosses the original.

## Two trees

Your worktree is the trial, `65ad912e`: today's `main` with the branch on it. The second worktree is `main`, `b58ed93b`. The change is `git diff b58ed93b 65ad912e -- app crates`: 21 files (`crates/engine/src/names/frames.rs` and `names/frames/extent.rs` with `extent/siblings.rs`, `bindings.rs`, `radial_hole.rs`, `exact/names.rs`, `exact/cylinder_ends.rs`, `crates/model/src/document.rs`, tests). Nothing under `vendor/` differs.

The branch was written on an older tree. Since then `main` gained, among others, a chain that builds a Chamfer in triangles when its exact build fails, a count of the rounding a Place, a Mirror or a Pattern adds to a body's figures, and a Shell check over whole faces. Git merged `crates/engine/src/exact.rs`, `display.rs` and `lib.rs` from both sides without a conflict. Nobody has run the branch's tests on this tree.

## Asked, in this order

1. **The branch's own tests on the trial.** The engine's `names` and frames tests, the model's `copy_frames`, `copykept` and `removealone1`, each green. Then read the three files git merged from both sides: is each side's change whole in the result?
2. **Round 4 is the law.** Read the diff against the message. Where is "whole over the face" decided, on what (the exact body, the mesh), and can a trim smaller than a triangle pass it? Where does the engine tell "the stock or a later feature took part of it" from "another copy took part of it", and what does it do when it cannot?
3. **The second read's nine placements and the refused drill**, replayed on both trees through documents: each at hand on the trial after the edit, after Redo and after reopening, with the hand figure. Three of them in hidden windows, the Hole's place read from the window.
4. **The take-outs**, each alone, red then restored and green, one panic line each (the engineer's, in its report under "Take-outs").
5. **One step to the side.** Documents of your own, on both trees, by the measure of continuity. Not the engineer's 352. Try:
   - a seed trimmed from outside by something the table has little of: a Fillet or a Chamfer after the repeat, a Shell after the repeat, a Hole through the picked face, a second repeat over the first;
   - a copy that takes part of another's face by a turn or a tilt, and by a Circular Pattern whose copies overlap by a sliver;
   - a join that comes and goes: edit to join, edit back, Undo, Redo, save and reopen in each state;
   - every reader: sketch on face, Plane on face, Hole by Centre, by Offset, by two edges, Radial Hole; on the original and on the last copy;
   - the part 10 m from the origin and turned by an angle that is no multiple of 90°;
   - a pick with no mark (a file saved before marks, or a Hole made before the repeat): the same place as `main`, in every state.
   For each cell: at hand (the place before carried with the copy), failed in `main`'s words, failed otherwise, or silently elsewhere. One silent cell is a finding. A cell `main` builds at hand that the trial does not is a finding.
6. **Where the branch meets what `main` gained.** A Hole on a copy of a mirrored or patterned body that also carries a Chamfer the chain builds (a Chamfer on an edge whose angle varies along its length); a Hole on a copy, then a Shell. The body's figures and their doubt on both trees: the same but for the Hole's place.
7. **The removed repeat's name.** The app's `patterns::` module on the trial (about fourteen minutes). In `app/src/patterns/tests/copy_sequences.rs` the expectations moved by the rule: check ten moved cells and ten unmoved by hand against the rule. A file saved on the trial with such a pick: it opens and saves byte for byte on the trial; say what `main`'s build says of it.
8. **The app and the windows.** `mass_properties::`, `export::` and the 25 filters of `notes/app-source-guards.txt`. In hidden windows on both trees, one part: a plate with three bosses by a Linear Pattern, a Hole by Centre on the last boss, then the spacing typed down until the bosses join. What the tree row, the Properties panel and the picture show.
9. **The changelog.** The trial's `CHANGELOG.md` holds the branch's three passages as the architect joined them onto `main`'s (search for "Sketches, Holes and Planes on copies"). Is every sentence true of the trial? Give the wording for any that is not.

## Runs

The rules of `notes/common-rules.md` hold. Each cargo command with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time, in the foreground. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. A program you write keeps to four threads; a probe row that takes more than a few minutes of CPU is cut and said.

The count before any run of the app's tests, read in a call of its own:

```sh
ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'
```

Start one only on a count of 0 or 1; otherwise wait and count again.

The app is started only hidden: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, and `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of your own. It is stopped with the remote client's `quit`, never with a signal: no `kill` and no `pkill` in any form. `solid --help`, `solid` alone and any unknown flag open a window on the owner's screen: never run them. Never press Open, Import STEP, Save As, Export STL or Export STEP, and never Save a document without a path. `patch` is an alias that fetches from the network in this shell: use `git apply`. A test takes its folder from `TempPlace`.

Not owed: the whole crates of the engine, the model and the kernel, the volumes and the demos. They run on another machine.

## The report

Your last message is the report, whole: it is the only copy. The verdict first. Then each finding with the recipe that shows it, what both trees show and the hand figure. Then items 1 to 9 in order, each take-out with its panic line, every run with its start from `date`, exit, counts and seconds, every window with how it was ended, every probe you did not run and why, `git status --short` of both worktrees, and that nothing of yours is still running.
