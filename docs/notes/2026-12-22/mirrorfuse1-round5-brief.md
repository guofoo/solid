# `mirrorfuse1`, round 5: the crossing check refuses a Hole that no copy touches. The brief (a fresh Opus engineer), 2026-12-22 (decisions N-592, N-619, N-103, N-101, N-695)

You take over a branch you did not write. Its fourth round came back from a third reviewer with one finding, and that is your round. Read this, then the reviewer's report (`notes/review-dn-mirrorfuse1-third-read-report.md`, its Finding 1 and item 2), then the code.

## What the branch is

A sketch, a Hole or a Plane can be put on a face of a copy that a Mirror or a Pattern made. The row remembers which copy it stands on (a mark). When an edit makes the copies touch, their faces join into one, and the row must still be placed on the copy that was picked. On `main` such a row fails ("the end of Extrude 2 is gone") or, without a mark, moves with no word.

The law, ruled over rounds 3 and 4 (`notes/mirrorfuse1-round4-message.md`, "The law, made exact"):

- After a join, the face the pick stands on is the part of the joined face that lies inside the seed's face carried to the picked copy.
- **Case 1.** Where that part is the seed's face whole, the seed's measure places the pick.
- **Case 2.** Where it is less than whole because of something that is no copy of the same repeat (the stock, a Cut or another feature after the repeat), that part's own extent places the pick: the hole stays where it was.
- **Case 3.** Where another copy of the same repeat has taken part of it, or the engine cannot tell case 2 from case 3 exactly, the row fails in `main`'s words.
- Whole means whole over the face, not at sample points. The measure is continuity: the place after an edit is the place before it carried with the copy, or the row failed in `main`'s words.

Round 4 built cases 2 and 3 (`crates/engine/src/names/frames/extent.rs` and `extent/siblings.rs`, `bindings.rs`, `radial_hole.rs`). The reviewer confirmed it: ten placements that had moved are at hand in every state, nine take-outs are red, the app's modules are green.

## The finding

Six cylinders Ø10 × 10 on a circle of radius 12 (a Circular Pattern of 6 about Z; neighbours are 2 mm apart, nothing touches, no faces join). A Radial Hole Ø2, depth 3, 5 mm from the lower end, on copy 2 or on the original.

- `main` builds it exactly, at (7.743772, 13.412606, 5) for copy 2 and (15.487543, 0, 5) for the original.
- The branch cannot make it ("Pick the cylinder again."), and `main`'s saved file opens with `Hole 1 (failed)`: "…the side of Extrude 1, copy 2 of Circular Pattern 1 along Circle 1 is gone…".

The cause is `Mesh::sibling_obstructs` (`siblings.rs`). It asks whether another copy can have taken part of the picked face by testing oriented boxes around the uncut seed with separating axes. Around a round seed the box is a square: two squares turned 60° to each other with centres 12 apart overlap, though the circles are 2 mm apart. `CylinderFrame::for_pick` asks it of every marked pick and every pick on the original, joined or not. With the check out, both holes build at hand.

It is a loss against `main`, and a person reaches it with any tight bolt circle or ring of pins.

## Ruled for this round

Case 3 said "or where the engine cannot tell". Round 4 took that widely. It is now exact:

