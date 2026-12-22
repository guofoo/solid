# Review DM: `exactdoubt1` stage 4 with `centretiny1`, as it stands on the batch: a short second read of its two merges. The brief (a fresh agy reviewer), 2026-12-22 (decisions N-677, N-686, N-691)

You review code you did not write. You change no product code and commit nothing: you write probes, tables and a report. Your first line is the verdict, "Clean" or "Not clean". A review is clean when it confirms no loss of work and no wrong part or number. A wrong number that the before tree writes too, the same, is listed apart and is not a finding against this change.

This is a short read: an hour and a half. Do the items in their order; what the time does not reach is listed at the end as not run.

## What it is

Stage 4 is a law for an exact body's figures: the volume's stated error gains `4ε × reach × area` (reach: the largest absolute coordinate of the body's box), and under half a thousandth a centre coordinate is rounded to what its doubt allows (`centretiny1`). Another reviewer read it once, on an earlier tree (`notes/review-dh-exactdoubt1-s4-report.md`; the rulings on it are decisions N-673 a and N-677 c: a true step one digit coarser on very large or distant bodies is the law's price).

Since that read the branch was merged twice with what the tree gained beside it, by its engineer:

- with round 5 of `shellwalls1`, where a body that a Place or a Mirror moved is charged for the places it went through (`notes/exactdoubt1-union-report-codex.md`; two commits of tests, `71ee0347` and `0baec710`);
- with the batch that is merging now: `chamfersize1`'s chain (a Chamfer whose exact build fails is cut at its size in triangles on the exact body before it, links 2 and 3, or built plain, link 4), `shellwalls1` merged with it, `shelldrop1`, `propswrap1b` (`notes/exactdoubt1-stage4-union2-report-codex.md`; one commit, comments only, `13e18960`).

Two trees. Your worktree is the trial, `2a079e64`: the batch (`3f06e538`) with the branch on it. The second worktree is the batch alone, `3f06e538`: the before. The change is `git diff 3f06e538 2a079e64 -- app crates`: nine files. The architect has compared the product lines of `digits.rs`, `finish_spread.rs` and `shell/direct/mod.rs` with what the first reviewer read (`git diff b73d5d58 687e9a31`): the same lines. `exact.rs` differs in a doc comment alone.

## Asked, in this order

1. **The tests the merges moved.** `crates/engine/tests/shell_flat/places.rs` with `places/exact_volume.rs`, `crates/model/tests/shell_documents/moves.rs`, `crates/engine/tests/crossing_bores.rs`. For each assertion that differs from the before: is it weaker? `moves.rs` pins four written steps by equality (the 4 m Box moved 100 mm, the 2 m Box 100 m out, the 32 Boxes, the L) and the Pattern's allowance: work the L's hand figure again (the floor and the wall strips at t = 0.057) and one other row, by your own arithmetic.
2. **The take-outs**, each alone, red then restored and green, one panic line each (the engineer's six, section 5 of its second report): the exact reach; the factor 4 made 1; the tiny-coordinate repair; the exact standing in the volume; link 2's stock count; link 3's stock count.
3. **One step to the side: where the law meets the chain.** The engineer says stage 4's term enters a Chamfer that a link built (a triangle body) not at all, and the move's charge once. On rows of your own, not the engineer's 44, on both trees:
   - a Chamfer taken by link 2, one by link 3 and one by the plain route, each at home, 1e6 and 1e7 mm out, and sent out and brought back by a Place and by a Mirror;
   - the same stock without the Chamfer, exact, the same ways.
   For each: the written figure and step on both trees; a reference by hand or in more digits than a double; whether the written figure is within its step of the reference; the share of the stated error that the miss used. A share over 1 is a finding. A triangle body whose written figure or step differs between the trees is looked at twice: the law is for exact bodies.
4. **The app.** The engineer's sandbox cannot run it. On the trial: the modules `mass_properties::`, `export::`, `fields::`, `measurement::` and `refresh::tests::approx1::`, and the 25 filters of `notes/app-source-guards.txt`. `app/src/fields/tests.rs` holds the one app test of this change: take the centre's repair out under it, red, and restore.
5. **In hidden windows, on both trees**, three parts, the Properties panel's volume, area and centre:
   - an ordinary part (up to 1 m, at the origin): the same on both, to the character;
   - a plate of 20 m or more: what the law gives, against your reference;
   - a chamfered part that link 2 builds, 1e7 mm out and brought back: the same on both.
6. **The changelog.** Two sentences on what a person sees differently on the trial, with one figure before and after.

## Runs

The rules of `notes/common-rules.md` hold. Each cargo command with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time, in the foreground. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. A program you write keeps to four threads; a probe row that takes more than a few minutes of CPU is cut and said.

The count before any run of the app's tests, read in a call of its own:

```sh
ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'
```

Start one only on a count of 0 or 1; otherwise wait and count again. Other work on this machine runs the app's tests today: expect to wait.

The app is started only hidden: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, and `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of your own. It is stopped with the remote client's `quit`, never with a signal. `solid --help`, `solid` alone and any unknown flag open a window on the owner's screen: never run them. Never press Open, Import STEP, Save As, Export STL or Export STEP, and never Save a document without a path. `patch` is an alias that fetches from the network in this shell: use `git apply`.

Not owed: the whole crates of the engine, the model and the kernel, the volumes and the demos. They run on another machine.

## The report

`report.md` in your folder, written as you go, and the same text as your last message. The verdict first. Then each finding with the recipe that shows it, the figure on both trees and the reference. Then items 1 to 6 in order, each take-out with its panic line, every run with its start from `date`, exit, counts and seconds, every window with how it was ended, every probe you did not run and why, `git status --short` of both worktrees, and that nothing of yours is still running.
