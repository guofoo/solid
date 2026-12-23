# `mitrefall1`, stage 1: where the cavity from planes gives a stepped part back to the old erosion. A measurement, and the message to the engineer of `ribdraft1` (Codex, by a resume), 2026-12-22 (decisions N-691, N-109, N-543, N-698)

Your `ribdraft1` is on `main` (`da7092df`), merged on the node's green whole run of its batch. The changelog has it as repaired: the drafted block with a Rib reads 8007.189 mm³ and 32168.791 mm².

Its review (`notes/review-dk-ribdraft1-report.md`, with the reviewer's documents and probes in `notes/review-dk-ribdraft1-evidence/`) confirmed the repair and found eight cases, F1 to F8, where `mitres::cutter` declines and `wall_layers` gives the part back to the old erosion. Each is the same on the tree before your change, to the last bit, so none held your merge (N-691, item c). They are yours now, as `mitrefall1`.

They are of two kinds:

- **The cutter declines where nothing vanishes** (F1: two ordinary steps whose sides' planes cross; F2: two equal steps with one top open). The reviewer's reading: a corner is tested against a face's whole plane and not against the face.
- **The erosion is wrong, or refuses, where the cutter is right to decline** (F3 to F6: a step that fills while another stays hollow, a neck that closes, a bevel that vanishes; F7: a wall within 1e-8 mm of the wall at which a bevel ends; F8: four planes at one corner). The figures are off by 1.4 to 15 mm³ in 16,000 to 47,000, written to 0.001 with no word, or the Shell is refused though the walls fit.

The law the fall-back lacks (N-691, item d): **what the erosion builds on a part of this class is refused, or carries a doubt that holds its miss; it is never written to a thousandth.** And where the cavity can be built from the planes, it is.

## This stage measures. Nothing is merged from it

Trials are commits of their own on your branch, each named a trial in its message; I rule on the table and stage 2 builds what is ruled. There is no stop on what you find: a fault outside this class is measured, written down and handed back with the rest.

## Asked

1. **The eight, replayed.** Each of F1 to F8 from the reviewer's documents: the route taken, why the cutter declined (the line), the volume and area written, the figures by hand from the planes alone, the miss against the written step.
2. **The class as a table, generated from lists.** Stocks with flat faces and at least one leaning face (a Draft of 2°, 5°, 15° and 30°, inward and outward; a leaning Loft; a wedge), with one to four steps on top or in a pocket (Rib, boss, pocket; equal and unequal heights; tops open and closed; steps apart, touching, and flush with a leaning wall), walls from 0.05 mm up to and past the wall at which each step fills, both sides of every such wall. For each row: cutter or erosion; if declined, by which test; exact or from triangles; the figures written and by hand; inside the written step or not; refused with which sentence. The counts by route and by reason for declining, and every row outside its step listed.
3. **Trial A: the cutter's own test.** Hold a corner against the face and not its whole plane (or what you find the right test to be). How many rows go from erosion to the cutter, how many of those are right, and whether any row that was right is now wrong.
4. **Trial B and trial C: the fall-back's law.** B: the erosion's result on a part of this class is refused where the cutter declined for a reason that makes the erosion unsound (say which reasons those are, and prove it on the table). C: the erosion's result carries a doubt that holds its miss (say what bounds the miss, from the geometry and not from the table). For each trial: rows inside their step, outside, refused; which good Shells are lost.
5. **Nothing that is right moves.** Under each trial: every tracked part with a Shell (109) scanned; the engine's `shell_flat` readings and the model's `shell_documents`, `shell_walls` and `chamfer_runs` as paired builds against `main`: every figure, step, route or refusal that changes is listed with its value before, after and by hand.
6. **F7 and F8**, each: which of the trials covers it, or what else it needs.
7. **Your recommendation**, with its cost in rows and in good Shells lost.

## Where you work

- Your worktree as before. I have put it on a new branch, `mitrefall1`, at `main` (`da7092df`), clean. `ribdraft1` stays where it was (`c981bf7a`).
- One branch in review changes neighbouring code and is not on `main`: `shellcover1` (in `crates/engine/src/shell.rs` it changes `exact_shell` and `Construction`, not `wall_layers`; it adds `shell/aperture.rs`, which refuses a Shell whose picked face stays covered). Do not merge it. If a row of yours depends on it, say so.
- Nothing under `vendor/` changes in this stage. If the measurement shows the cause is below the engine, say where and with what evidence (N-109): that is ruled before anything is changed there.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in the environment of every cargo command, one at a time, in the foreground. On `main`'s tree first, to have your base: the engine's `shell_flat` and `shell_far` tests and the model's `shell_documents`. Under each trial: the same, and the scan of the tracked Shells. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. A program of yours keeps to four threads, and a probe of yours is bounded: every loop has a bound on its turns, more than an hour of CPU is cut, and its table is handed back with the rows not measured named. The app is not built, started or tested. A saved document is named `.solid.unchecked`.

## The report

`report-m1.md` in your folder, and your last message the same text. First, in a paragraph: what each kind of case is, what each trial does to the table, and what you recommend. Then items 1 to 7 with their tables (as files in your folder, named in the report), every run with its start from `date`, exit, counts and seconds, what you did not run and why, `git log --oneline --first-parent da7092df..HEAD`, `git status --short`, and that nothing of yours is still running.
