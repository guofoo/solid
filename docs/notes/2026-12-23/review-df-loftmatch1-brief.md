# Review DF: `loftmatch1` (`1bef9ff2`) on the batch it joined (`28e2667e`, `main`'s code): a Loft joins straight outlines corner to corner, its Shell is built from its walls' planes, and where that meets law M. The brief (agy), 2026-12-23 (decisions N-467, N-628, N-688, N-706, N-728, N-740, N-101, N-103)

You review code you did not write. You change no product code and commit nothing: you write probes, tables and a report. Your first line is the verdict, "Clean" or "Not clean". A review is clean when it confirms no loss of work and no wrong part or number. A fault that the base has too, the same, is listed apart and is not a finding against this branch.

Three hours. Do the items in their order; what the time does not reach is listed at the end as not run.

## What it is

Thirteen files and 2,543 lines over the base, in the engine and its tests. In a person's words (the branch's own passages are in its `CHANGELOG.md`; read them first):

- **A Loft joins straight outlines corner to corner** (N-467). Two neighbouring sections made only of straight lines, with the same number of corners, are joined so that the squared distances between joined corners, with both sections on one centre, add up to the least. A 30 mm square lofted 25 mm to the same square turned 20° is 7500 × (2 + cos 20°) = 22047.695 mm³; the base builds a solid 615 mm³ bigger. A twisted side is cut finely enough to lie within 0.02 mm of that solid.
- **Built as before.** Where joining corner to corner gives the same triangles as the old joining (similar rectangles, a prism, an L to a smaller L), the Loft is built as on the base, point for point, and so is everything built on it. Every other Loft of straight outlines is **joined anew**.
- **Finishes saved on a Loft** keep their picks when the joining changes under them (`loft_before.rs`, `carried_picks`).
- **The Shell of a Loft joined anew with flat sides** is built from its walls' planes: a direct route, then a stack of bands (N-628).
- **Where that meets law M** (N-706, on the base: a flat body's cavity is built by a cutter from its face planes, each corner verified, or the Shell is refused). Ruled in N-728: a flat-faced Loft joined anew is asked in the order direct, stack, cutter. Behind a decline of the cutter stands the branch's **arm**: the eroded body measured by `walls_hold` and written with the wall's doubt, or handed to the sampled route where the walls do not hold. The arm stands on one condition: every figure it writes holds its hand figure within its doubt.

Its history, for what to replay: an earlier review read it three times (`notes/review-cc-loftmatch1-report3.md`); rounds 5 to 7 repaired what it found; decision N-688 then held the branch on fourteen Shells sketched 1e8 mm out that were written wrong, some negative; that was repaired on `main` by another branch (a Boolean on triangles is made where the stock is); round 8 joined the batch (`notes/loftmatch1-round8-join-message.md`, `notes/loftmatch1-round8-report-opus.md`).

**The engineer's result, round 8:** all 1,806 far Shells in step (1,674) or refused (132); its sweep of 4,224 rows has 4 out of step, which it calls the base's (squares turned 1e-6° and 1e-7° at a thousand times the size, a 0.5 mm wall, on the sampled route); 230 rows moved since its last round, two of them from in step to refused. The arm was taken on six rows, wrote a figure on two, and both hold.

**What the engineer says of its own work, for you to weigh:**

- **Each of its checks, taken out alone, stays green**: the cutter and the stock's frame take every row before the arm is reached. With the cutter taken out as well, `walls_hold` and the sampled hand-back each go red. The bound of the stack is held by no test.
- The engine's whole crate was run on the commit before the last (570 passed, 1 failed; the last commit repairs that one test, which is green alone, and changes nothing in the engine).

## Where things are

Your worktree is the branch's head, `1bef9ff2`. The second worktree is its base, `28e2667e`, whose code is `main`'s. Both are named in the header above this brief, with your folder and its `notes/`.

## Asked, in this order

1. **First runs.** What is already run on this head is in the header. Run what it leaves: the app's `export::`; the engine's `loft_joining` and `loft_saved_finishes`; the model's `loft_shells`. A red test is written into your report file at once, with its panic line, before you go on.
2. **The Loft, by your own arithmetic.** Thirty Lofts joined anew of your choosing (squares, rectangles, a hexagon, an L to another L; turned, leaning, with one corner moved; of three and four sections): the volume by hand from a program of your own that reads no file of the branch's tests (between two joined sides the surface is the straight lines from corner to corner), against what the trial writes and what the base writes. Every figure the trial writes is within its step.
3. **Built as before.** Twenty Lofts where the two joinings agree (similar rectangles, a prism, an L to a smaller L, and ten of your own near the edge of that: one corner moved by 1e-9, 1e-8 and 1e-6 mm, a section turned by 1e-10 and 1e-7 degrees): where the branch says "as before", the same on both trees to the bit (volume, area, centre, steps, route, sentence), and so is a Shell, a Fillet, a Chamfer and a Hole built on each. Where it says "joined anew", the figure by hand.
4. **The Shell of a Loft joined anew.** Forty rows of your own, open at the top, the bottom, both and a side, thin and thick walls: the figure by hand from the walls' planes, against what the trial writes; and the route that took each (a temporary print of your own in `shell.rs`, restored, will tell you). **Then try to reach the arm:** Lofts of a kind a person makes on which the cutter declines (an L, a T and a U lofted to another; with a notch; leaning; of three sections; walls near where a band fills). For every row where the arm writes a figure: does it hold the figure by hand within its doubt? **One that does not is the finding that decides the ruling of N-728: say it first.** Every row the trial refuses that the base builds right is listed, with the base's figure and the figure by hand.
5. **Far out** (N-688). From the engineer's `r8_far17.txt` (in its folder, `r8/`), seven rows built by you; then ten Lofts of your own sketched 1 km, 100 km and 1e8 mm out, shelled: in step or refused, none out of step. On the base, the L lofted to an equal L about 1e8 mm out with a 0.5 mm wall (the base wrote 19999.999996 where 1900.232 is right).
6. **The rows that moved.** From `r8_sweep_moved.txt`, twenty of your choosing, with the two that went from in step to refused (F1, three sections, lean 10, top open and both open, at ten thousand times the size, away from the origin, a 0.05 mm wall) and four of the twelve exact rows that are a step coarser: the figure by hand against both. Is the refusal's sentence true for the two? And the four out of step: what the base writes for them. The same there goes in the list apart; anything else is a finding.
7. **Finishes on a Loft.** Ten documents saved by the base with a Fillet, a Chamfer, a Hole or a Shell on a Loft whose joining changes on the trial (a square turned 20°, a rectangle to a turned rectangle), opened on the trial: each finish stands on the edge or face it was saved on, at the figure by hand, or is refused in a sentence that is true. None lands elsewhere without a word, and nothing else in the document is lost. Then the place where the join met: a Chamfer on an edge of a Loft joined anew, with exact stock and from triangles.
8. **In the window.** Hidden windows of the trial and of the base, on documents you generate and open by path. The square turned 20° (Properties: "about 22000 mm3" on the trial, "about 20000 mm3" on the base). The Loft from 40 × 20 to 30 × 20 over 25 mm, its top moved 10 mm along the long side, with a 1 mm wall and the top open (3410.750 mm³). The L of 40 × 30 less 15 × 12 lofted 25 mm to 30 × 24 less 10 × 10, at ten times that size, with a 0.05 mm wall and the top open (20752.933 mm³; the base: "about 20000 mm3"). For each: the tree, the status bar and the Properties lines word for word on both. Change a section's size in the window and the Loft rebuilds; Undo and Redo; Save to its path, close, open: the same.
9. **The take-outs.** The engineer's two pairs (the cutter out with `walls_hold` out; the cutter out with the sampled hand-back made a refusal): red, with the panic lines; restored, green. Three of its single ones of your choosing: green, as it says. The cutter alone out of a Loft's order: what happens. Then the question the architect has to rule on: **for each check of the arm, can a document be made that holds it with the cutter in?** Try for an hour at most across items 4 and 9; say what you tried. And the stack's bound: can any document reach it?
10. **Nothing else moves.** Every tracked part's roots on both trees (route, volume, area, steps, sentence): the same, or each that moves listed with both readings and the figure by hand. `tools/gate/volumes.sh`. The model's `shell_mitres` (its totals are the base's: [24, 0, 42], [144, 0, 300], [144, 0, 252] and [82, 6, 134]), `shell_documents`, `shell_walls`, `shell_corners`, `chamfer_runs` and `every_tracked_part_round_trips`. The demos that use a Loft or a Shell (`v0.4`, `v0.6`, `v0.9`, `v0.10`, `v0.14`, `v0.16`, `v0.18`, `v0.21`, `v0.23`, `v0.26`, `v0.27`, `v0.28`) with `tools/gate/demos.sh`.
11. **Cost.** Twenty Lofts and twenty Shells of Lofts on both trees, in CPU time and not on the clock. How long `loft_shells` takes.
12. **Can the code be kept.** Read `sections.rs`, `loft_before.rs`, `shell/direct/stack.rs` and the branch's part of `shell.rs`. Is the order direct, stack, cutter, arm said where it stands? Is each threshold (a nanometre for "as before", 64 pieces a side, the stack's bound) said with its reason? What does no test hold?
13. **The changelog's passages** on the branch, against what you measured: every figure in them that you checked, and any sentence that is not true on the trial.

## Rules

- Every cargo command with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time, in the foreground. A program you write to measure keeps to four threads; every loop has a bound and every probe a CPU limit.
- An exact build is asked with `MeshEngine::build_within` and 120 s of CPU.
- The count before any run of the app's tests, read in a call of its own:

```sh
ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'
```

  Start one only on a count of 0 or 1; otherwise wait and count again, and go on with the items that need no such run meanwhile.
- The app is started only hidden: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, and `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of your own. It is stopped with the remote client's `quit`, never with a signal: no `kill` and no `pkill` in any form, and no window script under `timeout`. The program has no `--help`: started with it, with an unknown flag or with nothing, it opens a real window on the owner's screen. Never press Open, Import STEP, Save As, Export STL or Export STEP, and never Save a document that has no path: they open the system's dialog on the owner's screen.
- A test or a probe takes its temporary folder from `TempPlace`, never from `/tmp`.
- `patch` is an alias that fetches from the network in this shell: use `git apply`. Use `/usr/bin/grep`, `/bin/cp`, `/bin/rm`, `/bin/mv` and `/usr/bin/diff` by their full paths. No web request of any kind.
- Touch no process you did not start. The owner may have windows of the same program open.
- A probe that must be compiled inside a crate may be an untracked file in a worktree; copy it into your folder and remove it at the end. Leave both worktrees clean at their heads.

## The report

`report.md` in your folder, written as you go, and your last message the same text. The verdict first. Then each finding with the smallest part that shows it, what both trees show and the figure by hand. Then the list apart (the base's own faults). Then items 1 to 13 in order with their counts, each take-out with its panic line, every run with its start from `date`, exit, counts and seconds, every window with how it was ended, the probes you did not run and why, and that both worktrees are clean at their heads and nothing of yours is running.
