# `shellcover1`, stage 1: a measurement. The brief, 2026-12-22 (decision N-672)

A Shell that is rebuilt from triangles can leave the face you picked as its opening covered. Properties then shows the sealed body's volume and no word says the opening is not there. It happens near the origin on some stocks and, far from the origin, on stocks that are right near it. Find the cause and measure the class. Nothing merges from this stage.

## What is known, on `main`

Each of these is made with model commands alone.

- **Near the origin** (`CHANGELOG.md`, "Still open", `shellcover1`; decision N-589). An L with a 20 × 40 × 20 mm leg and a 20 × 3 × 20 mm arm, the end of the arm picked, 2 mm walls: a sealed cavity in the leg, 7984 mm³ and 7736 mm². Recorded then: `cells::build` (`crates/engine/src/shell/direct/cells.rs`) falls back to `wall_layers` (`crates/engine/src/shell.rs`), and V5 (`crates/engine/src/shell/verify.rs`) passes the result. Thirteen recipes and 39 readings were counted at the time (`notes/shellwalls1-round2-report-codex.md`).
- **A post, far out** (queued as `fartriangles1`, decisions N-668 and N-671; `notes/review-cq-shelldrop1-fourth-read-report.md`, section 7, and its tables in `notes/cq4/`). A circle of radius 12 at (X, 0) on XY, Extrude 20, a Chamfer of 1.5 on the top rim, a Shell of 2 with the bottom open. By hand 3314.982918 mm³ and 3462.309258 mm². Exact up to X = 1e5. At X = 3,582,578.5 the triangles give 3314.685652 raw and 3310.754153 ± 247.597782. At X = 3,582,579 they give 3942.613297 raw and 3939.481360 ± 248.962918: the truth is outside the doubt. At X = 1e7 a vertical ray at (X + 0.137, −0.133) meets the body at Z = 0, 2, 18 and 20 where 18 and 20 is right: the bottom is still there, a disc 2 mm thick. The reviewer found it outside at every place tried up to 1.7e7 and inside again at 2e7.
- **A filleted block, far out** (`notes/review-cq-shelldrop1-report3.md`, "Closed opening"). A 20 × 24 rectangle on XY at X = 1e7, Extrude 12, a Fillet of 2 along Y at X − 10, Z = 12, a Shell of 1 open on +Y: 1784.558 mm³ and 3573.138 mm² where 1604.334 and 3271.810 are right; the picked end is covered and there is an extra inner cap 1 mm back.
- **A larger filleted block** (the fourth read's section 1 stock: 96 × 128 on XY, Extrude 64, a Fillet of 16 along X at Y = −64, Z = 64, +X open, wall 8; 309278.583 mm³ by hand) at (0, −5e7): 352268.061 ± 16622.817.

## Measure

1. **The cause, far out.** Take the post at X = 3,582,578.5 and at X = 3,582,579 through the route from triangles. Which step decides that the picked face is an opening, what does it compare, in which precision, and what differs between the two places? Name the line. Then say why it is right again at 2e7.
2. **The cause, near the origin.** The L. Is it the same decision as item 1 or another one that ends in the same body?
3. **Why nothing saw it.** `shell/closure.rs` reads the oriented boundary, `shell/verify.rs` asks that the fallback excavates the body, and the figure's doubt is meant to hold the truth. For the post at 1e7 and for the L: which of these ran, what each returned, and why a sealed cavity passed all of them. What does a person read: the figure, the doubt, the words.
4. **The class.** A table of real documents.
   - Stocks: the post; a plain box; the two filleted blocks; a turned stock (a Revolve); the L and one more of the thirteen recipes; a block with a Hole.
   - Openings: bottom, top, one side, two faces.
   - Walls: 0.5, 2 and 8 mm where the stock allows.
   - Places: 0; 1e5; 1e6; 3.5e6; 3,582,578.5 and 3,582,579; 1e7; 1.7e7; 2e7; 5e7; 1e8; on X, on Y, on both, and negative.
   - For each row: exact or triangles; volume and area against a hand figure; the doubt; the truth inside it or not; and a count of rays through the picked face that still meet a wall. Say how each hand figure is got. Where a stock turns from right to wrong, bracket it to 1 mm.
5. **Other features rebuilt from triangles, far out.** One row each at 1e7 for a Hole, a Chamfer, a Rib and a Pattern on a body that is not exact: is the truth inside the doubt? This is to see whether the step of item 1 is shared.
6. **A trial repair.** As a trial commit of its own, the smallest change that proves the cause; the rows of item 4 again with it in. A second trial: a check after the build that the picked face is gone from the result (no wall left behind it), and what it catches of the table with the first trial taken out.
7. **What you recommend for stage 2.** The repair and where it goes. What the build gives when an opening cannot be made: a refusal with its words, or a body with a word. The table that would hold the class, generated from the lists of stocks, openings and places. Every test that pins one of today's wrong figures, found by search through `crates/`, `app/`, `demos/` and `tools/`: list them, change none. What is at risk and what stays open.

## Where and how

- Your worktree is on a new branch, `shellcover1`, cut from `main`. Probes are tests in new files under `crates/engine/tests/` or programs in your folder. A trial change in product code is a commit of its own, named as a trial. Nothing else in product code changes.
- Another branch (`shellwalls1`, in work) changes `crates/engine/src/shell.rs` and `crates/engine/src/shell/direct/` by a few lines. You measure `main` as it is; say so in the report.
- Each cargo command with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time, in the foreground. A program you write keeps to four threads. A build is asked with `MeshEngine::build_within` and 120 s of CPU. A run of more than a minute says in the report how long it took.
- A saved document is named `.solid.unchecked`.
- The app is not built, started or tested in this stage. There is no window. The `solid` binary has no `--help`: any start of it opens a window on the owner's screen, so it is not started at all.

## The report

`report.md` in your folder, and the same text as your last message. First the answer in a paragraph: the cause far out, the cause near the origin, and whether one repair holds both. Then items 1 to 7 with the table, every run with its start from `date`, exit, counts and seconds, what you did not run, `git log --oneline main..HEAD`, `git status --short`, and that nothing of yours is still running.
