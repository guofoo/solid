# Review DH: `exactdoubt1` stage 4 (`02adaa7d`), an exact body's volume at its reach. The brief, 2026-12-22

You review code you did not write. You change no product code and commit nothing: you write probes, tables and a report. Your first line is the verdict, "Clean" or "Not clean". A review is clean when it confirms no loss of work and no wrong part or number.

## What it is

An exact body's volume is summed by the kernel from numbers as large as the place the body stands at. Stage 4 charges that: the volume's stated error gains `4ε × reach × area`, reach the largest absolute coordinate of the body's box. A body that a Place or a Mirror moved is charged for the places it went through as well (round 4 of `shellwalls1`). The old charge on what the kernel sums (`summed()`) is gone.

- The ruling: decision N-657. The message the engineer built from: `notes/exactdoubt1-stage4-message.md`.
- The engineer's report (Codex): `notes/exactdoubt1-stage4-report-codex.md`, with its score tables beside it. Its folder with every table and program is given to you to read and copy from.
- Two trees. Your worktree is the trial, `e81729a0`: `main` with round 4 of `shellwalls1` (`fc361e7e`) and stage 4 on it. The second worktree is the same without stage 4, `b73d5d58`: the before. Round 4 itself is with another reviewer and is not yours.
- The change is `git diff b73d5d58 e81729a0`: `crates/engine/src/digits.rs`, `finish_spread.rs`, `shell/direct/mod.rs`, and three files of tests.

## Asked, in this order

1. **The law as built is the law as ruled.** Read the diff against N-657 and the message. The edge of the Shell's refusal (`resolved`) must answer as before: show it by reading or by a probe on both trees.
2. **The take-outs**, each alone, red then restored and green, with one panic line each:
   - the reach term out (the engineer's: 858 of 860 rows, and the plate);
   - the factor 4 made 1. The engineer measured a least factor of 1.83. If the table stays green with 1, say so: then it does not hold the factor;
   - round 4's term (`fitted.standing`) out: which tests fail.
3. **One step to the side.** Your own rows and your own references, on both trees. Say how each reference is got (exact arithmetic or more digits than a double). The engineer's rows are flat prisms, frames, a slot, a pierced plate, a tube and plates, 10 mm to 100 m, out to 100,000 lengths. Try what they do not have:
   - many faces: a Pattern, or a grid of Holes, up to the limit of 4096, on stock near and far. The kernel then sums many more terms;
   - curved bodies far out: a Revolve, a Fillet, a Hole, a Sweep or a Loft;
   - bodies turned: a Place by an angle that is no multiple of 90°, a Mirror, both in one recipe;
   - the edges of the bands: reach just under and just over where the written step changes;
   - small bodies far out: 1 mm at 1 km.
   For each row: is the written volume within its step of the reference, and what share of the stated error did the miss use. A share over 1 is a finding. Give the largest share you found and on what; the engineer's worst is 30.01%.
4. **The cost.** A body up to 1 m, within its own diagonal of the origin, that writes fewer digits on the trial than on the before is a finding. Give the smallest near body that loses a digit (the engineer's: 8 m), and three parts a person might draw (a plate 2 m by 1 m, a beam of 5 m, a frame of 20 m): before and after, as the window writes them.
5. **The centre and the area.** The area must not move. A centre coordinate of 0.0005 mm or more that is written wrong is a finding. Under 0.0005 mm the window writes six decimals, and the trial writes 136 such coordinates wrong where the before wrote 97: known, ruled (decision N-665), repaired on a branch of its own, `centretiny1`, which merges together with this one. Count them on your rows; they are not a finding.
6. **The app.** The engineer's sandbox could not run it. On the trial:
   - the app's `mass_properties::` and `export::` modules and the 25 filters of `notes/app-source-guards.txt`;
   - `app/src/mass_properties.rs:748` and `crates/engine/tests/crossing_bores.rs:49` allow two digits and must stand as they are;
   - in hidden windows, on both trees: one ordinary part (up to 1 m, at the origin) and one plate of 20 m or more. The Properties panel's volume, area and centre: the ordinary part's identical on both, the plate's what the law gives.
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
