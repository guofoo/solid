# `chamferflare2`: a finish cut from triangles reaches the ends of its rails and is checked there, and the exact body is not rejected for removing what the stock allows (trials T and E, as law R). The message to the same Codex engineer, 2026-12-22 (decisions N-673, N-711, N-717, N-101, N-103)

Stage 1 is read (`report.md`). It answers what was asked and shows the fault is two faults and far wider than one part: the exact body is right and the envelope rejects it (37⅓ mm³ removed against 32 allowed), and then both triangle links leave the ends of the cut standing, because the cutter stops where the picked edge stops and `cuts_whole_run` looks at the old edge's interior and never at the new rails' ends. Of 514 ordinary builds on your grid 151 triangle volumes miss their own doubt. The smallest part has four sketch points and no Hole. That was not known.

## Ruled: T with its check, and E. Not D.

- **T, because the part is wrong.** A body with the ends of its bevel standing is a wrong part whatever its figure says. T takes the triangle volumes outside their doubt from 157 to 14 and makes 40 right to the digit.
- **The check at both ends belongs to T.** Without it the next stock that T's reach misses is published as these were.
- **E, narrow, because the exact body was right and was thrown away.** On a straight run between flat faces the envelope is what the faces allow, not Size² × length. Your 17 rows come back exact, the named part among them at 6531.870.
- **Not D.** A doubt wide enough to cover a wrong part is not a repair: it left the part as it was, coarsened 101 steps and made 75 areas unreadable.

## The law (R)

1. **A cut from triangles reaches the ends of both its rails.** The cutter runs as far as the faces beside the edge carry the rails, and the stock trims it. An end stays square only where a face of the stock stands there (a boss that ends against a wall).
2. **It is checked on the body built, at both ends of both rails,** against where the stock's faces put them. A link whose body fails the check is not taken. Where no link passes, the finish is refused in words `main` already has. A body with an end left standing is not published.
3. **The exact body is measured against what the stock allows.** For a straight run between flat faces the envelope is the section times the widest span the two faces allow across the strip. Anywhere else the envelope is `main`'s. It stays a guard: say on every row what it now admits that it refused.
4. **A figure from a triangle cut holds the hand figure within its doubt,** on every row of the table, or the row is named with why. The doubt is not widened to do it.

Nothing else changes. A route that changes is listed with why.

## Asked

1. **The change, by the law,** on a new branch (below). `FLARE_TRIAL`, the `DIFF` lines and anything else that was there to measure do not come along.
2. **T and E together, measured,** which stage 1 did not do: your 522 rows and those of `stress.tsv`, on `main` and on your head, in the columns of your section 5. Every row still outside its doubt on the head is named with why. Every row the head refuses where `main` builds is named, with what `main` writes and the figure by hand.
3. **The table as a test,** in the model's crate, generated from your lists (the angles, lengths, heights, Sizes and the bores) with the volume and the skin computed in the test as `cases.py` computes them: an exact row is at its hand figure, a triangle row within its doubt, a refusal in a sentence the law allows, and the counts asserted as figures so that a row that changes its end is red. If the whole table is too long for a test (say how long it is on four threads), the test takes every class and a fixed sample, and the whole table is a program you run once on the final head.
4. **The two parts by name:** the plate of decision N-673 (d) reads 6531.870, exact; the small trapezoid at Size 2 reads 311.333.
5. **The classes of your section 2, on the head:** a Hole first, a rectangular Cut, a Linear Pattern of two bodies, a closed 3 mm Shell, a 2° Draft, the end that must stop against a taller support beside the end that must run on, a curved end with a Hole first, the cylinder cut flat. For each: the route, both figures against the hand figure, the sentence.
6. **The Fillet.** Your small trapezoid at radius 2 reads 314.573 ± 0.435 for 313.804. If the Fillet's cut from triangles goes through the same function, its rows come along in the table and the law holds for it. If it is other code, describe it and leave it; it is then a piece of work of its own.
7. **Take-outs,** each alone: red, one panic line, restored, green. The reach put back to the picked edge; the check at the ends taken out; the envelope put back to Size² × length.
8. **Nothing else moves.** Your 329 tracked roots: route, raw and written figures, doubt and sentence the same, or listed. `tools/gate/volumes.sh`. The engine's whole crate; the model's `chamfer_runs`, `chamferend`, `shell_documents` and `every_tracked_part_round_trips`.
9. **Listed apart and not repaired here:** the two exact volumes that miss their doubt on plain Chamfers and the exact cylinder Fillet's area (0.000156 against a doubt of 0.000006). For each, the figure written and whether it is outside its written step.
10. **For the changelog,** two sentences a person can check: the smallest part in figures, and what is still refused or still from triangles.

## Where you work

Your worktree is the same folder, on a new branch, `chamferflare2`, cut at today's `main` (`8931f031`), clean. Since your trials' base `main` has taken four files of the app (the Properties panel) and nothing else. Your trial commits stay on `chamferflare1` as the record; take from them by hand what the law needs. Nothing under `vendor/` and nothing under `app/` is changed.

Another Chamfer branch is in tonight's batch and not on `main` (`chamferweld1`: a charge in `crates/engine/src/exact.rs` and the facade). Do not merge it; say in the report which of your files it also touches, if any.

## Runs

As before: release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time, in the foreground. On your last head: the engine's whole crate; the model's new binary and the four named in item 8; `tools/gate/volumes.sh`. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. Every loop in a probe has a bound, and a probe has a CPU limit.

No app, no window, no demo: your sandbox cannot count the runs of the app's tests on the machine. The app's `mass_properties::` and `export::` are run on your head when you hand back, before a review is spent on it: if a test there holds a figure the law now changes, it comes back to you with its lines.

`patch` is an alias that fetches from the network in this shell: use `git apply`.

Three hours. At the box's end hand back what is built and proved, with what is left listed: T with its check alone is a round; E without T is not.

## The report

`report2.md` in your folder, and your last message the same text. First, in a paragraph: the law as built and the counts on `main` and on your head. Then items 1 to 10 with their tables beside the report, each take-out with its panic line, every run with its start from `date`, exit, counts and seconds, what you did not run and why, `git log --oneline 8931f031..HEAD`, `git status --short`, and that nothing of yours is still running.
