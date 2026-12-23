# Review DR, second read: `mirrorfuse1` round 6 (`93ae37ab`) on today's `main`. The brief (the agy reviewer of the first read, in the same conversation), 2026-12-22 (decisions N-712, N-719, N-101, N-103)

Your three findings went back to the engineer with the law said once more (`notes/mirrorfuse1-round6-message.md`: laws 5 to 8). Its round 6 is in: `notes/mirrorfuse1-round6-report-opus.md`, with its tables, take-out logs and its copies of your probes in `notes/mirrorfuse1-round6-evidence/`. It says all three are repaired, nothing `main` places at hand is lost, and four groups of faults that `main` has too now fail in `main`'s words.

You wrote none of this code and you are not asked to agree with the report. A review is clean when it confirms no loss of work and no wrong part or number.

## Where you work

- **The trial:** this worktree, detached at `97f54a3d`: today's `main` with the branch's head. The branch's change is in it whole.
- **`main` to compare with:** the same tree as in your first read (`reviewQm`, at `2c9415f2`). Nothing under the engine's or the model's sources has changed on `main` since, so your tables of `main` stand; say where you use them and where you run `main` again.
- **Your folder** is the same; write this read's files into a new folder `r2/` in it, and the report as `report2.md` beside your first.
- The engineer's folder is readable as before; do not write in it.

## What changed, in the engineer's words

A crossing copy is no longer passed over on one number. For each axis of the reader's measure, where a crossing copy reaches past an end of the face, that end must be the seed's own end, or made of copies' trims alone, or of trims of features made before the repeat alone, or of one later feature alone whose convex tool holds all of the face beyond the end; and the measure on the face as built must equal the measure with the copies' part given back. Anything else fails in `main`'s words. Where outlines are apart and the kernel still joined a copy's face inside the seed's face, the pick fails in `main`'s words. The allowance between outlines is `64·ε·(1 + the largest coordinate)`, in their plane.

## Asked

1. **Your three findings, by your own probes.** `3C_cancel_joined_c2`, `3D_mir_copy_uf` and the four cells of finding 3, at made, edited, reopened, undone and redone: what each does on the trial, in its words or its place against the hand figure.
2. **Nothing lost.** Your table of 10,560 cells again on the trial: at hand on separate faces not under 7,128; lost from `main` 0; silently elsewhere 0 on separate faces, and on joined faces only where `main` is at the same place.
3. **Every failure the round added is a failure `main` was owed.** The engineer says rows where `main` is elsewhere now fail (its item 5: four groups), and two centre rows now fail at make "as `main` does". For each group: the hand place, where `main` puts the Hole, and what the trial says. **A row `main` builds at its hand place and the trial fails is a finding.**
4. **The accounting, one step to the side.** Each of the four ways an end may be held, at its edge: two later features at one end; a later Cut whose outline is not convex (an L); a later Cut that takes only part of the face beyond the end; a feature made before the repeat and a copy at the same end; a later Hole, Fillet, Chamfer or Shell at the end in place of a Cut; a later Pattern or Mirror of a Cut; both ends held in different ways; the second axis of a measure that has two. Seeds a circle, a square and one outline of your own; Linear, Circular and Mirror. **Every cell is at its hand place or fails in `main`'s words. One that lands elsewhere without a word, where `main` does not, is a finding; so is one `main` has at hand that the trial fails.**
5. **The engineer's table on `main`.** It did not run its new class table (`crates/model/tests/copy_frames/class.rs`) on `main`. Of its 24 edited cells 18 are at hand, 2 fail "is gone" and 4 fail "has split". What `main` does on those six, and whether the 18 hand places are right by your arithmetic on six of them.
6. **A copy joined inside the seed's face with outlines apart:** what `main` does on such a part (the engineer's row is in `apart.rs`), by the hand place.
7. **The allowance.** Outlines apart by a little more and a little less than it, on parts at the origin, at 1,000 mm and at 1,000,000 mm, and on a part a thousandth of the size: as `main`, or `main`'s words; never elsewhere.
8. **Take-outs,** each alone, red with its panic line, restored, green: the engineer's eight (its `r6/takeouts.txt`). It says the old allowance put back leaves finding 3's four cells green and turns only its new row red: confirm or correct.
9. **Files.** A document of each finding saved by `main` and opened on the trial, and one saved by the trial and opened on `main`: what each shows, and that saving again changes no byte. In a hidden window: finding 1's document with its words in the tree and on the status line, and Replace Reference done as the words say.
10. **Nothing else moves.** On the trial: the model's `copy_frames`, `copykept`, `copywords`, `hole_copies`, `removealone1`, `repeatin1`, `repeattoggle1` and `every_tracked_part_round_trips`; `tools/gate/volumes.sh`; the app's `patterns::`, `mass_properties::` and `export::` with the filters of `notes/app-source-guards.txt`. The engine's whole crate is run on another machine: leave it.
11. **The three sentences for the changelog** (the report's item 7): each true by a document of yours, or corrected.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in the environment of every cargo command, one at a time, in the foreground: start no background task and no timer, and do not end your message while a command is running or before the report is written. Every loop in a probe has a bound. Before a run of the app's tests, count the runs of them on the machine and start one only on 0 or 1:

```sh
ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'
```

A window is started only as `MAKEPAD_HIDE_WINDOWS=1 ./target/release/solid --remote <file.solid>` with a private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`, and ended with the remote client's `quit`; never `kill`. The `solid` binary has no `--help`: with it, alone or with a flag it does not know it opens a window on the owner's screen. Never press Open, Import STEP, Save As, Export STL or Export STEP, and never Save a document without a path. `patch` is an alias that fetches from the network in this shell: use `git apply`. Both trees are left as you found them: detached, clean.

Two hours.

## The report

`report2.md` in your folder, and your last message the same text. First line: **Clean** or **Not clean**. Then the findings, each with the smallest document that shows it, the hand figure, what `main` does and what the trial does. Then items 1 to 11 with their tables in `r2/`, each take-out with its panic line, every run with its start from `date`, exit, counts and seconds, every window opened and how it was ended, every probe you did not run and why, and the state of both trees.
