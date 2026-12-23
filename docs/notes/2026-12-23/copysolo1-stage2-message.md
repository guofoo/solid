# `copysolo1`, stage 2: law S made, with the replay rule. To the same engineer (agy), 2026-12-23 (decisions N-726 and N-735)

Your report of stage 1 is saved as `docs/notes/2026-12-23/copysolo1-stage1-report-agy.md` on `main`, with your probes and tables beside it. Decision N-735 is my reading of it: read that row first, in the decisions file of your notes folder.

## Ruled

**Law S is the law**, with one rule added. Neither of your two recommendations is taken as written.

1. A pick on a face of a repeat's instance is measured on **that instance alone**: the recipe as it stands at the reader, every repeat on the pick's path reduced to the picked instance. (As you built it.)
2. **Every later step is replayed there as it was placed on the whole body.** (New.)
   - A step that is a placed tool (a Cut, an added Extrude, a drill) takes or adds what it meets. Meeting nothing is not a failure. The checks that a tool stands on material are the whole body's, where they were already made; the tool used on the instance alone is the tool as made on the whole body.
   - A step that names edges or faces (a Fillet, a Chamfer, a Shell's openings, a Draft's faces) works on those the instance alone has. The ones it does not have are the join's or another copy's, and are left out; a step with none left is left out.
   - This is one rule over the recipe's own list of step kinds (`Solid`'s variants, matched with no wildcard, as your `reduce_to_instance` already does). It is not a list of cases: nothing asks which operation cut a boundary, and nothing asks where a feature sits.
3. The feature is placed where that measure puts it, on the body as built. If that place is not on the named face as built, the pick fails in `main`'s words. (As you built it.)
4. If the instance alone still cannot be built, the pick fails in `main`'s words, and the cell is listed. `main`'s measure is never taken in its place: it may be the silent move.
5. **What a person is shown before a feature is made is the place that is built.** (New; your item 4.5.) One law when the feature is made and after every edit.

