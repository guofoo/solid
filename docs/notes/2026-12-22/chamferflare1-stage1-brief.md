# `chamferflare1`, stage 1: a measurement. A Chamfer on a short edge between flaring faces, after a Hole, is written with a figure whose doubt does not hold the body. The brief (a fresh Codex engineer, sandbox on), 2026-12-22 (decisions N-711, N-673, N-543)

You are an engineer on Solid, a CAD application in Rust (`AGENTS.md`, `docs/ARCHITECTURE.md`). This stage measures; nothing merges from it, and there is no stop on what it finds.

## What was found

A reviewer of another branch met it (`notes/review-dd-chamfersize1-second-read-report.md`, finding 1; its table `notes/review-dd-chamfersize1-second-read-evidence/follow.tsv` with the program `follow.rs` that made it). It is on `main`.

- **The part.** Extrude the outline (−1,0), (1,0), (11,10), (11,30), (−11,30), (−11,10) by 12: a plate whose front edge is 2 mm long between two sides that open at 45°. Drill a Hole of Ø4 through at (0,20). Chamfer the 2 mm top edge at (0,0,12), Size 4.
- **What is written** (the reviewer's reading, on a trial that has since merged; `main` before it wrote 6553.239 ± 16.156). 6552.291 ± 19.714 mm³, "about 6600". The body by hand is 6531.870 mm³: at depth y into the bevel its width is 2 + 2y, and (2 + 2y)(4 − y) integrated from 0 to 4 takes 37⅓ from 6720 − 48π. The truth is outside the doubt, and outside the written figure at its own step.
- **The same part with the Chamfer first and the Hole last** is exact, 6531.870.
- **Two causes the reviewer names.** (1) The exact kernel cuts it right (its top rail reaches x = ±5), and the engine does not take that body: `finish_volume` in `crates/engine/src/exact/acceptance.rs` allows a finish to change `size × size × length` of material, here 32, and the right cut takes 37⅓ ("The finish changed more material than its edges allow, or changed none."). (2) The cut from triangles that answers instead ends at the ends of the edge, x = ±1, and leaves the stock's corners standing; its doubt does not count them.
- **How wide:** in `follow.tsv`, 39 of 43 results of the chain's second link and all 18 plain triangle results miss the section integral.
- **Not known:** why the order of Hole and Chamfer decides the route; which other features before the Chamfer do the same; whether a Fillet on such an edge has the same two faults; what bound on a finish's removal is true for every stock.

## Measure

1. **The smallest part, and what it needs.** From the recipe take away and vary: the flare from 0° to 80° on one side and on both; a side that closes instead of opening; the edge's length from 0.5 to 50; Size from 0.1 to the face's width; the Hole (none, far, near, through the bevel); the height. For each: the route that answers (exact, or which link of the chain), the written volume, area and doubt, the body by hand from the section integral, and whether the truth is inside the doubt and inside the written figure at its step.
2. **The class around it.** Which features before the Chamfer send it off the exact route: a Hole, a Cut, a Fillet or a Chamfer elsewhere, a Shell, a Mirror, a Pattern, a Draft. A Fillet in place of the Chamfer on the same edge. A curved neighbour (the edge between a flat face and a cylinder that widens). An edge that ends in a corner of three faces against one that ends on a face. Count: exact and right; from triangles and right; from triangles, wrong, inside its doubt; **wrong outside its doubt** (each named with both figures); refused, and whether the refusal is true.
3. **Each link of the chain on the smallest part:** what it builds against the body by hand, face by face at the two ends of the cut; where the cut ends; what its doubt is made of and why it leaves the ends out.
4. **The envelope.** For a Chamfer of Size s and for a Fillet of radius r on an edge of length L between sides that open by α and β: the removal by hand, in closed form. Then a bound that is true for every stock and can be read from the stock before the cut (the faces beside the edge and where they end), with what it costs: which wrong exact bodies the present bound refuses that a wider one would let through. The comment above `finish_volume` says what the present one was for.
5. **Trials,** each a commit of its own named as a trial, each measured on the rows of items 1 and 2:
   - **E, the envelope:** the bound of item 4 in place of `size × size × length`, so that the right exact body is taken.
   - **T, the triangles' cut:** the cut carried to where its rails end.
   - **D, the doubt:** the triangles' cut as it is, with a doubt that holds what its ends leave, or a refusal where that cannot be bounded.
   For each: how many rows become right, how many still miss, and what else moves.
6. **What moves.** Under each trial: every tracked part with a Chamfer or a Fillet (figure, step, route, sentence, before and after), the 39 bodies of `tools/gate/volumes.txt`, every test that pins a figure that changes. List them; change none outside your trial commits.
7. **What you recommend,** and what stays open.

## Where and how

- Your worktree is on a new branch, `chamferflare1`, cut from `main`. Probes are tests under the engine's or the model's `tests/`, or programs in your folder. Nothing under `vendor/` and nothing under `app/` is changed.
- Each cargo command with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time, in the foreground. A program you write keeps to four threads; every loop has a bound and a probe has a CPU limit. A run of more than a minute says in the report how long it took.
- An exact build is asked with `MeshEngine::build_within` and 120 s of CPU.
- The app is not built, started or tested in this stage. `patch` is an alias that fetches from the network in this shell: use `git apply`.
- Another branch in review (`chamferweld1`) changes how a Chamfer whose Size is within 0.00005 mm of its face's width is charged. Keep your rows off that band, or mark those that are in it.

## The report

`report.md` in your folder, and the same text as your last message. First the answer in a paragraph: what is wrong, where, how wide, and which trial you would build. Then items 1 to 7 with their tables beside the report, every run with its start from `date`, exit, counts and seconds, what you did not run, `git log --oneline main..HEAD`, `git status --short`, and that nothing of yours is still running.
