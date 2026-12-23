# Review DV: `shellflush2` (`e0df02a8`) on today's `main`: the kernel closes the loops of a mitred inward offset before its merge. The brief (Opus), 2026-12-22 (decisions N-717, N-721, N-085, N-101, N-103, N-701)

You review code you did not write. You change no product code and commit nothing: you write probes, tables and a report. Your first line is the verdict, "Clean" or "Not clean". A review is clean when it confirms no loss of work and no wrong part or number. A fault that `main` has too, the same, is listed apart and is not a finding against this branch.

Two hours. Do the items in their order; what the time does not reach is listed at the end as not run.

## What it is

A Shell of a part with flat faces is built exactly by moving every face inward and joining the moved faces at sharp corners (the mitred route). A measurement found a fault in the kernel there (`notes/shellflush1-stage1-report-codex.md`): at a corner where four faces meet and the neighbours change (a step that ends at a sloping wall is enough), the moved faces meet in two points joined by a short new edge; the kernel kept one point, and wrote a body whose volume and triangles were both wrong while every check passed. The smallest part: a 160 × 140 × 40 block with one side receding 10 mm at the top and half the deck raised 12 mm, Shell 0.05 open at the bottom, read 2506.013 mm³ for 2500.657897.

The repair (`notes/shellflush2-report-codex.md`) is four commits:

- **the kernel** (`vendor/csg_brep`): a switch `offset_close_inset_loop_gaps` in `UpstreamFixes` (`kernel.rs`), off by default and on in `all()`, which the facade uses; under it `do_extended_offset` (`offset/offset_executive/p2.rs`) calls the kernel's existing `close_loop_gaps` (`step_gaps.rs`) for an inward solid offset with extended convex edges, before the merge. A kernel test of its own (`offset_executive/inset_mitre.rs`).
- **the model's tests** (`crates/model/tests/shell_flush/`): 70 document builds against plane integrals computed in the test.

The architect has read the kernel's commits line by line and checked the kernel test's hand volume (decision N-721). That reading is not yours to repeat; what a reading cannot show is: what else the new call changes.

## Two trees

- **The trial:** `/Users/edwardtan/git/solid-new/.worktrees/new/frameM`, detached at `69a2405d` (today's `main` with the branch's head; its code is the branch's).
- **`main`:** `/Users/edwardtan/git/solid-new/.worktrees/new/runE`, detached at today's `main`.

Both are left as you found them: detached, clean. Your folder is `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dv/`; the brief's `notes/…` are under it. The engineer's folder, read only: `/private/tmp/claude-501/s/283008210176/scratchpad/codex/shellflush1/` (its stage 2 tables are in `stage2/`).

## Asked, in this order

1. **The app's modules first.** The engineer's sandbox could not run them. On the trial: the app's `mass_properties::` and `export::` with every filter of `notes/app-source-guards.txt`. A red test is reported at once in the report's first lines, with its panic line, and the review goes on.
2. **The fault, by your own arithmetic.** The smallest part on both trees: the written volume and area against plane integrals of your own, and the two points of the corner among the body's vertices. Then twenty rows of the engineer's 70, chosen across its two sets, the same way. Read no file of `crates/model/tests/shell_flush/` for the figures.
3. **Corners of other kinds, one step to the side.** Parts a person makes, each at walls of 0.05, 1 and one near the largest that builds, on both trees, against your own integrals:
   - a step ending at two sloping walls; a step whose riser slopes too; an outward slope;
   - a boss, a rib, a pocket and a Cut ending flush with a sloping wall;
   - two steps of different heights at one corner (five faces);
   - a Chamfer or a Fillet along the edge at the corner;
   - a Mirror and a Pattern of the step; a Loft with a step; a Draft;
   - openings other than the bottom: the top, two faces, a sloping face;
   - a through Hole beside the corner; a cylinder standing on the step;
   - the smallest part 1 km from the origin, a thousand times smaller, and a thousand times larger.

   For each: exact within its step, exact outside it, from triangles within or outside, refused. **A figure outside its step on the trial is a finding, whatever `main` does. A part `main` builds within its step that the trial refuses, or sends to triangles, is a finding.**
4. **What else the new call reaches.** `close_loop_gaps` can refuse (a gap it cannot close, a segment off the surface, more than 64 passes, an edge that vanishes). Every Shell among the tracked parts and the demos' parts, and your parts of item 3: does any build that is exact on `main` end otherwise on the trial, and why. Say which calls of the kernel can reach the new branch, by your own search.
5. **The condition's three parts.** The switch off; then, each alone, the inward test, the extended-edges test and the operation test taken out of the condition: what goes red (the kernel's test, the model's `shell_flush`, the kernel's own suite, the volumes), with the panic line. A part of the condition that no test holds is said so. Each restored, green.
6. **Nothing else moves.** On the trial: the model's `shell_flush`, `shell_documents`, `shell_walls`, `chamfer_runs` and `every_tracked_part_round_trips`; the engine's `shell::` unit tests, `shell_flat` and `shell_far`; `tools/gate/volumes.sh`; the kernel's own suite (`cargo test --release --offline --manifest-path vendor/csg_brep/Cargo.toml`). The facade's crate takes 45 minutes and runs on another machine: leave it.
7. **The price.** CPU time of twenty flat-stock Shells, five builds each, on both trees, single-threaded.
8. **In the window.** The smallest part in a hidden window on `main` and on the trial: what Properties reads. The file saved by `main` opened on the trial and saved again: the new figure, and no byte of the file changed. Undo and Redo of the wall's thickness.
9. **The record.** The doc comment of `close_loop_gaps` still says it runs for local operations only. What else in the kernel's own record is stale after the change (the module's header, the field's comment, the kernel's notes on its repairs), by file and line.
10. **The changelog's two sentences** (the report's item 8): each true by a document of yours, or corrected. And what it leaves open (a slope of 0.01 from triangles, 0.05 refused, the whole Draft, curved trims): what each writes, and that it is within its step or says so.

## Runs

The rules of `notes/common-rules.md` hold. Each cargo command with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time, in the foreground. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. A program you write keeps to four threads, every loop in it has a bound and it has a CPU limit.

The count before any run of the app's tests, read in a call of its own:

```sh
ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'
```

Start one only on a count of 0 or 1; otherwise wait and count again.

The app is started only hidden: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, and `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of your own. It is stopped with the remote client's `quit`, never with a signal: no `kill` and no `pkill` in any form. `solid --help`, `solid` alone and any unknown flag open a window on the owner's screen: never run them. Never press Open, Import STEP, Save As, Export STL or Export STEP, and never Save a document without a path. `patch` is an alias that fetches from the network in this shell: use `git apply`. A test takes its folder from `TempPlace`. A saved document is named `.solid.unchecked`.

Not owed: the engine's and the model's whole crates, the facade's crate, the app's whole crate and the demos. They run on another machine.

## The report

Your last message is the report, whole: it is the only copy. The verdict first. Then each finding with the smallest part that shows it, its hand figure and what both trees write. Then items 1 to 10 in order, each take-out with its panic line, every run with its start from `date`, exit, counts and seconds, every window with how it was ended, every probe you did not run and why, `git status --short` of both worktrees, and that nothing of yours is still running.
