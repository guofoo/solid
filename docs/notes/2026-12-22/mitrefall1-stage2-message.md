# `mitrefall1`, stage 2: the cutter asks the moving face and not its plane, and an eroded body that nothing verified is not published (trials A and B, as law M). The message (to the same Codex engineer), 2026-12-22 (decisions N-706, N-698, N-101, N-103, N-109)

Stage 1 is read (`report-m1.md`). It answers what was asked, on 1,125 entries measured on each of four versions, with figures from plane integrals that read no triangle: on `main` 303 entries are within their step, **487 are written outside it** and 335 are refused. That is the size of the fault, and it was not known. Your three trials on the same entries: A 425 / 450 / 250; A with B 394 / 6 / 725; A with C 394 / 6 / 250 and 475 with both figures withheld.

## Ruled: A and B, as you recommend. Not C.

- **A is right by itself.** The cutter declined because a moving corner crossed the plane of a face where it never meets the face. Asking the face (its rings, its holes, its separate patches) puts 138 entries on the cutter, every one within its step, and every entry that passed before still passes.
- **B, because the figures are wrong and nothing says so.** Of the eroded bodies returned after a decline on a stock that is not convex and has oblique faces, 444 of 475 miss their hand figure. A body with wrong walls and a figure is the worst of the three ends; C's body with wrong walls and no figure is still a wrong part. A refusal is the truth: the engine cannot verify those corners.
- **What B costs is accepted and listed:** nine good builds of three documents (`wedge_one_4.05`, `wedge_touch_4`, `wedge_touch_4.05`, each on three entries) are refused where `main` builds them right. Nothing tells them from the 444. They come back with a cutter that follows the change of neighbours (your F3 to F5), which is another piece of work (`mitretopo1`). The other 22 passing readings B refuses were not right: 16 miss on the raw figure and six are sealed bodies with a covered opening.

## The law (M)

1. **The cutter's question is about the face.** A moving corner meets a moving face where it meets the face's own outline, holes and separate patches counted, contact with an edge included.
2. **An eroded Shell is published only where erosion is known to be right:** on convex stock, on stock whose faces are all parallel or square to each other, and wherever the cutter did not decline. After a decline on any other stock the Shell is refused.
3. **The refusal says what is true** and names a way on if there is one. Your trial's sentence ("The inner corners could not be verified on this stepped body. Try another thickness.") is close; "stepped body" is not a word a person has for a part with a pocket. Propose the sentence in the report, with the documents on which another thickness does build and those on which none does. It lives where the engine's other Shell refusals live.
4. **Nothing else changes.** Your paired controls (23,291 engine calls, 10,028 model calls, 218 tracked) had every figure, step, route and sentence the same under each trial. That holds on the real change too.

## Asked

1. **The change, by the law,** on a new branch (below). The trial's traces, the baseline's resume switch and anything else that was there to measure do not come along.
2. **The table as a test,** in the model's crate, generated from your lists (the stocks, the layouts, the walls, the three entries) with the plane integrals computed in the test: every returned figure within its step, every refusal in one of the sentences the law allows, and the three counts (within, outside, refused) asserted as figures so that a row that changes its end is red. If the whole table is too long for a test (say how long it is on four threads), the test takes every row of the classes F1 to F8 and a fixed sample of the rest, and the whole table is a program you run once on the final head.
3. **The six outside the step** are the exact route's (`loft_flush_0.05`, `loft_flush_3.95`, `wedge_flush_0.05`, on two entries each). They are not repaired here. The test holds them as they are, by name, so that they are seen when they change. A measurement of that fault is asked of another engineer (`shellflush1`): add to your report what you already know that it should start from (which documents, which face, the two seam ends).
4. **The entry that was killed.** `draft-2_four_3` ended a process with SIGKILL after 715 s of CPU. Run it alone, on `main` and on your head, with the process's largest memory read at its end (`/usr/bin/time -l`), under a CPU limit you set. Say what it shows: how much memory, how long, which step. If it ends by itself, add it to the table. If it grows without end, it is a finding of its own: describe it and leave it.
5. **The covered openings.** 33 of the 60 entries with a covered opening are returned on `main` and under A. On your head they are refused by rule 2 or still returned: count both. The opening's own check is another branch's (`shellcover1`, in repair); do not merge it.
6. **Take-outs.** Each alone, red with its panic line, restored, green: the face test put back to the plane test (the F1 and F2 rows); the refusal taken out (how many rows are written outside their step); the exemption for convex and square stock taken out (which rows that `main` builds right are then refused).
7. **Nothing else moves.** The paired controls again on the final head: engine, model and the tracked parts, every figure, step, route and sentence the same but for the rows the law changes, each of which is in the table. `tools/gate/volumes.sh`. The 109 tracked Shells as in your `m-shells.tsv`.
8. **For the changelog,** three sentences a person can check: what now builds (an example in figures), what is now refused where a wrong figure was written (an example with both figures), and what is refused that was right (the three documents).

## Where you work

Your worktree is the same folder. It is on a new branch, `mitrefall2`, cut at today's `main` (`03c6f76b`; its code is `da7092df`'s, as your trials' base). Your trial commits stay on `mitrefall1` as the record; take from them by hand what the law needs. Nothing under `vendor/` and nothing under `app/` is changed.

## Runs

As before: release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time, in the foreground. On your last head: the engine's whole crate; the model's new binary, `shell_documents`, `shell_walls`, `chamfer_runs` and `every_tracked_part_round_trips`; `tools/gate/volumes.sh`. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. Every loop in a probe has a bound, and a probe has a CPU limit.

Do not run the app's tests and start no window: your sandbox cannot count the runs of the app's tests on the machine. The app's `mass_properties::` and `export::` are run on your head by the architect's pre-check when you hand back, before a review is spent on it: if a test there holds a body that rule 2 now refuses, it comes back to you with its lines.

`patch` is an alias that fetches from the network in this shell: use `git apply`.

## The report

`report-m2.md` in your folder, and your last message the same text. First, in a paragraph: the law as built and the three counts on `main` and on your head. Then items 1 to 8 with their tables beside the report, each take-out with its panic line, every run with its start from `date`, exit, counts and seconds, what you did not run and why, `git log --oneline 03c6f76b..HEAD`, `git status --short`, and that nothing of yours is still running.
