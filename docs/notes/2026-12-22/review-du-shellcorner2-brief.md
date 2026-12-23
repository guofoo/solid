# Review DU: `shellcorner2` (`8985c1e0`) on today's `main`: a Shell's inside corner between two flat faces is sharp whatever other faces the part has. The brief (agy), 2026-12-22 (decisions N-660, N-702, N-716, N-101, N-103, N-645)

You review code you did not write. You change no product code and commit nothing: you write probes, tables and a report. Your first line is the verdict, "Clean" or "Not clean". A review is clean when it confirms no loss of work and no wrong part or number. A fault that `main` has too, the same, is listed apart and is not a finding against this branch.

Two hours. Do the items in their order; what the time does not reach is listed at the end as not run.

## What it is

A Shell moves every face inward by the wall. At an inside corner of the stock (an L's corner, a pocket's) the moved faces can meet in a sharp corner (the mitred offset: more material, the wall is thicker in the corner) or in a strip of the wall's radius (the rolling offset). The law is that the corner between two flat faces is sharp (decision N-660 b). On `main` it is sharp only on a part whose faces are all flat: one Hole anywhere on an L makes the corner rolled, and an L of 40 × 40 × 10 with a far Hole and a 2 mm Shell reads 5019.911 mm³ where the sharp body is 5026.779.

What the branch is held to (decision N-702 b):

1. In the facade's `ops::shell` a scan of the stock's edges takes the place of the test of the whole body. **Flat stock:** the mitred offset alone, as on `main`, to the bit. **A curved face somewhere, and every re-entrant edge that is not smooth lies between two flat faces:** the mitred offset first, and its body is the answer if it passes every check a Shell makes. **Anything else:** the rolling offset, as on `main`.
2. **Where the mitred attempt is refused or fails a check, the rolling offset is asked as `main` asks it, and its answer is the answer, body or refusal, in `main`'s words.** So nothing that `main` builds exact is lost and no new sentence is said. The price is a second offset on those rows.
3. **No switch in the file.** A Shell saved earlier is built by the rule when it is opened. A later row on a moved face or on the floor still finds its face.

**What was accepted when it was ruled, and is no finding:** a later row that stood on the rounded strip itself fails by name, in `main`'s words for a face that is gone. What stays rolled: a neck that the walls close, a rounded end, a boss's root, two cylinders that meet, and so every corner of a part that has one of these (the mitre is asked of the whole offset, not of an edge); the corner of an approximate Shell from triangles on curved stock. **Anything exact on `main` and not exact on the trial, any figure outside its step, and any other row of a saved file that is lost or lands elsewhere without a word is what this review is for.**

The change is one function's worth in `vendor/csg_brep_model/src/ops.rs` (`shell_route`, `twin_kernel`, `shell` and `shell_offset`, with a test module `shell_route_tests`) and a table in the model's tests (`crates/model/tests/shell_corners.rs` with `shell_corners/main.tsv`, 432 rows). The kernel is not touched. The mitred attempt runs on a kernel of its own (`twin_kernel`) and a copy of its own, so that a refused attempt leaves nothing behind; the architect has read that commit and asks you to try it (items 4 and 7).

The engineer's report (`notes/shellcorner1-stage2-report-opus.md`, with its tables in `notes/shellcorner1-stage2-evidence/`): of 432 rows none is exact on `main` and not on the head, 256 turn from rolled to sharp, 54 stay rolled and equal `main`, 26 that `main` did not build exact are exact and sharp.

## Where things are

Your worktree is the trial: today's `main` with the branch (three files over `main`). The second worktree is `main`'s code. Both are named in the header above this brief, with your folder and its `notes/`.

## Asked, in this order

