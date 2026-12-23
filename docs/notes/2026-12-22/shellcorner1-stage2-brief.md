# `shellcorner1`, stage 2: a Shell's inside corner between two flat faces is sharp, whatever other faces the part has. The brief (a fresh Opus engineer), 2026-12-22 (decisions N-660, N-670, N-702, N-704, N-085, N-103)

You build one change in the facade's Shell, with the table that holds it. You did not write the measurement it rests on; read that first: `notes/shellcorner1-stage1-report-codex.md`, with its tables and its hand-figure program in `notes/shellcorner1-stage1-evidence/`.

## What it is

A Shell's cavity is the part's faces moved inward by the wall. At an inside corner of the part (a re-entrant edge: the corner of an L), two moved faces meet. On `main` that corner is sharp when every face of the part is flat, and rounded, a cylinder with the wall as its radius, as soon as the part has one curved face anywhere. An L with a Hole far from its corner and a 2 mm wall, open at the top, is built as 5019.911 mm³, with the corner rounded; with the corner sharp, as the same L without the Hole has it, it would be 5026.779. The corner changes shape because of a Hole that is nowhere near it.

The seam is one function in `vendor/csg_brep_model/src/ops.rs`: `needs_planar_mitres` answers for the whole body, and `ops::shell` asks the kernel's offset to meet the moved planes at a re-entrant edge (`extend_convex_edges: true`) only when every face is planar. With any curved face it takes the rolling offset.

The measurement, on 528 Shell inputs with the mitre forced whatever the faces: on an L, a U, a T, a stepped block and a cross with a Hole far off, near, or with a Fillet on an outer edge, every Shell that is exact today stays exact and becomes sharp, and every accepted volume is the sharp hand figure to 0.001 mm³. The forced mitre loses 62 exact builds, all on a neck that the walls close or on a rounded end, and it changes a boss's root and a pair of cylinders, where tests pin the rolled figure and one saved face lost its name.

## Ruled (N-702)