1. **Whole first.** Where the picked face is whole (its boundary on the built body is the seed's face's own, carried to the picked copy; for a cylinder's side, its two end circles and nothing else), nobody has taken part of it. It is case 1 and the crossing check is not asked.
2. **Where it is less than whole, who took the part is decided on the seeds' own shapes and not on their boxes.** Copies of one seed whose sweep directions are parallel, which is every Pattern and Mirror in the sketch's plane, are apart when their outlines carried to each copy are apart (two circles: the distance between centres against the sum of the radii; outlines of lines and arcs: no crossing and neither inside the other) or their ranges along the sweep are apart. Then what took the part was the stock or a later feature: case 2. The rules round 4 found stay (a coplanar cap beside the face does not bury it; coaxial cylinders can share a surface).
3. **Where it cannot tell** (sweep directions that are not parallel, an outline it cannot carry, more instances than its bound): the row fails in `main`'s words, as now.
4. **The round's measure has a second column.** Continuity as before, and: **nothing `main` places at hand is lost.** A cell that `main` builds at its hand place and the branch refuses or moves is a fault, whatever the cause.

How it is built is yours. Measure first.

## Asked

1. **The table before any change**, generated from lists, through documents, on both trees (yours and `main`):
   - seeds: a circle Ø10, a rectangle 10 × 6, an L-shaped outline, a triangle; each 10 high;
   - repeats: Circular of 3, 6, 8 and 12 at radii that leave gaps of −1 (overlapping), 0, 0.5, 2 and 6 mm between neighbours; Linear with the same gaps, along X and along a line at 30°; Mirror at the same gaps;
   - free, and standing in a plate that buries the lower 4 mm;
   - readers: Radial Hole (round seed), Hole by Centre, by Offset and by two edges, a sketch on the face, a Plane on the face; on the original and on the last copy;
   - states: made; an edit to the next gap down (the join comes) and back (it goes); Undo; Redo; reopen.
   Each cell: at hand, failed in `main`'s words, failed otherwise, silently elsewhere; and beside it what `main` does. Counts by column, and the cells lost from `main` listed. Where a combination cannot be made, say so and why.
2. **The repair, by the ruling.** After it the columns "silently elsewhere" and "lost from `main`" are 0, and every "failed otherwise" is explained.
3. **What the reviewer did not run** (its item 5): a second repeat over a trimmed seed; a Mirror across a slanted plane; a sketch and a Plane on a trimmed copy; a Hole made before the repeat (the changelog says such a Hole "can move without warning when the faces join": measure it on your head and on `main`, with the figures).
4. **A round trim.** The reviewer notes that before a join the centre of a flat face comes from the mesh's bounding box (`grid_centre`) and after a join from exact arcs (`seed_centre`), which can differ by a chord's sagitta on a face with a round edge. Take a boss whose top has a round end, join it, and give the Hole's place before and after to nine digits. If they differ by more than rounding, that is the same fault as the rest: say so and repair it or cost it.
5. **Tests.** The finding and the table's lost cells as tests through documents, asserting places against figures by hand. Each new piece taken out alone: red, one panic line each, restored, green. Round 4's tests (`crates/model/tests/copy_frames/`, `copykept.rs`, `removealone1.rs`) stay green and are not weakened.
6. **In a window.** The six cylinders: the Hole made by clicking in a hidden window on your build, and `main`'s saved file opened there: the row's name, the volume Properties shows (4703.043 mm³ on `main`).
7. **The changelog is the architect's**; change nothing in `CHANGELOG.md`. Say in the report what is true on your head of these two sentences of it: "A radial Hole 7 mm up a 10 mm cylinder can end up 17 mm up when a second cylinder joins it end to end" (the reviewer: the branch keeps a Hole picked on the original at 7; what of one made before the repeat?) and "If another copy covers part of the picked face, Solid can refuse a centred or radial Hole."

## Where you work

- Your worktree: the path given above this brief, on branch `mirrorfuse1` at `65ad912e`. That commit is today's `main` merged with round 4 (`71c540f5`); its `CHANGELOG.md` was joined by the architect. Its build folder is warm.
- `main` to compare with: the second path given above, detached at `b58ed93b`, built. Build and run probes there; commit nothing there and leave it clean.
- Commit on `mirrorfuse1` in small commits, each of one thing. No history is rewritten: a correction is a new commit. Nothing is merged or pushed.

## Runs

The rules of `notes/common-rules.md` hold. Each cargo command with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time, in the foreground. A program you write keeps to four threads and every loop in it has a bound. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU.

On your last head: the engine's whole crate; the model's `copy_frames`, `copykept`, `removealone1`, `hole_copies`, `copywords`, `repeatin1`, `repeattoggle1` and `every_tracked_part_round_trips`; `tools/gate/volumes.sh`; the app's `patterns::`, `mass_properties::` and `export::` and the 25 filters of `notes/app-source-guards.txt`.

The count before any run of the app's tests, read in a call of its own:

```sh
ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'
```

Start one only on a count of 0 or 1; otherwise wait and count again.

The app is started only hidden: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, and `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of your own. It is stopped with the remote client's `quit`, never with a signal: no `kill` and no `pkill` in any form. `solid --help`, `solid` alone and any unknown flag open a window on the owner's screen: never run them. Never press Open, Import STEP, Save As, Export STL or Export STEP, and never Save a document without a path. `patch` is an alias that fetches from the network in this shell: use `git apply`. A test takes its folder from `TempPlace`.

## The hand-back

Your last message is the report, whole: it is the only copy. First, in a paragraph: what was wrong, the repair, and the two counts (silently elsewhere, lost from `main`) before and after. Then items 1 to 7 with their tables (as files in your folder, named in the report), each take-out with its panic line, every run with its start from `date`, exit, counts and seconds, every window with how it was ended, what you did not run and why, `git log --oneline 65ad912e..HEAD`, `git status --short` of both worktrees, and that nothing of yours is still running.
