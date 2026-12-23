# Review DR: `mirrorfuse1` round 5 (`d418600c`) on today's `main`: a pick on a copy whose faces join, and who took part of the face. The brief (agy), 2026-12-22 (decisions N-592, N-615, N-695, N-101, N-699)

You review code you did not write. You change no product code and commit nothing: you write probes, tables and a report. Your first line is the verdict, "Clean" or "Not clean". A review is clean when it confirms no loss of work and no wrong part or number. A fault that `main` has too, the same, is listed apart and is not a finding against this branch.

Two hours. Do the items in their order; what the time does not reach is listed at the end as not run.

## What it is

A sketch, a Hole or a Plane can be put on a face of a copy that a Mirror or a Pattern made. The row remembers which copy it stands on. When an edit makes the copies touch, their faces join into one, and the row must still be placed on the copy that was picked. On `main` such a row fails ("the end of Extrude 2 is gone") or, without a mark, moves with no word.

The law the branch is held to:

- After a join, the face the pick stands on is the part of the joined face that lies inside the seed's face carried to the picked copy.
- **Case 1.** Where that part is the seed's face whole, the seed's measure places the pick.
- **Case 2.** Where it is less than whole because of something that is no copy of the same repeat (the stock, a Cut after the repeat), that part's own extent places the pick: the hole stays where it was.
- **Case 3.** Where another copy of the same repeat has taken part of it, or the engine cannot tell, the row fails in `main`'s words.
- **Two measures.** Continuity: the place after an edit is the place before it carried with the copy, or the row failed in `main`'s words. And: nothing `main` places at hand is lost.
- A pick made on a face that was already joined when it was picked names the joined face (N-615): it has no copy to follow. `main` does the same. Such cells are counted apart and are not findings.

Round 4 was read by a reviewer who found one loss against `main` (`notes/review-dn-mirrorfuse1-third-read-report.md`, Finding 1): six cylinders of 10 mm on a circle of radius 12, 2 mm apart, and a Radial Hole on one of them refused, because "has another copy taken part of this face" was asked of boxes around the seeds, and the boxes of round seeds overlap where the circles do not.

Round 5 (`notes/mirrorfuse1-round5-report-opus.md`, a fresh engineer; what it was asked is `notes/mirrorfuse1-round5-brief.md`) is four commits in `crates/engine/src` (`names/frames/extent.rs`, `extent/siblings.rs`, the new `extent/whole.rs`, `radial_hole.rs`, `sketch.rs`, the new `sketch/apart.rs`) and tests in `crates/model/tests/copy_frames`:

1. **Whole first** (`seed_face_whole`): a face whose boundary on the built body is the seed's own has lost nothing, and the crossing check is not asked.
2. **Less than whole: decided on the seeds' own outlines** carried to each copy. Parallel copies whose outlines are apart (closer than 1e-9 counts as touching) are passed over. Parallel equal cylinders that cross take wedges from the side: the pick fails only if those arcs close the ring. Otherwise a crossing copy fails the pick in `main`'s words, unless what places the pick is still the seed's own (`measure_kept`): for a flat face, its middle is the seed face's middle; for a side, its ends are the seed's ends.
3. **Copies that are not parallel, or an outline that cannot be carried:** the row fails in `main`'s words.

Its table (15,908 cells): lost from `main` 408 before and 0 after; silently elsewhere on picks made on separate faces 16 before and 0 after.

**The engineer did not run the app's tests** (`patterns::`, `mass_properties::`, `export::` and the guard list): two runs of them were on the machine when it came to that. They are yours, in item 7.

## Two trees

Your worktree is the trial, `82ff98d6`: today's `main` with the branch (rounds 1 to 5: 25 files of `app/` and `crates/` over `main`, nothing under `vendor/`). Git joined `crates/engine/src/exact.rs` from both sides, since a batch merged into `main` today changed it too: read in `git diff` against each side that both are whole there. The second worktree is `main`, `2c9415f2`.

## Asked, in this order

