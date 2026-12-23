# Review DT: `mitrefall2` (`a54c2db2`) on today's `main`: a Shell from triangles asks the moving face, and refuses what it cannot verify (law M). The brief (agy; written for an Opus reviewer and given to agy by decision N-712), 2026-12-22 (decisions N-706, N-711, N-712, N-101, N-103, N-701)

You review code you did not write. You change no product code and commit nothing: you write probes, tables and a report. Your first line is the verdict, "Clean" or "Not clean". A review is clean when it confirms no loss of work and no wrong part or number. A fault that `main` has too, the same, is listed apart and is not a finding against this branch.

Two hours. Do the items in their order; what the time does not reach is listed at the end as not run.

## What it is

Where the exact kernel does not build a Shell, the engine builds it from triangles. On a part with flat faces it first tries a cutter: every face moved inward by the wall and the moved faces joined at their mitres. Where the cutter declines, the engine erodes the stock by a polyhedron tangent to all the faces. On a stock that is not convex and has sloping faces that erosion is wrong: a slope far away clips a mitre here. The engineer measured it on `main` (`notes/mitrefall1-stage1-report-codex.md`): of 1,125 entries (354 generated documents and 22 of an earlier review, each by three entries, with figures from plane integrals that read no triangle) 303 were written within their step, **487 outside it** and 335 refused.

The law the branch is held to (M, decision N-706):

1. **The cutter's question is about the face.** A moving corner meets a moving face where it meets the face's own outline, holes and separate patches counted, contact with an edge included. `main` asked the face's plane.
2. **An eroded Shell is published only where erosion is known to be right:** on convex stock, on stock whose faces are all parallel or square to each other, and wherever the cutter did not decline. After a decline on any other stock the Shell is refused.
3. **The refusal says what is true:** "The shell's inner corners could not be verified. Try a thinner wall or change the shape near the corners."
4. **Nothing else changes.**

The engineer's result on the same entries (`notes/mitrefall1-stage2-report-codex.md`): 394 within, 6 outside, 725 refused, and 728 with three entries that could not be measured before. The six outside are the exact kernel's, on `main` the same, held by the new test by name, and are another branch's (`shellflush1`): they are no finding here.

**What was accepted when the law was ruled, and is no finding:** nine builds that `main` gets right are refused, three entries each of the documents `wedge_one_4.05`, `wedge_touch_4` and `wedge_touch_4.05` (nothing tells them from 444 wrong ones). **Any other body that `main` builds right and the trial refuses is what this review is for:** each is listed with its recipe and the figure by hand, and they are counted. The ruling was made on generated stocks with Draft, a Loft and a wedge. Whether the cost is larger on the parts a person makes is not known.

The change is in the engine alone: `crates/engine/src/shell/mitres.rs` (the cutter, its face test `touches`, the two exemptions, `cutter` now answering a cavity, "erode" or nothing), `crates/engine/src/shell.rs` (`exact_shell`: the refusal before the erosion is built, or after the placement and closure checks where the part stands far from the origin; `Construction::Unverified`), `crates/engine/src/mesh_engine.rs` (the refusal after `check_volume`). Its test is the model's `shell_mitres` (four files).

## Where things are

Your worktree is the trial, `2c733cc3`: today's `main` with the branch (seven files over `main`). The second worktree is `main`. Both are named in the header above this brief, with your folder and its `notes/`.

## Asked, in this order