1. **The law.** An inside corner between two flat faces is sharp, whatever other faces the part has. (The owner has been told and can overrule.)
2. **Which stock.** The whole-body test is replaced by a scan of the stock's edges:
   - every face flat and one re-entrant edge that is not smooth: the mitred offset alone, as on `main`. Nothing changes for flat stock.
   - a curved face somewhere, at least one re-entrant edge that is not smooth, and every such edge between two flat faces: **the mitred offset first.** If it gives a body that passes every check `ops::shell` makes today, that body is the answer.
   - anything else (a re-entrant edge with a curved face beside it: a boss's root, two cylinders that meet; or no re-entrant edge at all): the rolling offset, as on `main`.
3. **Nothing `main` builds exact is lost.** In the second case, where the mitred offset is refused or its body fails a check, the rolling offset is asked exactly as `main` asks it, and its answer is the answer: the body `main` builds, or `main`'s refusal in `main`'s words. No new sentence is said to a person.
4. **Not in this stage,** and listed as still open in the changelog by me: the closed neck on the mitred route (a kernel repair of its own); a rounded end where the mitred body fails its check; a boss's root and two cylinders that meet; a part that has a flat inside corner and a boss's root both (it stays rolled at both, as on `main`); the corner of an approximate Shell built from triangles on a stock with a curved face. Change nothing for these, and say in the report what each does on your head.
5. **Saved files.** There is no switch in the file. A Shell saved by an earlier version is built by this rule when it is opened. A later row that stands on a moved face beside the corner, or on the floor, must still find its face. A row that stood on the rounded strip itself has no face left: it fails by name, in `main`'s words for a face that is gone. Measure both (item 4 below).

## Asked

1. **Before: the table on `main`.** A test of real documents in the model's crate (`crates/model/tests/`, a new binary), generated from lists: the stocks (an L, a U, a T, a stepped block, a cross, the two chambers with their neck), the curved feature (none; a Hole far from the corner; a Hole within 0.6 and within 1.6 walls of it; a Fillet on an outer edge; a rounded end), the wall (0.5, 1, 2 and one near the limit), the faces open (none, one, two). For each row, with `MeshEngine::build_within` and 120 s of CPU: exact or not, the volume, and which hand figure it is (sharp, rolled, neither). The hand figures are computed in the test from the stock's outline, by the method of the measurement's `hand.py` (read it; write your own). Record `main`'s table as a file.
2. **The change,** in the facade, as commits of their own that touch nothing outside `vendor/csg_brep_model` (the architect reads every line of them): the scan and the two attempts of "Ruled" 2 and 3. Whatever the mitred attempt leaves behind when it fails must not reach the rolling attempt: say how you know. The kernel under `vendor/csg_brep` is not changed; if you find you need it, stop that line of work and report why.
3. **After: the same table on your head.** Three counts against `main`'s table:
   - exact on `main` and not exact on your head: **none**;
   - the rolled figure on `main` and the sharp figure on your head, exact on both: these are what the stage is for. By the measurement, every L, U, T, stepped block and cross with a Hole or an outer Fillet at walls of 0.5, 1 and 2 is exact with the sharp figure on your head, whether `main` built it exact or not;
   - still the rolled figure on your head: each named with why (the neck, a rounded end).
   The test asserts all three, row by row, so that a row that goes back to rolled, or loses its exact body, is red. Not exact on `main` and exact on your head is counted and listed too.
4. **Saved files, measured.** Build on `main` and save (as `.solid.unchecked` in your folder): the L with a far Hole and a 2 mm Shell, with a later row on each kind of cavity face: a sketch and a Hole on the floor, a sketch on each moved face beside the corner, a Fillet on the cavity's edge beside the corner, and a sketch on the rounded strip. Open each on your head: which rows are at hand, where, and which fail with which words. Then Undo and Redo of an edit of the wall across the change of corner (2 to 2.5 and back), and a round trip through Save.
5. **The price.** CPU seconds of the Shell on `main` and on your head: for rows where the mitred body is taken, and for rows where it is refused and the rolling offset runs second. In CPU time, never on the clock.
6. **Every test that moves.** Run the facade's crate, the engine's whole crate and the model's Shell binaries. A test that pins a rolled figure on a stock that is now sharp is changed to the sharp hand figure, each named in the report with both figures and how the new one is got. A test that goes red for any other reason is a finding about your change, not a figure to move. The measurement's list (its section 5) is where to look first; by the rule above the drilled neck (4296.002), the boss's root and the tracked parts should not move at all: say whether they did.
7. **The take-outs.** Each alone, red with its panic line, restored, green: the scan answers "rolling" for every stock with a curved face (the after-table is red); the second attempt is taken out (the rows that the mitred offset refuses are red); the mitred attempt is taken for flat stock's second attempt too (the flat neck's row is red).
8. **Windows.** On `main` and on your head, hidden: the L with a far Hole, a Shell of 2 mm open at the top made by clicking; what Properties shows for the volume on each (by the measurement's hand figures 5019.911 rounded and 5026.779 sharp; check both yourself first), a frame of the cavity's corner from each, and the saved file of each.

## Where you work

- Your worktree: the path given above this brief, on a new branch `shellcorner2` cut from `d15961ed`. That commit is today's `main` with one reviewed change that is in its whole run and not yet merged: `shellnet1`, the Shell check's proof that a stored net keeps its direction over a whole face (`vendor/csg_brep_model/src/ops/shell_check.rs` and two new files beside it). Your tables need that check, so you stand on it (N-704). **Where this brief says `main`, read `d15961ed`.** The measurement's branch `shellcorner1` holds trial commits and nothing merges from it; read it, take nothing from it by merge.
- The tree to compare with: the second path given above, detached at `d15961ed`, built. Build and run probes there; commit nothing there and leave it clean.
- Small commits, each of one thing; the facade's change apart from the tests. No history is rewritten. Nothing is merged or pushed.

## Runs

The rules of `notes/common-rules.md` hold. Each cargo command with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time, in the foreground. A program you write keeps to four threads and every loop in it has a bound.

On your last head: the facade's crate (`cargo test --release --offline -p makepad-csg-brep-model`; one of its tests waits out a deadline by design and looks idle for a while; about 45 minutes); the engine's whole crate; the model's new binary, `shell_documents`, `shell_walls`, `chamfer_runs` and `every_tracked_part_round_trips`; `tools/gate/volumes.sh`; the app's `mass_properties::` and `export::` and the 25 filters of `notes/app-source-guards.txt`. The app's `mass_properties::` and `export::` are run once early too, as soon as the change builds: they hold Shell figures and sentences that the engine's tests do not.

The count before any run of the app's tests, read in a call of its own:

```sh
ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'
```

Start one only on a count of 0 or 1; otherwise wait and count again.

The app is started only hidden: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, and `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of your own. It is stopped with the remote client's `quit`, never with a signal: no `kill` and no `pkill` in any form. `solid --help`, `solid` alone and any unknown flag open a window on the owner's screen: never run them. Never press Open, Import STEP, Save As, Export STL or Export STEP, and never Save a document without a path. `patch` is an alias that fetches from the network in this shell: use `git apply`. A test takes its folder from `TempPlace`.

## The hand-back

Your last message is the report, whole: it is the only copy. First, in a paragraph: what changed, and the three counts of item 3. Then items 1 to 8 with their tables (as files in your folder, named in the report), the facade's commits by id, each test moved with both figures, each take-out with its panic line, every run with its start from `date`, exit, counts and seconds, every window with how it was ended, what you did not run and why, `git log --oneline d15961ed..HEAD`, `git status --short` of both worktrees, and that nothing of yours is still running.