1. **The finding, replayed, in a window and through documents.** The six cylinders: the Hole made by clicking in a hidden window on the trial (the row's name, the volume Properties shows; 4703.043 mm³ by hand), and `main`'s saved file opened on the trial. Then tight rings of your own: eight pins on a circle with gaps of 2, 0.5 and 0.1 mm; a ring of pins standing in a plate; a row of pins along a line at 45°. Each on both trees.
2. **Nothing `main` places at hand is lost: a table of your own**, not the engineer's lists. Other seeds (a hexagon, a slot with round ends, a D shape, a tube), other repeats (Circular of 5 and 7, Linear at 45°, a Mirror and then a Pattern of both, a Pattern of a Pattern), gaps of −0.5, 0.05, 1 and 3 mm, free and in a plate; the readers (Radial Hole, Hole by Centre, by Offset, by two edges, a sketch, a Plane); on the original and on the last copy; made, an edit that brings the join and one that takes it away, Undo, Redo, reopen. For each cell on each tree: at hand, failed in `main`'s words, failed otherwise, silently elsewhere. The counts, with picks made on separate faces and picks made on a joined face apart. A cell at hand on `main` and not on the trial is a finding. A cell silently elsewhere on the trial, for a pick made on separate faces, is a finding.
3. **Each new rule from both sides**, with shapes of your own:
   - outlines apart: copies 1e-8 mm apart and 1e-10 mm apart, and exactly touching;
   - crossing cylinders: three, four, six and twelve copies that cross; where the arcs just fail to close the ring and where they just close it. **A Radial Hole whose angle points into the wedge another copy took:** where is it drilled, on both trees, and is that the place before the join carried with the copy?
   - `measure_kept`: copies that cut a flat side evenly across its whole height (the centred Hole stays) and unevenly (it fails in `main`'s words); one case where the middle stays by accident though the part is not symmetric;
   - a later Cut that removes the rest of a ring that copies had already crossed (the engineer did not measure it);
   - copies that are not parallel: a Mirror across a plane tilted off the vertical, a Circular Pattern about an axis in the sketch's plane. At hand or failed in `main`'s words, never elsewhere, and nothing lost that `main` places.
4. **A piece with no test of its own.** The engineer reports that "whole first" taken out alone leaves every test green, because for a whole face the other two rules give the same answer. Find a case where it alone decides (copies that are not parallel and stand apart are the place to look: with it out, does the row fail where `main` places it?), and say so; or say that there is none and the piece is dead weight.
5. **The take-outs** of the report's section 5, each alone: red, one panic line each, restored, green.
6. **What held before still holds.** Four of the earlier reads' placements, through documents on both trees: the stock wall under a boss (Centre at (−18, −5, 19)), the Cut after the pattern on the original cylinder (z 6), the Mirror's copy cut 2 mm (z 14), and three bosses whose spacing goes 15, 12, 10 (the centred Hole on the last boss at x 0). And a Hole made before the repeat: a Radial Hole 3 mm from the upper end of a 10 mm cylinder, a second cylinder then joined end to end by a Pattern: z 7 on the trial (17 on `main`); `main`'s saved file with the Hole at 17 opened on the trial.
7. **Runs and windows.** On the trial: the app's `patterns::`, `mass_properties::` and `export::` and the 25 filters of `notes/app-source-guards.txt`; the engine's whole crate; the model's `copy_frames`, `copykept`, `removealone1`, `hole_copies`, `copywords`, `repeatin1`, `repeattoggle1` and `every_tracked_part_round_trips`; `tools/gate/volumes.sh`. In hidden windows on both trees: the three bosses with the spacing typed 15, 12, 10 (the row's name, the volume, the Hole's place in the saved file).
8. **The changelog.** In the trial's `CHANGELOG.md`, under "Sketches, Holes and Planes on copies" and its "Still open" list, say of each sentence whether it is true on the trial, by a probe: the example of 20 to 10 mm spacing; the two cylinders end to end; "A Hole made on a boss or cylinder before a Pattern or Mirror, or saved by an older version without a copy reference, can move without warning" (the engineer says it no longer moves; and a file without a copy reference?); "If another copy covers part of the picked face, Solid can refuse" with its tilted cube; "a small bore at one corner" and "a 10 mm long tube"; the pick made after copies overlap. I rewrite the sentences from your answer.

## Runs

The rules of `notes/common-rules.md` hold. Each cargo command with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time, in the foreground. A program you write keeps to four threads and every loop in it has a bound. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU.

The count before any run of the app's tests, read in a call of its own:

```sh
ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'
```

Start one only on a count of 0 or 1; otherwise wait and count again, in the foreground, and go on with the items that need no such run meanwhile.

The app is started only hidden: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, and `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of your own. It is stopped with the remote client's `quit`, never with a signal: no `kill` and no `pkill` in any form. `solid --help`, `solid` alone and any unknown flag open a window on the owner's screen: never run them. Never press Open, Import STEP, Save As, Export STL or Export STEP, and never Save a document without a path. `patch` is an alias that fetches from the network in this shell: use `git apply`. A test takes its folder from `TempPlace`. A saved document is named `.solid.unchecked`.

Not owed: the kernel's and the facade's crates, the model's whole crate and the demos. They run on another machine.

## The report

`report.md` in your folder, written as you go, and your last message the same text. The verdict first. Then each finding with the recipe that shows it, what both trees show and the place by hand. Then items 1 to 8 in order, each take-out with its panic line, every run with its start from `date`, exit, counts and seconds, every window with how it was ended, every probe you did not run and why, `git status --short` of both worktrees, and that nothing of yours is still running.