1. **The app's modules, first.** What is already run on this tree is in the header. Run what it leaves to you. A red test is written into your report file at once, with its panic line, before you go on.
2. **The table, by your own arithmetic.** Thirty rows of the engineer's table of your choosing, across its four groups (F1 to F8, inward Draft, outward Draft, Loft and wedge) and its three entries: the body by hand from a program of your own that reads no file of the branch's test, against what the trial writes and what `main` writes. Every figure the trial writes is within its step. Show five rows where `main` writes a wrong figure and the trial refuses, with both figures.
3. **Rule 1, on stocks of your own.** A corner that crosses the plane of a face outside the face (the cutter must build, and the figure is the hand figure); one that meets the face inside it, on its edge, on the rim of a hole in it, and on a second patch of the same plane (the cutter must decline). The ray in `touches` is cast along an axis chosen from the normal: the same part turned 30°, 45° and 90° about each axis, mirrored, and moved 1 m, 1 km and 100 km out answers the same and writes the same volume.
4. **Rule 2, on the parts a person makes.** Not Draft on a block alone. An L, a T and a U with one Chamfer and with two; a stepped block with a Draft on one face; a plate with a pocket and a sloping rib; a Loft with a boss; a Mirror and a Pattern of such features; a 20° notch with 0.5 mm walls (it wrote 5812.405 mm³ for 5841.854 on `main` and is queued there as `shellnotch1`: say what the trial does with it). For each, by the three entries where they differ: what `main` writes and what the trial writes, against the body by hand. Count: right on both; wrong on `main` and refused on the trial; **right on `main` and refused on the trial** (each one named); wrong on both (each one named: a wrong figure the law still lets through is a finding).
5. **The exemptions.** A convex stock and a stock of parallel and square faces are eroded as on `main`: twenty of each, the figure by hand. A stock that is square but for one face 0.001° off, and one that is convex but for a dent of 0.001 mm: which side of the rule each falls on, and that the figure written is right either way.
6. **The refusal, in the window.** Hidden windows of the trial and of `main`. A document whose Shell the trial refuses: what the tree and the status bar say; the sentence is the law's; the part before the Shell is shown and nothing else is lost; typing a thinner wall that builds recovers; Undo and Redo. A document saved by `main` with such a Shell and its wrong figure, opened on the trial: what it shows, and that saving it again changes nothing but what the refusal changes. Where no thinner wall builds (the engineer names 56 such entries in its `m2-options.tsv`), what a person reads and whether it is true.
7. **The picture before the answer.** While such a Shell is building, does the window show an eroded body before the refusal arrives? Say what is seen and for how many frames; whether that is a fault is ruled by the architect.
8. **Far out.** Where the part stands so far out that rounding exceeds the plane tolerance, the branch keeps `main`'s placement and closure refusals and refuses an unverified body after them. Three stocks of your own at 1e6, 1e8 and 1e9 mm: the sentence on `main` and on the trial, and that nothing unverified is written.
9. **The take-outs,** each alone, in a copy of the tree or with nothing else running, restored after: the face test put back to the plane test; the refusal taken out; each exemption taken out. For each: which test is red, with its panic line; restored, green. Say plainly which take-out no test catches.
10. **Nothing else moves.** The engine's `shell_flat` and `shell_far`; the model's `shell_mitres`, `shell_documents`, `shell_walls`, `chamfer_runs` and `every_tracked_part_round_trips`; `tools/gate/volumes.sh`; the demos that use a Shell (`v0.4`, `v0.6`, `v0.9`, `v0.14`, `v0.16`, `v0.21`, `v0.23`, `v0.26`, `v0.27`, `v0.28`) with `tools/gate/demos.sh`. The engine's whole crate is the engineer's (554 passed) and the node's.
11. **Cost.** Twenty Shells from triangles, on both trees, in CPU time and not on the clock: the cutter's new test against the old.
12. **For the changelog.** The engineer's three examples (its report, section 8), built by you: the 1 mm Shell that now reads 16307.988 mm³ and 32895.982 mm²; the 2.5 mm Shell that wrote 37973.150 mm³ where the body is 37977.170 and is now refused; the three wedge Shells that were right and are refused.

## Rules

- Every cargo command with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time, in the foreground. A program you write to measure keeps to four threads; every loop has a bound.
- An exact build is asked with `MeshEngine::build_within` and 120 s of CPU.
- The count before any run of the app's tests, read in a call of its own:

```sh
ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'
```

  Start one only on a count of 0 or 1; otherwise wait and count again, and go on with the items that need no such run meanwhile.
- The app is started only hidden: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, and `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of your own. It is stopped with the remote client's `quit`, never with a signal: no `kill` and no `pkill` in any form, and no window script under `timeout`. The program has no `--help`: started with it, with an unknown flag or with nothing, it opens a real window on the owner's screen. Never press Open, Import STEP, Save As, Export STL or Export STEP, and never Save a document that has no path: they open the system's dialog on the owner's screen.
- A test or a probe takes its temporary folder from `TempPlace`, never from `/tmp`.
- `patch` is an alias that fetches from the network in this shell: use `git apply`. Use `/usr/bin/grep`, `/bin/cp`, `/bin/rm`, `/bin/mv` and `/usr/bin/diff` by their full paths. No web request of any kind.
- Touch no process you did not start. The owner may have windows of the same program open.
- A probe that must be compiled inside a crate may be an untracked file in a worktree; remove it at the end. Leave both worktrees clean at their heads.

## The report

`report.md` in your folder, written as you go, and your last message the same text. The verdict first. Then each finding with the recipe that shows it, what both trees show and the figure by hand. Then items 1 to 12 in order with their counts, each take-out with its panic line, every run with its start from `date`, exit, counts and seconds, every window with how it was ended, the probes you did not run and why, and that both worktrees are clean at their heads and nothing of yours is running.
