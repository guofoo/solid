# Review DZ: `mitretopo2` (`bc23d1ec`) on `main`'s code: the cutter of a flat part's Shell rebuilds what it declined, by four constructions each behind a check of its shape; law M everywhere else. The brief (Opus), 2026-12-23 (decisions N-706, N-727, N-737, N-739, N-101, N-103, N-701)

You review code you did not write. You change no product code and commit nothing: you write probes, tables and a report. Your first line is the verdict, "Clean" or "Not clean". A review is clean when it confirms no loss of work and no wrong part or number. A fault that the base has too, the same, is listed apart and is not a finding against this branch.

Three hours. Do the items in their order; what the time does not reach is listed at the end as not run.

## What it is

Where the exact kernel does not build a Shell, the engine builds it from triangles. On a part with flat faces it asks a cutter: every face moved inward by the wall, the moved faces joined at their mitres, each corner verified. Since law M (decision N-706, on `main`) a Shell whose cutter declines is refused: "The shell's inner corners could not be verified. Try a thinner wall or change the shape near the corners." That refusal is right and costly: of 1,284 generated entries (each document by three entries: new, by command, and from triangles alone) `main` writes 492 within their step, 6 outside and refuses 786.

The branch makes the cutter build where it declined (decision N-727), by four constructions, **each entered only through a check of the shape it is for**:

- **A**: levels rebuilt after a step fills or pocket exclusions join (pockets joined only at equal depth with a common span);
- **B**: a four-plane seam split at the inset, or a common apex kept only where all four shifted planes agree;
- **C**: prism sections rebuilt after an arm or a bevel vanishes; the two flanks of a notch clipped each alone;
- **D**: a bevel dropped only where its two bounding supports show it redundant.

A shape no check admits is refused as on `main`. Law M's first rule holds for the constructions too: **the answer does not depend on how the stock is turned, mirrored, scaled or placed.** Nothing that `main` builds changes, to the bit. For a part placed far out the engine may now subtract before the rigid moves, "with the same triangle indices for the picks".

The engineer's result (`notes/mitretopo2-report-codex.md`, tables in `notes/mitretopo2-evidence/` and in its folder with the prefix `t2-`): **1,216 within, 6 outside, 62 refused**; all 724 recovered entries at integrals over their planes.

