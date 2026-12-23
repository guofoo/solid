# `mirrorfuse1`, round 6: three findings of review DR. A crossing copy is passed over only on what the face is, never on a number that can coincide. The message (to the round 5 engineer, Opus), 2026-12-22 (decisions N-712, N-695, N-101, N-103)

Review DR read your round 5 on today's `main` (`notes/review-dr-mirrorfuse1-r5-report.md`, with its probes, tables and logs in `notes/review-dr-mirrorfuse1-r5-evidence/` and whole in the reviewer's folder). **Not clean, on three findings.** Read its "Findings" and "Item 3" first.

What it confirmed is most of the round: the six cylinders at hand in windows and through documents (104 of 104); on a table of its own of 10,560 cells, **nothing `main` places at hand is lost and nothing lands silently elsewhere on a pick made on separate faces** (7,128 at hand where `main` has 5,688 and 216 silent moves); `seed_face_whole` alone decides a case (a notched octagon, mirrored, apart, boxes overlapping); every take-out red but that one; what held before still holds; the app's modules, the model's seven binaries, the engine's crate, the volumes.

## The three findings

1. **`measure_kept` is satisfied by a coincidence, and a centred Hole moves 1.000 mm with no word** (`3C_cancel_joined_c2`). A Cut after the patterns takes the left 2 mm of the cap, so the Hole stands at +1. Then a copy is moved to cover the right 2 mm. What is left, [−3, +3], has the middle of the uncut seed, 0: `measure_kept` says nothing was taken, and the trial drills at 0. `main` fails in its own words.
2. **"The copies do not close the ring" is asked of the copies alone, and a Radial Hole moves 2.500 mm with no word** (`3D_mir_copy_uf`). A Cut has taken the rim of the mirrored copy but for one arc; a parallel copy then takes that arc. The copies' arcs do not cover the circle, so the crossing is passed over; the end the Hole is measured from has dropped from z = 20 to 17.5, and the Hole with it. `main` fails in its own words.
3. **A Radial Hole on cylinders standing in a plate, 1e-8 mm apart, is refused where `main` places it at hand** (`3A_cyl_circ6_plate_1e-8` and three more). `siblings.rs:87` allows `1e-9 * (1 + height + lift)` between outlines: the height of the sweep is in an allowance about the outline's plane.

Findings 1 and 2 are the kind the grade is hardest on: a part that lands in a wrong place and says nothing, where `main` said so. Finding 3 is a loss against `main`.

## Ruled

The law of N-695 stands, and its case 3 is said once more, for what round 5 added:

- **(5) The place of a pick on a copy is the reader's measure on the copy's face without what the other copies took from it.** A Cut, or any feature that is not a copy of the repeat, trims the face and the place follows it. A copy that covers part of the face does not move the place.
- **(6) A rule that passes a crossing copy over must show that, on the face as it is after every feature.** It may place the pick only where it can account for what is missing from the face: what the copies' own outlines cover of the seed's face, and what something else took. One number that agrees (a middle, the copies' arcs alone) shows nothing: a second trim can restore it.
- **(7) Where it cannot account for it, the row fails in `main`'s words.** This is the round: on findings 1 and 2 the answer is `main`'s failure. If the same code gives the hand place (+1 for the cap, z = 15 for the Radial Hole: the measure with the copies' part given back), that is better and is taken; it is not owed.
- **(8) An allowance is about what it compares.** Whether two outlines stand apart is asked in their plane, to the spacing of the numbers at their size and place; the height of the sweep is not in it. The four cells of finding 3 build as on `main`.

## Asked

1. **The repair, by (6), (7) and (8).** No reader is left with a test on a single number. Say for each of the round 5 rules (whole first; outlines apart; the arc union; the full-height rule; `measure_kept`; `flat_side`) what it now shows about the face and where it gives up.
2. **The class as a table,** generated from lists, in `crates/model/tests/copy_frames/`: your seeds × your repeats × **a later Cut on each side and at each end of the picked face** × an edit that brings a copy across the other side or end × the readers, at made, edited, undone, redone and reopened. Every cell is at its hand place or fails in `main`'s words; none is elsewhere where `main` is not elsewhere. The two recipes of findings 1 and 2 are rows of it by name, and the four cells of finding 3 are rows of your `apart` table.
3. **Nothing lost.** The reviewer's table again on your head (`probes/dr_item2.rs` and `compare_item2.py` in its folder; copy them into your folder, do not write in its folder): at hand not under 7,128 on separate faces, 0 lost from `main`, 0 silently elsewhere. And its items 3, 4 and 6 again (`dr_item3_4*.rs`, `dr_item4_oct.rs`, `dr_item6.rs`): every row as in its report but the three findings.
4. **Two cells to settle.** `3E_mir30_cross_trim_radial` and `3E_circX_radial_tight_y10.5_trim`: `main` builds, your head refuses, and the reviewer took that as the law's case 3 for copies that are not parallel. Work out the hand place of each. Where `main` is at hand, it is a loss and the row is kept as on `main`; where `main` is not at hand, the refusal stands, and say what a person reads in the document.
5. **Faults that `main` has too** (the reviewer lists four groups apart): none is repaired here. Say for each whether your repair changes it, and name the ones that are of the same cause as findings 1 and 2 on the original (`3D_cut2.5_fe5`, `3C_cancel_orig`).
6. **Take-outs,** each alone, red with its panic line, restored, green: each piece of this round's repair; and `seed_face_whole`, which had no test of its own: the reviewer's notched octagon as a row.
7. **For the changelog:** the reviewer's item 8 found one sentence no longer true (a Hole made before a Pattern or Mirror now stays). Say in one sentence each what is true on your head of: a Hole made before the repeat; a file saved by an older version without a copy reference; a copy that covers part of the picked face.

## Where you work

Your worktree is `reviewQ`, on `mirrorfuse1` at `d418600c`, clean, as you left it. `main` to compare with is `reviewQm` at `2c9415f2`. Your folder is the same. This round's notes are added to its `notes/`. The reviewer's folder, read only: `/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dr`.

Two hours. If (7) is in and the table of item 2 is green before that, hand back; what the time does not reach is listed.

## Runs

As before: release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time, in the foreground. On your last head: the model's `copy_frames`, `copykept`, `copywords`, `hole_copies`, `removealone1`, `repeatin1`, `repeattoggle1` and `every_tracked_part_round_trips`; the engine's whole crate; `tools/gate/volumes.sh`; the app's `patterns::`, `mass_properties::` and `export::` with the 25 filters of `notes/app-source-guards.txt`, after the count of runs of the app's tests (start one only on 0 or 1):

```sh
ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'
```

The app is started only hidden, with `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path and `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of your own, and ended with the remote client's `quit`, never with a signal. It has no `--help`: started with it, with an unknown flag or with nothing, it opens a real window on the owner's screen. `patch` is an alias that fetches from the network in this shell: use `git apply`.

## The report

Your last message is the report, whole: it is the only copy. First, in a paragraph: what each of the three findings does now. Then items 1 to 7 with their tables in your folder, each take-out with its panic line, every run with its start from `date`, exit, counts and seconds, what you did not run and why, `git log --oneline d418600c..HEAD`, `git status --short`, and that nothing of yours is still running.
