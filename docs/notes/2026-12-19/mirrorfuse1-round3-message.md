# mirrorfuse1, round 3: review CS's two findings (message to the same engineer), 2026-12-19 (decision N-592)

Review CS (a reviewer of another kind, with windows, 21:11 to 23:48)
read `mirrorfuse1` (`81a1dbb8`) on its trial with `main`. Its report,
probe and tables are in your folder (the header says where).

**What held.** The six replays of the class in hidden windows (a
Hole, a sketch with an Extrude or a Cut, on a copy whose face joins by
Keep original, by an overlap, by a Circular Pattern's angle or count):
exact on the trial at the hand volume and place after the edit, Undo,
Redo and reopening, where `main` fails each with an untrue "is gone".
B's sentence in a window and in 131 rows. Your three take-outs red in
its hands. 380 states of Linear and nested repeats: 335 right against
`main`'s 95, none lost. Priority cycles 70 of 70, damaged marks 45 of
45, law F 32 of 32 byte for byte, side faces and `SketchHoles` and a
hollow Hole to Next right. Engine 490, model 934 and 4 ignored, guards
44, `patterns::` 68, 39 volumes, four demos.

## The two findings: a row lands on another copy with no word

Both come from one place. `Mesh::face_index`
(`crates/engine/src/bindings.rs`) asks `joined_face` first for every
complete marked pick and returns the joined face's index. Whoever then
reads something of that face that belongs to its extent, and not to
the copy's frame, reads the extent of all the copies together.

**1. A Radial Hole on a copy of a cylinder whose copies fuse along the
axis.** `RadialHole::resolve` (`crates/engine/src/radial_hole.rs`)
takes the index from `face_index` and measures `from_end` from
`frame.chosen_datum(..)`, the axial limits of the face. A ⌀10 × 10
cylinder, a Linear Pattern of 2 along its axis at spacing 20, a ⌀2
Radial Hole on copy 2 at 5.02 from its lower end; the spacing changed
to 10: by hand the hole is at z = 15.02; `main` fails ("the side of
Extrude 1, copy 2 of Linear Pattern 1 along Circle 1 is gone");
your head builds it at z = 5.02, in copy 1, row and bar without a
word. Six of the reviewer's seven coaxial cases (Linear 2 and 3
copies, fuse and overlap, lower and upper end; a Mirror across the end
cap) land 6 to 10 mm off; the seventh is right only because the copy's
end is the joined face's end.

**2. A centred Hole on a copy whose flat face joins.**
`project_named_entry` (`bindings.rs`), for `name.is_centred()`, reads
`outer_rim_centre(i)` or `grid_for_name(i, ..)` of the joined face. A
plate with a 10 × 10 boss, a Linear Pattern of 3 at spacing 20, a Hole
on copy 3 with Centre pressed; the spacing changed to 10: by hand
(0, −15); `main` fails ("the end of Extrude 2, copy 3 of Linear
Pattern 1 is gone"); your head drills at (−10, −15), the centre of
copy 2, with no word. Three of four cases land off; the fourth is
refused. The reviewer notes `PickName::offset()` goes through
`grid_for_name(i, ..)` the same way; no capture of this build writes
it with a mark, a file written by hand can.

`main` fails both honestly. The head puts a feature silently in a
wrong place: that is the one thing a review may not pass (N-101).

## Law

A marked pick found through a joined face is placed only by what
belongs to the picked copy: its frame (`datum_frame`) and its own
extent. Nothing of the joined face's extent, centre, grid or axial
limits places it. Where the copy's own extent cannot be had exactly,
the row fails as on `main`, in `main`'s words. A failure there is
honest and is listed as still open; a silent other place is not.

## What is asked, measured first

1. **The readers, by reading the code.** Every place that takes a
   face index for a pick that can carry a mark (`face_index`,
   `named_face_index`, `named_face_pick`, and what calls them) and
   then reads something of face `i` beyond its surface: bounds, axial
   limits (`cylinder_frames[i]`'s `datum` and `exact_datum`),
   `outer_rim_centre`, `grid_centre`, `grid_for_name`, a rim, an edge
   used as a reference for two distances, the face's middle, an Up to
   Face's extent, a Plane's or a sketch's origin. A list: the reader,
   what it reads, which rows and placements reach it, whether a joined
   face changes its answer.
2. **The table, generated from that list:** each reader by the
   placements that reach it (anchor, Centre, offset written by hand,
   the Radial Hole's lower and upper end, edge distances, and the
   rest of your list) by the joins of your stage tables (Mirror by
   Keep original, fuse and overlap; Linear in one and two directions,
   copies 2 and 3; Circular by a picked axis and by the origin;
   nested), through documents, with the edit, reopening, Undo and
   Redo, against hand figures, on `main` and on your head. Three
   counts: at the hand place; failed in `main`'s words; **somewhere
   else with no word**. The reviewer's seven and four are among the
   cells and must reproduce before the repair.
3. **The repair, by the law.** For each reader: the copy's own extent
   where it can be had exactly (the seed's limits or centre carried by
   the copy's frame), else the failure. Say per reader which and why.
   After it the third count is 0 in every cell, and no cell that was
   at its hand place before is lost.
4. **The reviewer's cases as tests** through documents, with their
   hand figures, in the model's `copy_frames`.
5. **Take-outs:** each repair out alone, its cells red, the panic
   lines; restored, green.
6. **Kept:** your stage tables' counts by state (no right state
   lost), law F (a document `main` saved opens and saves byte for
   byte), B's sentences, your three earlier take-outs.
7. **The changelog,** your entry: "If the edit joins that face to the
   others, Solid can still find the copy you picked" made true of the
   head: what follows the copy, and under still open what fails
   honestly, with one figure each.

Do not stop on what a table shows: report it, repair what the round
names, count the rest.

## Your worktree

`/Users/edwardtan/git/solid-new/.worktrees/new/frameM` is on
`fuseplace1`, which has no commit of its own yet (it is at
`81a1dbb8`). This round is on `mirrorfuse1`: `git switch mirrorfuse1`
and commit there. `fuseplace1`'s go-on waits until this round is read.
Do not merge `main` in this round: `mirrorframe1`, which you stand
on, is being integrated with it by another engineer tonight.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a
time, in the foreground: the engine's whole crate; the model's
`copy_frames`, `removealone1` and every other test file you touch;
`tools/gate/volumes.sh`; the seven guards
(`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
and last the model's whole crate
(`cargo test --release --offline -p solid-model --no-fail-fast`),
which is owed because the round changes where a body's Hole is built
(N-522). One test of that crate, `exact_profiles`' resized pillow
blocks, times out on a busy machine on `main` too: if it is red,
rerun that binary alone and report both.

## Rules

Your sandbox is as before: builds, test binaries, the volume gate and
commits; no app window, no demo script, no process listing (the
reviewer replays in windows at its second read). Nothing under
`vendor/`, `app/`, `docs/`, `tools/` or `demos/`. `patch` in this
shell fetches from the network: `git apply` or `/usr/bin/patch`.
Nothing is pushed.

## Hand back

`report9.md` in your folder and as your last message: the list of
readers; the table before and after with the three counts; per reader
the repair or the failure and why; the tests; the take-outs with
their panic lines; the commits with their files;
`git diff --stat 81a1dbb8 HEAD`; the runs with exit, passed, failed,
ignored, seconds; times from `date`; every probe not run.