**What is accepted and is no finding:** the six outside (the exact kernel's, on the base the same, repaired by another branch); the 62 refused (60 openings that close, and two bevels whose edge of 8.28427e-9 mm the mesh Boolean loses).

**What the engineer says of its own work, for you to weigh:**

- **The last two commits (04:44) came after its whole runs.** Its own sweep found a T with two chamfers, placed far out, that read 237.564 mm² for 215.317: two nearly parallel pieces of one panel had been taken for a corner of four planes. The repair tells a true apex from a split panel and limits the recovery before placement to proved sections. On this final head only three unit tests, fifteen model tests and the guards were run again. The engineer is running the rest now, in its own worktree, on the same head; do not wait for it.
- **Its sweep of turned stock** (150,228 readings) **has 438 outside their step**, all the base's by its account: 342 on the exact route, 93 from triangles on entries the base refuses where drawn and builds wrongly turned 90° about Z at a tenth of the size 100 km out, three on a T with one chamfer at that distance. 106 of them have no reading of the base beside them. 79,404 readings stand on the commit before the last two.
- B's and D's predicates, taken out, failed unit tests "while subsequent checks still protected the documents".

The change is in the engine alone: `crates/engine/src/shell/mitres.rs`, `shell/mitres/layers.rs`, `layers/prism.rs`, `layers/seam.rs`, `shell/mitres/placed.rs` and twelve lines of `shell.rs`. Its tests are the model's `shell_mitres`, `topo_sections` (four files) and `topo_far`.

## Where things are

Your worktree is the branch's head, `bc23d1ec`. The second worktree is its base, `28e2667e`, whose code is `main`'s. Both are named in the header above this brief, with your folder and its `notes/`.

## Asked, in this order

1. **The app's modules, first** (the engineer works in a sandbox and could not run them): `mass_properties::`, `export::`, and the filters of `notes/app-source-guards.txt`. A red test is written into your report file at once, with its panic line, before you go on.
2. **The table, by your own arithmetic.** Forty of the 724 recovered entries of your choosing, across the four constructions, the seventeen classes of `t2-classes.tsv` and the three entries: the body by hand from a program of your own that reads no file of the branch's tests, against what the trial writes. Every figure within its step; the base refuses each.
3. **The ten rows of decision N-737 (c).** An earlier review (`review-dv`, its folder is named in the header; the probe is `probes/review_dv.rs`, the rows are in its second read's tables under `r2/`) found ten Shells that were right before law M and are refused since: by its names, the whole Draft at a wall of 0.05; `twocorner` at 0.05, 1 and 5.9; `outward` at 11.9; `cutstep` at 5.9 and 9.9; `chamfercorner` at 5.9 and 11.9; `large` at 5000. For each, on the base and on the trial: built and within its step against the figure by hand, or refused. Say how many of the ten the branch recovers. One that is built and wrong is a finding.
4. **Each check, from both sides, on stocks of your own.** For A, B, C and D: a part just inside what the check admits (built, at the figure by hand) and one just outside (declined and refused in law M's words; never built). Then one step to the side of the engineer's own fault: parts where one panel comes apart into two nearly parallel pieces (an L, a U, a T and a cross with two and with three chamfers; a wall at, just under and just over the thickness where an arm fills; pockets of 12 and 10 mm, of 12 and 11.999, of 12 and 12), each where it is drawn and placed far out. A wrong figure is a finding; a refusal of a part the base builds right is a finding.
5. **Law M's first rule, on parts a person makes.** Thirty parts of your own (an L, a T and a U with chamfers, a stepped block with a Draft, a plate with a pocket and a sloping rib, bosses, a notch), each turned 17°, 45° and 90° about each axis, mirrored, at scales 0.1, 1 and 10, where drawn, 1 km and 100 km out: the same outcome as unturned and the figure within its step. Every reading outside its step is built on the base too: the same figure there goes in the list apart, anything else is a finding. An entry that a turn moves from built to refused is listed. **And the picks:** on five recovered parts placed 1 km out, a Hole on a face of the cavity and a Chamfer on an edge of the opening after the Shell: each lands where it was picked (the figure by hand) on the trial.
6. **The sweep's misses, against the base.** From the engineer's `t2-final-outside.tsv` (438 rows; in its folder), forty of your choosing that include ten of the 106 with no pair, the three of the T with one chamfer and ten of the 93: built by you on the base and on the trial. The same figure on both goes in the list apart; a figure the base does not write is a finding.
7. **In the window.** Hidden windows of the trial and of the base. A recovered part (the L with a 16 mm arm, a 2 mm Chamfer and a Shell of 8.5 mm: 53,960.5 mm³ by its planes): on the base the refusal, on the trial the body; the tree, the status bar and the Properties lines word for word. A document saved by the base with that refused Shell, opened on the trial: it builds, nothing else is lost, and saving it again changes nothing in the file. Typing a wall that closes the opening: the refusal, and its sentence is law M's; typing the old wall back: the body again. Undo and Redo across both. While a recovered Shell builds: what is shown before the answer, and that it is not a wrong body.
8. **The take-outs,** each alone, restored after: each of the four constructions out (which entries go back to refused); each check out (A's equal depth, B's concurrence, C's closed sides, D's bound by its supports); the test for distinct directions of the last commits; the limit on recovery before placement; the late refusal after closure (`topo_far.rs`). For each: which test is red, with its panic line; restored, green. Say plainly which take-out no test of a document catches, and whether a document can be made that would.
9. **Nothing else moves.** Twenty Shells that the base builds, of your choosing: the same on the trial to the bit (volume, area, centre, steps, route, sentence). The engine's `shell_flat` and `shell_far`; the model's `shell_mitres`, `topo_sections`, `topo_far`, `shell_documents`, `shell_walls`, `shell_corners`, `chamfer_runs` and `every_tracked_part_round_trips`; `tools/gate/volumes.sh`; the demos that use a Shell (`v0.4`, `v0.6`, `v0.9`, `v0.14`, `v0.16`, `v0.21`, `v0.23`, `v0.26`, `v0.27`, `v0.28`) with `tools/gate/demos.sh`. The engine's whole crate is the engineer's and the node's.
10. **Cost.** Twenty Shells from triangles on both trees, and twenty recovered ones on the trial, in CPU time and not on the clock.
11. **Can the code be kept.** Read the five files. Is each construction entered only through its check, and is the check said where it stands? Any tolerance widened (the contact tolerance stays 1e-8 mm)? Any tracing or trial switch left? Any place where an axis is assumed (the trials this came from were axis-aligned)? Are the tests' hand figures computed in the test from the dimensions, and the entries generated from lists, as ruled, or written down?
12. **For the changelog.** The engineer's example, built by you: the L of item 7, what Properties writes for it, and what is still refused.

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

Your last message, whole, and the same text as `report.md` in your folder, written as you go. The verdict first. Then each finding with the smallest part that shows it, what both trees show and the figure by hand. Then the list apart (the base's own faults). Then items 1 to 12 in order with their counts, each take-out with its panic line, every run with its start from `date`, exit, counts and seconds, every window with how it was ended, the probes you did not run and why, and that both worktrees are clean at their heads and nothing of yours is running.
