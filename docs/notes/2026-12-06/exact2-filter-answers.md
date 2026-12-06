# exact2, the filter (`0059c7b8`): five answers from its engineer, and what was ruled (01:07)

Asked at about 01:03, before any review, the five questions of `../2026-12-05/exact2-handback-3.md`.

## The answers, as received (about 01:05)

exact2: the filter (0059c7b8), five answers, read from the code. The answer to (a) is a fault of mine.

a. The filter runs in `solve_using`'s refusal branch, so every refused solve runs it:
- edits (dimension, relation, drawing, trim);
- inspections, including `sketch_state` and the drag preview (`drag_pose` → `inspect`/`inspect_drag_holding`);
- opening (`solve_stored`, legacy);
- the part-reference rebuild.

It runs on the caller's thread. The sketch worker takes only dimension edits and drawing commits of sketches with 64 or more rows or curves. Relations (dimensions.rs, `sketch_constrain_many`), small sketches and drags run on the UI thread. So the channel's Horizontal costs 33 solves, about 5 s of CPU, on the UI thread, and my comment saying "never the UI thread" is false. A drag that keeps being refused runs the filter on every move. That happens only when the sketch's own solve fails; "could not reach" returns earlier and does not run it.

b. Bound, with n unsatisfied rows and k named:
- the search by halves: about 2k·log2(n/k) + 2k solves, at most about 2n;
- if a stall misleads it: the same again, each test up to two solves;
- the final pass: up to 2k² solves.

Each solve covers up to all N rows and runs up to 100 iterations (20 in the search). There is no cap, and nothing is said when it takes long.

c. The moved pose: every point with no Fix row, not held and not the origin moves by x + 0.001·(1 + i mod 3) mm and y + 0.001·(1 + i mod 5) mm, where i is the point's index. There is no randomness, so the sentence is the same on every run. Across machines it is as deterministic as the solve itself.

d. The judge cases I know: the knob's 12- without Angle 4, and the clevis 8+ and 6- (3 files each). I did not count every cell. The person gets the filter's set. Yes, the filter could name a set that an edit's own solve would meet. That is untested.

e. Thrown-away trials: cost only. Nothing branches on the list, except that the part-reference rebuild picks its sentence from it.

## What was ruled (decision N-126)

- The repair merges apart from the filter: branch `exact2a` at the first head `be062280`,
  merged with `main` (`e8ed997d`) by the engineer, then its runs, then reviewer Z. The
  branch `exact2` stays at `0059c7b8`.
- The filter gets a round of its own after that, held to F1 (the edit's own solve is the
  judge, or the unfiltered list is given), F2 (only a refused edit whose sentence a person
  reads asks for it; zero filter solves on inspections, drags, trials, opening, by a
  counting test) and F3 (a cap counted in solver work; small on the UI thread; the route
  of relations and Trims of large sketches to the sketch worker costed before it is built).
- At about 01:06 the engineer reported: `exact2a` made; its merge of `main` begun; conflicts in
  `solver.rs` (main's per-relation rows against its `build_merged`: mechanical) and in
  `tools/gate/volumes.txt`; the earlier merge into `exact2` was aborted and never
  committed; no test on `exact2a` expects a filtered sentence.
