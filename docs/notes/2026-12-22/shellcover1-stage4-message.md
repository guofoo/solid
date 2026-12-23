# `shellcover1`, stage 4: review DQ is not clean on one finding. A Shell whose walls do not close is refused as "a picked face is still covered". The message (to the same Codex engineer), 2026-12-22 (decisions N-101, N-103, N-701)

Review DQ read your head `2a7ca175` against its base `f2009a8f` (`notes/review-dq-shellcover1-report.md`, with its probes and logs in `notes/review-dq-shellcover1-evidence/`). Its verdict is "Not clean", on one finding. The rest held, and none of it is asked again: Law 2 from both sides on four stocks of its own, with volumes equal to the hand figures; a corpus of 164 rows of its own with no row that the base builds right lost, one covered Shell of the base's now built open and six of the base's refusals or distortions now built right; the far rows; the limit that moved; the merge; the tests changed to fit; your take-outs, red; the engine's whole crate (555 passed), the model's four, the volumes, the app's guards (138 passed).

## The finding

The app's test `mass_properties::about::wall_sweep` (`app/src/mass_properties/about.rs`, on `main` since before your branch) is red on your head and green on the base. You could not have seen it: the app's tests are not run in your sandbox. My pre-check of the batch that carried your branch went red on the same test, on the same line.

- **The part.** A Loft of three rectangles on `Plane::Xz`: 16 × 8 mm at y 0, 23 × 11.5 at y 20, 30 × 15 at y 40. Its stock is 26 triangles. A Shell with `MeshEngine::mesh_only()`, the opening on the 30 × 15 top (the reviewer gives the pick as point `[3, 40, 2]`, normal `[0, 1, 0]`; `Part::make` in that file is the recipe), walls from 0.2 to 3.1 in steps of 0.1, at scale 1 and 2 (every length times the scale).
- **By hand.** At a wall of 1.1 the mouth is about 27.8 × 12.8 mm, wide open; the body is 2952.106667 mm³ (`flat_shell(1.1, 1.0)` in that file).
- **The base.** Walls 1.1 and 1.6 (times the scale) are refused with "The shell walls do not close. Change the thickness or choose another opening.", from `shell::check_volume`: the triangles built for those two walls do not close. Every other wall builds. The test holds exactly that.
- **Your head.** The same four cells are refused with "A picked face is still covered. Try a thinner wall or choose another opening." The face is not covered, and a thinner wall is not what helps: 1.2 builds.
- **The cause, as the reviewer and I both read it** (neither of us measured it inside the engine): in `crates/engine/src/mesh_engine.rs`, lines 1226 and 1227, `shell::aperture::check` is asked before `shell::check_volume`, whose first question is `closed(shell)`. Triangles that do not close are asked whether the picked face opens, and the answer is taken for a fact about the part.

Nothing is built wrong and nothing that the base builds is lost: the cells are refused on both trees. It is a wrong cause said to the person, and a red test. Both hold the merge.

## The law

**"A picked face is still covered" is said only of a body whose triangles close.** Where the triangles built for a Shell do not close, the refusal is the one `main` gives, in `main`'s words. Law 2 is not weakened by this: every body that closes and leaves a picked face covered is refused as it is on your head now.

## Asked

1. **The cause, measured, before anything is changed.** For walls 1.1 and 1.6 at both scales, on your head: which construction builds the triangles (direct convex, direct cells, difference, sampled), whether they close, and what the aperture check sees on them. If the cause is the order of the two checks, say so with the figures. If it is something else (the direct builders' `covered` flag raised for this stock, for one), say that and repair that: the law above decides, not my reading of two lines.
2. **The repair.** Closedness is asked before the aperture question, wherever the aperture question is asked:
   - `mesh_engine.rs:1226`;
   - `exact/recipe.rs:586`, the kernel's own result: say whether those triangles can fail to close, and what is said if they do;
   - `shell/direct/mod.rs:30`, the builders' `covered` flag: say why it cannot be raised for a body that would not have closed, or guard it.
3. **A test that is red with the repair taken out**, in the engine's or the model's crate, where you can run it: the Loft above at walls 1.1 and 1.6 and both scales says "The shell walls do not close…"; beside it, one body that closes with its pick covered still says "A picked face is still covered…", so that the order cannot be repaired by dropping Law 2. Show the take-out: red, the panic line, restored, green.
4. **One step to the side: every row of your corpora that your head refuses as covered.** For each (the tables of your stages 2 and 3, and DQ's rows where they can be replayed from `notes/review-dq-shellcover1-evidence/`), on the repaired head: did the triangles close? Two counts: refused as covered with closed triangles (Law 2, as before), and refused as covered with triangles that do not close (after the repair: none). And the pairs: a row where the base says "The shell walls do not close…" or any other sentence and your head says "covered", with the body by hand not covered. Each such row is this fault again; list what is left.
5. **Not asked.** That walls 1.1 and 1.6 build on the triangle route. `main` refuses them too, and it is another piece of work.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in the environment of every cargo command, one at a time, in the foreground: the engine's whole crate; the model's `shell_documents`, `shell_walls`, `chamfer_runs` and `every_tracked_part_round_trips`; `tools/gate/volumes.sh`. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. A program you write keeps to four threads and every loop in it has a bound.

Do not run the app's tests and start no window: your sandbox cannot count the runs of the app's tests on the machine. `mass_properties::` and `export::` are run on your new head by the reviewer of this repair, and `wall_sweep` first.

Nothing under `vendor/` and nothing under `app/` is changed. `patch` is an alias that fetches from the network in this shell: use `git apply`.

## The hand-back

Commits on `shellcover1`, on top of `2a7ca175`. The report is `report4.md` in your folder, and your last message is the same text: what item 1 measured; the repair, file by file; the test with its take-out; the two counts of item 4 and what is left; every run with its start from `date`, exit, counts and seconds; the files changed; `git status --short`; and that nothing of yours is still running.