Why not your recommendation 2 (leave out a feature whose entry, edge or opening lies outside the instance's bounding box): it asks where a feature sits, which is a list by another name, and it is wrong for a drill entered on copy 1 that runs on into copy 2: its entry is outside copy 2's box and it still cuts copy 2. Rule 2 has no such case: the tool is applied and takes what it meets.

Why not your recommendation 1 (narrow the trigger by what the face's neighbours are): the trigger decides cost, not right and wrong. With rule 2 a wide trigger loses nothing: your three losses from `main` (`4.1c`, `4.1k`, `4.1g`) each come from a later step that could not be replayed, and each must come at hand through rule 2. The trigger may be as wide as "another instance meets the picked instance". If you narrow it for CPU, the tables must show that no face another instance changed is left out of it.

## Asked, in this order

0. **Join `main`.** Merge `main` as your worktree's git has it into `copysolo1` (`git merge main`). It holds law M and the sharp Shell corner since your base. A conflict with substance is yours to resolve; say what it was.
1. **Rule 2 in the recipe of the instance alone**, thin. Name in the report how the tool of the whole body reaches the instance's recipe (a drill's cutter is made from the body it stands on, in `exact/drill.rs`), and what you did where the engine cannot have it.
2. **The class as a table that is a test** (in `crates/model/tests/copy_frames/`), generated from the lists that define the class and not written by hand:
   - the repeats: every repeat the model can make (Linear and Circular Pattern, Mirror kept and not, a feature's repeat and a body's, and a repeat of a repeat);
   - the readers of a face pick: every one the engine has (your section 1 names them: Centre, Offset, two edges, the Radial Hole, Sketch on Face, Reference Plane);
   - the later step: every kind of feature the model can put after a repeat, from the model's own list of feature kinds;
   - where the later step sits: on the picked copy, on another copy, on the join, through both;
   - the states: made apart, edited to join, undo, redo, reopened from a saved file.
   Each cell is a real document made with the model's commands. It asserts the place of what was built against a hand place carried with the picked copy, or `main`'s words where the place is covered. A cell that cannot be made says why in the table. Keep the ordinary run of this table under 120 s of CPU; the whole of it may be a test marked `#[ignore]` that the reviewer and the release check run.
   It must hold your own cases of stage 1: `two_copies_seq_holes_c1_then_c2` in both orders, `4.1c`, `4.1k`, `4.1g`, the six rows of `S2_fillet_after_pattern_centre_copy2` and `S2_chamfer_after_pattern_centre_copy2`, `P4` and `P5`, and one more: a drill entered on copy 1 that runs through copy 2, with a later pick on a face of copy 2 that the drill cuts.
3. **The reviewers' corpus stays as tests** (N-029): review DR's and review DN's cells in the form you ran them, and the branch `mirrorfuse1`'s `class.rs` (`git show 93ae37ab:crates/model/tests/copy_frames/class.rs`) where law S holds its cells. The table of 10,560 cells may be the `#[ignore]` test.
4. **Take-outs** (N-103), each alone, one panic line each, restored, green: the measure on the instance alone; rule 2's first half (a tool that meets nothing); rule 2's second half (an edge the instance does not have); the check of rule 3 on the body as built.
5. **The window** (rule 5). `HolePlacement::new` and `cylinder_hole_guide` read the mesh as built (`app/src/finish/hole_position.rs`, `app/src/finish/radial_hole.rs`, `app/src/finish/edge_hole.rs`, `app/src/fields.rs`). Where another instance meets the picked face, what the person is shown before the feature is made (the marker, the figures in the fields, the guide's span) must be what law S builds. Through the engine's interface only (no kernel type in `app`), and the UI thread does not build: a body is built on the worker. Choose the thinnest way and say what it costs. A test in the app holds your `4.5c`: the place shown equals the place built. **If the time does not reach this item, hand back without it and say so in the first lines: the branch does not merge until it is in.**
6. **The tables again**, on `main` (as merged into your branch), round 6 (`93ae37ab`), your trial S (`64f49ef4`) and stage 2: the same columns as stage 1. Every cell that differs between trial S and stage 2 is listed. Required: no cell at hand on `main` and not on stage 2; no cell silently elsewhere on a pick made on separate faces; on picks made on faces already joined, `main`'s place to the bit (what such a pick means is another question, `barejoin1`, and not this branch's).
7. **The cost and what else moves**, as in stage 1: the corpus's CPU on `main` and on stage 2, the five large parts under both allowances, the bodies built alone; every tracked part's roots the same to the bit; `tools/gate/volumes.sh`.
8. **Words for the changelog**: what law S does for a person, in two or three sentences with one figure by hand, and what it does not reach. The three limits that `main` shares fail in `main`'s words and are queued apart: sixteen or more copies merged into one face (`vendor/csg_brep_model/src/names.rs:41`, six samples), drill floors that `parallel::cut` merges, and a pick on a face that a later feature makes on a copy. Do not repair them here, and change nothing under `vendor/`.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time, in the foreground. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. Every probe has a bound on every loop and a CPU limit, and keeps to four threads.

- The engine's whole crate.
- The model: every test binary you touched, whole; `copy_frames`, `copykept`, `removealone1`, `every_tracked_part_round_trips`. The model's whole crate is left to the node's run.
- The app, because the branch changes where the engine puts a feature (N-635) and item 5 changes `app/`: `mass_properties::`, the test of item 5, and the filters of the guard list in your notes folder (`app-source-guards.txt`). Before each run of the app's tests, in a step of its own: `ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`. With two there, count again two minutes later; never start a third.
- No window is needed. If you start the application at all: hidden (`MAKEPAD_HIDE_WINDOWS=1`), with `--remote`, a file path and private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`, ended with the remote client's `quit`, never a kill. The binary has no `--help`: `solid --help`, `solid` alone or an unknown flag opens a real window on the owner's screen.

Four hours. What the time does not reach is listed as not run.

## The report

`report2.md` in your folder, written as you go. First line: whether law S with rule 2 holds on the tables, yes or no, and whether item 5 is in. Then items 0 to 8 in order, each table as a file in your folder and named; every run with its start from `date`, the count before a run of the app's tests, exit, counts and seconds; what you did not run and why; the list of files changed over `main`, with the guards for those under `crates/engine/tests`, `crates/model/tests` and `app/` (N-551); the branch's head; `git status --short`; and that nothing of yours is still running.
