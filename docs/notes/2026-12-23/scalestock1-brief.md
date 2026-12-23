# `scalestock1`: a plain stock that reads 0.35% low at a thousand times its size. A measurement. The brief (agy, fresh), 2026-12-23 (decision N-729)

You are asked to measure one thing and say what it is. Nothing is repaired in this stage and nothing merges.

## What was seen

Review DV (its report is `notes/review-dv-shellflush2-report.md`, items "Apart" 2 and the last lines; its probe is `notes/review-dv-shellflush2-evidence/probes/review_dv.rs`, its table `notes/review-dv-shellflush2-evidence/tables/main-judged.tsv`) built one part at three sizes while it read something else, and did not follow what it saw.

The part (`minimum` in its probe): a prism whose outline in XZ is (-80, 0), (80, 0), (70, 40), (-80, 40), 140 mm deep along Y from -70, joined with a boss 150 x 70 x 12 mm standing on its top at z = 40, centred at (-5, 35). By my arithmetic: 40 x (160 + 150) / 2 x 140 = 868000, and 150 x 70 x 12 = 126000, together 994000 mm3.

By the reviewer's table (column `stockV-hand`, the engine's raw volume of the stock less that figure): at the drawn size, 0. With every length multiplied by 1000: 990561701556167 for 994000000000000, 3.4383e12 low, 0.35%. With every length multiplied by 0.001: 3.4383e-6 low on 0.000994, the same share. The same on `main` and on the branch it was reading. "The cause: not investigated."

The same share both ways is odd for a fault of size, and may mean the probe and not the engine. That is the first thing to settle.

## Asked, in this order

1. **Is it there, and is it written wrong?** By a probe of your own, with the model's commands, the part at k = 0.001, 0.01, 0.1, 1, 10, 100, 1000 and 10000 times its size. For each: the route (exact or triangles) and its sentence if it has one; the raw volume and area; the volume and area as Properties writes them, with the step or doubt each is written with; the hand figure (994000 x k^3, and the area by your own arithmetic); the miss in steps. **A figure outside what it is written with is a wrong number; a coarse true figure is not.** Say which this is, per row.
2. **Whose it is.** The base alone, the boss alone, the two joined. The reviewer's document against one made as a person would make it (the same part drawn at that size, with no helper that multiplies): if a length was not multiplied in the probe, say which and stop there. If it is the engine's: the step that loses it (the exact kernel's refusal and why, the triangles' join, an allowance or tolerance that does not follow the part's size), with the file and line.
3. **One step to the side**, at the same sizes: a plain box; a cylinder; a box with a Hole; a box with a Fillet; two boxes joined face to face, and joined with an overlap. Parts of 1 m, 10 m and 100 m, and of 0.1 mm.
4. **What a person sees.** From the code and your figures, what Properties writes for the worst row, word for word. No window is needed.
5. **What you recommend**: nothing (true as written), a sentence, a doubt that follows the size, or a repair, and where, and what it would cost. Do not make it.

## Where you work

Your worktree is the current directory, on a new branch `scalestock1` at today's `main`, clean. Your probes live in your folder, or under `crates/model/examples/` while you run them, taken out again before you end. If you write one test that pins what you found, commit it on the branch, as a test alone. Nothing else is committed. No change under `vendor/`.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time, in the foreground. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. Every probe has a bound on every loop and a CPU limit, and keeps to four threads. The application, a window and the demos are not yours to run.

Ninety minutes. What the time does not reach is listed as not run.

## The report

`report.md` in your folder, written as you go. First line: "A wrong number as written: yes" or "no", and the cause in one sentence. Then items 1 to 5 in order, each table as a file in your folder and named; every run with its start from `date`, exit, counts and seconds; what you did not run and why; `git status --short` and the branch's head; and that nothing of yours is still running.
