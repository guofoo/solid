# `copysolo1`, stage 1: where a pick on a repeat's copy puts its feature, read on that copy built alone. A measurement with one trial. The brief (Codex, fresh), 2026-12-23 (decisions N-542, N-615, N-712, N-726, N-103, N-543)

You are a fresh engineer on a fault that has had six rounds of repair by others. You are not asked to repair their repair. You are asked to measure whether the question can be answered directly, by one trial, on tables that already exist. Nothing of this stage merges.

## The fault

A feature that stands on a face of a repeat's copy is placed by a measure of that face: a Hole centred on a cap is at the cap's middle, a Radial Hole is so far from a cylinder's end. When copies join (a Linear or Circular Pattern whose copies overlap, a Mirror that keeps the original and lies against it), the face as built is the joined face, and its middle and its ends are no longer the copy's. On `main` such a feature then fails with "… is gone", or is built somewhere else with no word.

Review DR's table of 10,560 cells (`dr_item2.rs`, its own arithmetic for the hand place) on `main`:

| Picks | At hand | Failed in `main`'s words | Failed otherwise | Silently elsewhere |
| --- | ---: | ---: | ---: | ---: |
| made on separate faces (7,920) | 5,688 | 2,016 | 0 | 216 |
| made on a face already joined (2,640) | 1,158 | 646 | 336 | 500 |

## What was tried

The branch `mirrorfuse1` (head `93ae37ab`, never merged) accounts for the ends of the face as built. Beside `main`'s `crates/engine/src/names/frames.rs` it adds `frames/extent.rs`, `extent/whole.rs` and `extent/siblings.rs`, 923 lines: it keeps the seed's measure from before the repeat, and of each end of the joined face it asks which operation cut it (the seed's own end, a copy's trim, a feature before the repeat, one later tool whose prism is convex); a copy that crosses the face is passed over only where every end is accounted for, and otherwise the pick fails in `main`'s words.

On the same table round 6 has 7,128, 792, 0 and 0 on separate faces with nothing lost from `main`, and 1,188, 704, 336 and 412 on joined faces, all 412 at `main`'s own place. But every review has found the next case one step to the side of the last. The second read of round 6 (`notes/review-dr-mirrorfuse1-r6-second-read-report.md`) found: a joined flat face read without clipping to the picked copy (a Hole 0.142 mm from its place with no word, where `main` fails in words); a repeat inserted before a later Cut, which the code orders by item id (2.500 mm, no word, where `main` fails); and eight cells where `main` builds at the hand place and the branch fails: two later Cuts that together take one end, a Cut whose outline is not convex, a Cut that is itself patterned or mirrored.

Ruled (decision N-726): the list of cases is the fault. A joined surface does not say which operation cut its boundary, and no list of operations will be whole. There is no seventh round.

## The candidate: law S

1. A pick on a face of a repeat's instance is measured on **that instance built alone**: the document as it stands at the feature that reads the pick, with every repeat on the pick's path reduced to the picked instance (a Pattern to that one placement, a Mirror that keeps the original to the side picked), and every other feature as it is.
2. The feature is placed where that measure puts it, on the body as built. If that place is not on the named face of the body as built (another instance or a later feature took it), the pick fails in `main`'s words.
3. Where no other instance meets the picked one, nothing is built twice and the figure is `main`'s to the bit.
4. Nothing in the engine asks which operation cut a boundary.

It is a candidate. Whether it is the law is what you measure, and section 4 below is where I expect it to be wrong.

## Asked

1. **How it is made today, in half a page.** `main`'s `frames.rs` and the branch's three files: how a pick's frame is made, and where a body with one instance can be had: the engine's tree (`Solid`), the exact route's recipe and its cache of bodies, the triangle route. Which route builds the solo body and what the measure is read from.
2. **Trial S**, on your branch, as commits of its own, on `main`'s `frames.rs` and not on the branch's accounting. Thin: the simplest thing that reads the measure on the instance built alone. The branch's code can be read with git (`git show 93ae37ab:<path>`) and its `whole.rs` used if that saves writing a measure twice.
3. **The table**, on three trees: `main`, round 6 (`93ae37ab`), and trial S. The corpus is the reviewers', with their hand places recomputed in your probe (the hand place of a cell is the place carried with the picked copy): review DR's probes of both reads (in `notes/review-dr-mirrorfuse1-r5-evidence/probes/`: `dr_item2.rs`, `dr_item3_4.rs`, `dr_item3_4b.rs`, `dr_item3_4c.rs`; in `notes/review-dr-mirrorfuse1-r6-second-read-evidence/`: `dr2_item1.rs`, `dr2_item4.rs`, `dr2_item4b.rs`, `dr2_item4c.rs`, `dr2_item5_6_7.rs`), review DN's third read (`notes/review-dn-mirrorfuse1-third-read-evidence/`), and the branch's own `crates/model/tests/copy_frames/class.rs`. Columns: at hand; failed in `main`'s words; failed otherwise; silently elsewhere; lost from `main` (at hand on `main` and not on the tree). Every cell where S is silently elsewhere, or loses from `main`, is listed with its recipe and the three places.
4. **One step to the side**, where a body built alone may not be what the law takes it for. For each: what S does, the hand place, what `main` does.
   - a later feature that needs the joined body: a Cut sketched on a face that only the join makes, a Fillet or a Chamfer on an edge that only the join makes, a Shell;
   - repeats of repeats: a Pattern of a Pattern, a Mirror of a Pattern, a whole-body repeat of a feature's repeat; a repeat of drills;
   - a repeat inserted before an earlier feature (the model's `wrap_body`; review DR's `4D_wrap_body_cut_id`);
   - a pick on the original where a copy crosses it; a pick on the face between two copies of a Circular Pattern;
   - picks made on a face that was already joined (N-615): which instance does such a pick name, and is the place carried with it the place a person meant;
   - a part of 2 mm and of 2,000 mm; 1 km and 100 km from the origin.
5. **The cost**, in CPU time and never the clock: the corpus as a whole on `main` and on S; five large parts (a Pattern of 20 and of 100 copies that join, with a Hole on a copy; a repeat of a repeat; three picks on three copies): CPU per build, how many bodies are built alone, and whether a build that `main` finishes inside its allowance runs out on S.
6. **Nothing else moves.** Every tracked part's roots on `main` and on S: route, raw and written volume, sentence, the same to the bit. `tools/gate/volumes.sh`. The engine's whole crate; the model's `copy_frames` as `main` has it, `copykept`, `removealone1` and `every_tracked_part_round_trips`.
7. **What you recommend**: S as it stands, S within limits (which), or the accounting after all, with the counts that say so. And what S cannot do.

## Where you work

Your worktree is `/Users/edwardtan/git/solid-new/.worktrees/new/reviewQ`, on a new branch `copysolo1` at today's `main`, clean. Commit on it. Your folder is named in the header above this brief; `notes/` in it holds the decisions, the common rules (read them first), the reports and the reviewers' probes and tables.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time, in the foreground. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. A probe is bounded: every loop has a bound and every probe a CPU limit (N-688 e). The app, a window and the demos are not yours to run. The guards for the files you touch under `crates/engine/tests` and `crates/model/tests` (N-551): name them in the hand-back with the list of files you changed.

Four hours. What the time does not reach is listed as not run.

## The report

`report.md` in your folder, and your last message the same text. First: does S hold on the table, in three sentences with the counts. Then items 1 to 7 in order, the tables as files beside the report and named in it, each trial commit, every run with its start from `date`, exit, counts and seconds, what you did not run and why, `git log --oneline` of the branch over `main`, `git status --short`, and that nothing of yours is still running.
