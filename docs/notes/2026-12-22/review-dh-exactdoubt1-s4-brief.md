# Review DH: `exactdoubt1` stage 4 (`02adaa7d`) and `centretiny1` (`881d6c4a`), an exact body's figures at the digits they hold. The brief, 2026-12-22

You review code you did not write. You change no product code and commit nothing: you write probes, tables and a report. Your first line is the verdict, "Clean" or "Not clean". A review is clean when it confirms no loss of work and no wrong part or number.

## What it is

An exact body's volume is summed by the kernel from numbers as large as the place the body stands at. Stage 4 charges that: the volume's stated error gains `4ε × reach × area`, reach the largest absolute coordinate of the body's box. A body that a Place or a Mirror moved is charged for the places it went through as well (round 4 of `shellwalls1`). The old charge on what the kernel sums (`summed()`) is gone.

On top of it, `centretiny1`: under half a thousandth the window writes six decimals, and a centre coordinate there was written finer than its doubt (for nought, −0.000002 on a 50 m cube standing far out). Now a value under 0.0005 that has a doubt is rounded to the larger of its doubt's step and 0.000001. The two merge together (decision N-665).

- The rulings: decisions N-657 and N-665. The messages the engineer built from: `notes/exactdoubt1-stage4-message.md` and `notes/centretiny1-message.md`.
- The engineer's reports (Codex): `notes/exactdoubt1-stage4-report-codex.md`, with its score tables beside it, and `notes/centretiny1-report-codex.md`. Its folder with every table and program is given to you to read and copy from.
- Two trees. Your worktree is the trial, `687e9a31`: `main` with round 4 of `shellwalls1` (`fc361e7e`), stage 4 and `centretiny1` on it. The second worktree is the same without the two, `b73d5d58`: the before. Round 4 itself has been reviewed by another hand (not clean, on other things) and is not yours.
- The change is `git diff b73d5d58 687e9a31`: `crates/engine/src/digits.rs`, `finish_spread.rs`, `shell/direct/mod.rs`, three files of the engine's tests and `app/src/fields/tests.rs`. Stage 4 alone is `git show 02adaa7d`, the centre's repair `git show 881d6c4a`.

## Asked, in this order

1. **The law as built is the law as ruled.** Read the diff against N-657 and the message. The edge of the Shell's refusal (`resolved`) must answer as before: show it by reading or by a probe on both trees.
2. **The take-outs**, each alone, red then restored and green, with one panic line each:
   - the reach term out (the engineer's: 858 of 860 rows, and the plate);
   - the factor 4 made 1. The engineer measured a least factor of 1.83. If the table stays green with 1, say so: then it does not hold the factor;
   - round 4's term (`fitted.standing`) out: which tests fail;
   - the centre's repair out (the product lines of `digits.rs` as in `02adaa7d`): the engineer's count is 129 of 3,852 coordinates and two unit tests.
3. **One step to the side.** Your own rows and your own references, on both trees. Say how each reference is got (exact arithmetic or more digits than a double). The engineer's rows are flat prisms, frames, a slot, a pierced plate, a tube and plates, 10 mm to 100 m, out to 100,000 lengths. Try what they do not have:
   - many faces: a Pattern, or a grid of Holes, up to the limit of 4096, on stock near and far. The kernel then sums many more terms;
   - curved bodies far out: a Revolve, a Fillet, a Hole, a Sweep or a Loft;
   - bodies turned: a Place by an angle that is no multiple of 90°, a Mirror, both in one recipe;
   - the edges of the bands: reach just under and just over where the written step changes;
   - small bodies far out: 1 mm at 1 km.
   For each row: is the written volume within its step of the reference, and what share of the stated error did the miss use. A share over 1 is a finding. Give the largest share you found and on what; the engineer's worst is 30.01%.
4. **The cost.** A body up to 1 m, within its own diagonal of the origin, that writes fewer digits on the trial than on the before is a finding. Give the smallest near body that loses a digit (the engineer's: 8 m), and three parts a person might draw (a plate 2 m by 1 m, a beam of 5 m, a frame of 20 m): before and after, as the window writes them.
5. **The centre and the area.** The area must not move. No centre coordinate may be written wrong in its last written decimal, at any size: the engineer counts 13,701 coordinates and none wrong, where the before wrote 97 wrong. Replay it on your own rows. Then try what its rows have little of: a body whose true centre coordinate is small and not nought (0.0002, 0.0004, 0.00049, 0.0005, 0.0006, and the same negative, by a sketch set off by that much), near the origin and far out. For each, what the window writes and whether it is within one unit of its last written decimal. A coordinate of 0.00049 with a doubt of 0.00003 is rounded to 0.0005 and then written by the three-decimal writer: say what a person reads there and whether it is true.
6. **The app.** The engineer's sandbox could not run it. On the trial:
   - the app's `mass_properties::`, `export::`, `fields::` and `measurement::` modules and the 25 filters of `notes/app-source-guards.txt`. The engineer wrote one test in `app/src/fields/tests.rs`, compiled it and could not run it: run it, and take the repair out under it;
   - `app/src/measurement/tests.rs:772` and `app/src/mass_properties/about/digits.rs:345` hold that a length under 0.0005 is not written: they must stand as they are;
   - `app/src/mass_properties.rs:748` and `crates/engine/tests/crossing_bores.rs:49` allow two digits and must stand as they are;
   - in hidden windows, on both trees: one ordinary part (up to 1 m, at the origin), one plate of 20 m or more, and one large cube standing far out whose centre has a nought coordinate. The Properties panel's volume, area and centre: the ordinary part's identical on both, the plate's what the law gives, the cube's nought written "0".
7. **Figures elsewhere.** Take the written figures of your own rows that changed and search the whole repository for the old ones (`app/`, `demos/`, `crates/`, `tools/`, `README.md`, `CHANGELOG.md`). The engineer's hits are `notes/exactdoubt1-stage4-hits4.tsv`.
8. **The changelog.** The engineer changed none; the architect words it at the merge. Give two sentences on what a person sees differently, with one figure before and after.

## Runs

The rules of `notes/common-rules.md` hold. Each cargo command with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time, in the foreground. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. A program you write keeps to four threads.

The count before any run of the app's tests, read in a call of its own:

```sh
ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'
```

Start one only on a count of 0 or 1; otherwise wait and count again.

The app is started only hidden: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, and `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of your own. It is stopped with the remote client's `quit`, never with a signal. `solid --help`, `solid` alone and any unknown flag open a window on the owner's screen: never run them. Never press Open, Import STEP, Save As, Export STL or Export STEP.

Not owed: the whole crates of the engine, the model and the kernel, and the demos. They run on another machine.

## The report

`report.md` in your folder, and the same text as your last message. The verdict first. Then each finding with the recipe that shows it, the figure on both trees and the reference. Then items 1 to 8 in order, each take-out with its panic line, every run with its start from `date`, exit, counts and seconds, and every probe you did not run.
