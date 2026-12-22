# Review DD: `chamfersize1` round 8, a Chamfer the kernel refuses at Size is built by a chain of four links (brief, 2026-12-22, decision N-659)

You are a reviewer on a Rust CAD application (`solid`, on Makepad). You wrote none of this
code and you start without its author's context. You change nothing on the branch: what you
take out to see a test fail you put back, and both trees are clean when you end.

## What is reviewed

Two worktrees. `reviewS` is the trial `581b9b6e`: `main` with the branch `chamfersize1` at
`f8adcb64`. `reviewSm` is `main` (`a74094ab`), the tree before. Round 8 is five commits,
`git log e8f9239a..f8adcb64`: two under `vendor/csg_brep_model` (`2ddead93`, `f8adcb64`) and
three in the engine and the model (`d1273ef8`, `2544f4d4`, `17ae46f6`).

The branch's story. The kernel's exact Chamfer keeps its Size only where the two faces meet
at one angle along the edge; where the angle varies it refuses. The branch builds such a
Chamfer in triangles and says "about". Three reads by one reviewer found it failing or
cutting fewer edges near the Size that just fits. Round 8 was ruled as a chain
(`chamfer_chain`, `crates/engine/src/mesh_engine.rs`):

1. exact at Size;
2. triangles at Size, cut on the kernel's own triangles of the body before the Chamfer, and
   returned only if the whole run of edges is cut (`cuts_whole_run`);
3. the kernel's own rolling-ball build, as `main` built before it kept Size, asked for by
   name, written "about" with an allowance (`as_before_allowance`); only for the first of
   `CHAMFER_SIZE_REFUSALS`, the varying angle;
4. failure, after which the caller builds the plain triangles as `main` does where its exact
   Chamfer fails.

Notes, in your worktree under `docs/notes/2026-12-20/` unless said otherwise. Read in this
order:

1. `review-cu-chamfersize1-report3.md`, with `review-cu-chamfersize1-evidence3/`: the third
   read, not clean near the fit. Its parts and scripts may be reused.
2. `chamfersize1-round8-message.md`: what was asked of round 8.
3. `architect-read-chamfersize1-round8-facade.md`, and `architect-read-chamfersize1-f8adcb64.md`
   in `notes/` of your folder: my reads of the two facade commits. You need not repeat
   them; say so if you find one wrong.
4. `chamfersize1-round8-report-opus.md` in `notes/` of your folder: what the engineer says
   it did. Read it last and believe none of it until you have seen it.

## What to do, in this order

1. **The third read's finding, replayed.** The Loft and the leaning Loft with the 2 mm
   Fillet at Size 1.95, 1.97 and 1.99, picked on the side, the bottom and the arc; a part
   that `main` saved at 1.95, opened on the trial; the same turned and scaled by 2.3. On each:
   the Chamfer is built, every edge of its run is cut, and the truth is inside the written
   figure.
2. **The two laws, on a table of your own.** "The Chamfer fails only where the build before
   this version failed", and "a figure that is not exact has the truth inside it". Not the
   engineer's rows: at least three kinds of stock it did not measure (for instance a Sweep's
   edge beside a Fillet, a Revolve's rim, a drafted extrusion, a Loft between circles), Sizes
   from half the fit to 0.9999 of it, three scales, two places. For each row, on `reviewSm`
   and on `reviewS`: the route (exact, link 2, link 3, link 4 or failed), whether every edge
   of the run is cut, and the written volume and its doubt against a hand figure, or against
   `main`'s exact volume where `main` is exact. Count three things: failed where `main`
   builds, fewer edges than the run, truth outside the figure.
3. **Link 3's allowance, attacked.** It is `|removed| · max(1, 1.5·T_hi − 1, 1 − 0.5·T_lo)`
   with `T = tan²(a/2)` over the least and the most of the sampled angles. The argument is
   exact on flat faces and allows half as much again for the run's bend and its ends. Try
   to put the truth outside: faces that are not flat (a cylinder against a cone, a Fillet
   against a draft), an angle that swings between the samples, a short edge with long ends,
   an angle near 170° and one near 30°. The truth at Size is yours to construct (the exact
   Chamfer of a constant-angle neighbour, or a fine cut). Report the largest share of the
   allowance used, for link 3 and for link 2. The engineer's own finding 1 is a link 2 row
   that cuts 12% too much, inside the allowance and pinned in `KNOWN_OVER` at 15%.
4. **Take-outs.** At least T2 (`cuts_whole_run` made true), T4 (the allowance cut back to
   `removed`), T8 (link 3 let through for every refusal) and the facade's F1 and F2, each
   alone, red on a named test, restored, green.
5. **The other refusals.** For each of `CHAMFER_SIZE_REFUSALS` after the first, a real
   document that meets it: what the trial builds and what `main` builds. Any that `main`
   builds and the trial fails is a finding.
6. **Moved bodies.** The kernel's normals are carried through Placed, Mirror and Pattern
   (`moved`, `mesh_engine.rs`). A chamfered body mirrored, patterned, turned and placed far
   out (1e5 and 1e7 mm): its figure against so many times the single body's.
7. **Saved parts.** Every tracked part with a Chamfer builds on the trial as on `main` (the
   engineer counts 237 parts and no line of difference). Compare them your own way; the
   whole set if four threads allow it, a sample of forty if not, and say which.
8. **The words.** The changelog's sentences on the trial about this Chamfer (the saved-part
   passage and its bullet under "Still open") and the sentence of `CHAMFER_AS_BEFORE`, each
   against the build: is "set back by less than its size where its faces meet at more than
   a right angle, and by more where they meet at less" true at 60° and at 135°?

## Runs

Each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one cargo command at a
time. Owed: the engine's `chamfer_size`, the model's `chamfer_runs`, the facade's
`chamfer_size` and its lib tests `chamfer_verdict_tests`. Not owed, and not to be run: the
whole crates (they run on another machine), the app's tests, any window. A program you
write to measure keeps to four threads. An exact build is asked with
`MeshEngine::build_within` and 120 s of CPU.

In this shell `patch` is an alias that fetches from the network: use `git apply` or
`/usr/bin/patch`. A saved part of yours is named `.solid.unchecked`.

## The report

`report.md` in your folder, and the same text as your last message. Its first line is
`Clean` or `Not clean`. It is clean when no Chamfer fails where `main` builds, no edge of a
run is left sharp without the words saying so, and no truth is outside its figure. Then:
your findings first; items 1 to 8 with the tables beside the report; each take-out with its
panic line; every run with its start from `date`, exit, counts and seconds; every probe you
did not run; both `git status --short`.
