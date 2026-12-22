# `ribdraft1`: which figure is right for a Shell on a drafted block with a Rib. The brief (a fresh Codex engineer, sandbox on), 2026-12-22 (decisions N-627, N-677)

You are an engineer on Solid, a CAD application in Rust (`AGENTS.md`, `docs/ARCHITECTURE.md`). This is a measurement: one question, answered by arithmetic that owes nothing to either side. Nothing of it merges unless the answer is a fault you can show, and then the repair is asked for separately.

## The question

A drafted block of 80 × 60 mm with a Rib, shelled at 0.5 mm, is written **8006.971 mm³** to a step of 0.001 by all three routes of the engine (raw 8006.970977543252, the same to twelve digits on each), and its area 32167.946 mm². The figure by hand of the engineer who made the row is **8007.189423 mm³** and 32168.790965 mm². They differ by 0.218 mm³, two hundred steps. The reviewer who found it could not build the part again ("Rib is open at its first end"), so neither figure has been checked by a second hand. One of them is wrong, and it has been in the changelog's open list since 2026-12-20.

The same holds for all 24 rows named `wrap:rib:draft:*` (four walls, two sets of openings, three routes); the rows on a box and on a straight extrusion are right.

## What you have

In the `notes/` folder beside your prompt:

- `ribdraft1-recipe/`: the program that made the rows (`rib.rs`, with `stocks.rs`, `hand.rs`, `main.rs`, `docs.rs` of the same program) and its log.
- `r9_rib.tsv`: the 72 rows, before and after the change it was written for (the 24 drafted rows are the same on both).
- `review-cr-shellwalls1-report2.md`: the reviewer's passage, item (c): "the rib's end meets the leaning drafted wall rather than a vertical wall".
- The decisions as they stand and the common rules.

## What is asked

1. **The part again.** Build the recipe on your worktree's tree through the engine's door (`MeshEngine::build_within`, 120 s of CPU) and say what the engine writes today for the 24 rows, with route, raw volume, raw area, written figures and steps. Say why the reviewer's replay did not build, if you meet it.
2. **Where the two part ways.** The stock alone, the stock with the Rib and no Shell, and the shelled part, each by the engine and by `hand.rs`: at which of the three does the 0.218 first appear, and in volume, in area or in both.
3. **A third figure, owing nothing to either.** Write the body down as what it is (the planes of the drafted block, of the Rib where it meets the leaning wall, and of the cavity one wall inside each) and work its volume and area in exact fractions, in a program of your own that reads neither the engine's triangles nor `hand.rs`. Say every choice the definition leaves open (where the Rib ends on a wall that leans, how the cavity's corners meet beside the Rib) and what Solid's commands make of each. Give the figure to 1e-9 for the row above and for the other 23.
4. **The answer.** Which figure is right, or that neither is. If the hand is wrong: the line of `hand.rs` and the right formula. If the engine is wrong: what body it builds in place of the right one, shown (a face in the wrong place, a missing sliver, a cavity that does not follow the Rib), the function where it goes wrong, whether the exact route and the routes from triangles are wrong in the same way, and how many tracked parts have a Rib on a drafted wall under a Shell.
5. **One step to the side.** The same part with the draft the other way, with the Rib on the other pair of walls, at walls of 0.05 and 2, and with the Shell before the Rib: right or not, by your third figure.

## How

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in the environment of every cargo command, one at a time, in the foreground. A program of yours keeps to four threads. No app and no window: the `solid` binary has no `--help`, and with it, alone or with a flag it does not know it opens a window on the owner's screen; do not start it. `patch` is an alias that fetches from the network in this shell: use `git apply`. A test takes its folder from `TempPlace`. Nothing under `vendor/` changes. Commit only trial commits, on your branch, each reverted before the end.

## The report

`report.md` in the folder beside your prompt, and your last message the same text. First, in a paragraph: which figure is right and why. Then items 1 to 5 with their tables (as `.tsv` beside the report) and your program, every run with its start from `date`, exit, counts and seconds, what you did not run and why, `git status --short`, and that nothing of yours is still running.