1. **The app's modules.** What is already run on this tree is in the header. A red test of any run of yours is written into your report file at once, with its panic line, before you go on.
2. **The table, by your own arithmetic.** Thirty rows of the engineer's table of your choosing, across its six stocks, its features, walls and openings: the sharp body and the rolled body by hand from a program of your own that reads no file of the branch's test, against what the trial writes and what `main` writes. Every figure each tree writes is within its step of the body it built.
3. **Stocks of your own.** Not the engineer's six. Each on both trees, against the body by hand:
   - inside corners at 60°, 120° and 135°, and one beside a drafted wall;
   - a pocket with four inside corners in a plate with rounded outer corners; a stepped block with corners at two heights and a Hole; an outline with an arc away from the corner;
   - the curved face near the corner: a through Hole whose wall stands 0.1, 0.5 and 1 wall from where the mitre's corner comes; a Hole that cuts the corner's edge; a Fillet on an outer edge that ends on a face of the corner; a Chamfer there;
   - what the rule keeps rolled: a blind Hole, a counterbore, a boss, a slot with round ends (say that each is `main`'s figure to the last digit);
   - walls of 0.1 mm, just under and just over the step beside the corner, and just under the wall that closes the part;
   - openings: none, a face of the corner, both faces of the corner, the floor, two and three at once.

   Count: sharp and right; rolled and equal to `main`; **exact on `main` and not on the trial** (each named); **a figure outside its step** (each named); a sharp body that passed the checks and is not the body by hand (each named).
4. **The fall-back is `main`'s, to the bit.** Where the mitred attempt is refused (the engineer's `price-joined.tsv` names 74 such rows): ten of them and ten of your own. The raw volume, the area, the count of faces and the sentence are `main`'s. Then what follows such a Shell in the same document: a Fillet, a Hole, a Linear Pattern and a second body, every figure down the tree equal to `main`'s to the last digit. The same document built twice in one session, and after Undo and Redo, gives the same.
5. **The sharp body in later features.** On five sharp Shells of your own: a Fillet on the cavity's new sharp edge, a Hole through the corner, a Chamfer on the rim, a Mirror, a Linear Pattern and a Union with a second body, each against the body by hand; saved and reopened; Undo and Redo across the Shell.
6. **Saved files, made as a person makes them.** In a hidden window of `main`, by clicking: the L with a far Hole and a 2 mm Shell, then a sketch and a Hole on the cavity's floor, a Fillet on the cavity's edge beside the corner, and whatever the app lets a person put on the rounded strip or its edges. Save. Open each in a hidden window of the trial: what the tree, the status line and Properties say for each row; that the row on the strip fails with a sentence that is true, that picking again repairs it, and that nothing else is lost; that Save then changes nothing but that. The engineer's last row in its section 4 (a Hole given by a point and a direction on the strip builds on the head without a word) was made with the model's interface: **can a person make such a row in `main`'s window by any command** (a Hole, a Hole on a round face over a Plane, a sketch on a Plane and a Cut)? If one can, it is a finding, with its clicks.
7. **The take-outs.** The engineer's three (its section 7), each alone, restored after: which test is red, with its panic line. And one of your own: the twin taken out, so that the mitred attempt runs on the caller's kernel and the rolling offset after it on the same. Which test is red? Say plainly which take-out no test catches.
8. **The tracked parts.** Every tracked `.solid` with a Shell, on both trees with `MeshEngine::build_within` and 120 s of CPU: route, raw and written volume, area, centre, count of faces, sentence. List each that differs, with the body by hand or by a measure of your own that does not read the kernel's answer.
9. **Cost,** in CPU time and not on the clock. The engineer measured 1.41 times on the rows that run both offsets. On three large parts of your own that take the mitred offset first (a plate with twenty pockets and holes; one where the mitred attempt fails late): the CPU on both trees, and whether any build that `main` finishes inside its allowance now runs out. None may.
10. **Nothing else moves.** The engine's `shell_flat` and `shell_far`; the model's `shell_corners`, `shell_documents`, `shell_walls`, `chamfer_runs` and `every_tracked_part_round_trips`; `tools/gate/volumes.sh`; the demos that use a Shell (`v0.4`, `v0.6`, `v0.9`, `v0.14`, `v0.16`, `v0.21`, `v0.23`, `v0.26`, `v0.27`, `v0.28`) with `tools/gate/demos.sh`. The engine's whole crate and the facade's are the engineer's (554 and 97 passed) and the node's.
11. **The window.** The engineer's part again by your own clicking, on both trees: Properties' figures (5026.779 and 5019.911), a frame of the cavity's corner from each. While the Shell is building: does the window show a rolled corner before the sharp one, or the other way about? Say what is seen and for how many frames; whether that is a fault is ruled by the architect.
12. **For the changelog.** Two sentences a person can check: what is now sharp (the L in figures), and what stays rolled.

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
- A probe that must be compiled inside a crate may be an untracked file in a worktree; remove it at the end. A take-out is restored with `git checkout --` and the tree shown clean after it. Leave both worktrees clean at their heads.

## The report

`report.md` in your folder, written as you go, and your last message the same text. The verdict first. Then each finding with the recipe that shows it, what both trees show and the figure by hand. Then items 1 to 12 in order with their counts, each take-out with its panic line, every run with its start from `date`, exit, counts and seconds, every window with how it was ended, the probes you did not run and why, and that both worktrees are clean at their heads and nothing of yours is running.
