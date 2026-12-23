# `mitretopo1`, stage 1: what the Shell's cutter declines on, and what it takes to follow it. A measurement. The message to the Codex engineer of `mitrefall2`, 2026-12-22 (decisions N-706, N-719, N-101, N-103)

Your `mitrefall2` is reviewed (`review-dt-mitrefall2-report.md`, with its tables and its probe beside it). Law M holds as you built it: across the reviewer's own table, stocks, windows and far-out rows the branch writes no wrong part and no wrong number, and loses no work. It goes to `main` with tonight's batch (decision N-719).

What the review found is the law's price, and it is wider than the nine wedge builds we knew:

- **Finding 1.** Of 90 entries of 30 parts a person makes, 23 entries of eight parts are right to the last digit on `main` and refused on your branch. Six are an L, a T and a U with one or two 2 mm Chamfers and a wall of 8.5 that fills a 16 mm arm (the bevel is gone at a wall of 3.414). Two are a block drafted along one axis with a boss that a wall of 4.5 fills. The cutter declines, the stock is not square because of the bevel or the draft, and rule 2 refuses. The recipes are in the reviewer's `review_dt_probe.rs`, the figures in its `item4_trial.tsv` and `item4_main.tsv`.
- **Finding 2.** The refusal after the far-out check (`mesh_engine.rs`, the `Construction::Unverified` arm) taken out alone is caught by no test.

The way out was named when the law was ruled: a cutter that follows a change of neighbours, so that it builds these and has nothing to hand to erosion. Before anything is built I need to know what that is. This stage is a measurement: nothing of it is merged, and trials are local commits.

## Asked

1. **What the cutter declines on.** Every entry your tables and the reviewer's have that the law refuses (your 475, the nine wedge builds among them; the reviewer's 16 of its 30 rows, and what its item 4 and its notch table have refused), each by the line where `cutter` or `build` gave up and by what happened to the stock there, in words a person would use: a face that vanishes before the wall is reached, an arm or a boss that fills, two faces that meet, a corner that splits, something else. A table of the classes with their counts, and for each class the smallest part that shows it, in figures.
2. **Right or wrong under erosion, by class.** For each class: how many entries `main`'s erosion had right and how many wrong, against plane figures. A class where erosion is always right, with the reason it must be, is worth more than a count.
3. **Trials, each a commit of its own and switched like your last ones.** The smallest change that lets the cutter follow each class, in the order of how many entries it brings back. For every trial, on every entry: built within its step, built outside it, refused. **A trial that writes one entry outside its step is said first.**
4. **The eight parts and the three wedges by name,** under each trial: what each writes against the reviewer's hand figure.
5. **The rows `main` has wrong stay refused or come right.** The reviewer's ten of item 2 and nine of item 4, and your 444: under each trial, each is refused or within its step. None goes back to what `main` wrote.
6. **Finding 2.** Is there an input that reaches that arm with the earlier refusal not taken? If so, the smallest, as a test that is red with the arm out. If none can, say why, and whether the arm can go.
7. **Controls.** Under each trial: your paired controls as in stage 2 (the engine's and the model's calls, the tracked parts), `tools/gate/volumes.sh`, the engine's `shell_far` and `shell_flat`, the model's `shell_mitres`, `shell_documents` and `shell_walls`.
8. **The cost,** in CPU per build, on the reviewer's twenty triangle Shells or your own.
9. **Your recommendation,** and what would stay refused after it, by class and by count.

Nothing found stops the measurement: a trial that makes things worse is a result, written down with its figures.

## Where you work

Your worktree is the same folder, on a new branch, `mitretopo1`, cut at `mitrefall2`'s head (`a54c2db2`), clean. `mitrefall2` is not changed. Another branch of tonight's batch (`shellcorner2`) changes how the facade chooses the Shell's exact route and touches none of your files; do not merge it.

## Runs

As before: release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time, in the foreground. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. Every loop in a probe has a bound, and a probe has a CPU limit. No app, no window, no demo.

`patch` is an alias that fetches from the network in this shell: use `git apply`.

Two hours. At the box's end hand back what is measured, with what is left listed.

## The report

`report-t1.md` in your folder, and your last message the same text. First, in a paragraph: the classes, and what the best trial brings back and at what price. Then items 1 to 9 with their tables beside the report, every run with its start from `date`, exit, counts and seconds, what you did not run and why, `git log --oneline a54c2db2..HEAD`, `git status --short`, and that nothing of yours is still running.
