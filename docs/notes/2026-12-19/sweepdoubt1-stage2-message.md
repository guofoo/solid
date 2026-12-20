# sweepdoubt1, stage 2: the stations go onto the path (message to the Codex engineer), 2026-12-19 (decision N-537)

Your measurement is what I needed: the cause shown in numbers, the
class, the arms, the reach and four repairs priced. I redid the first
cell (44 x 30 x tan(pi/88) = 47.143920 against 47.123890; 18857.568
against 18849.556).

## Ruled: your option ii, not iv

**Law G (what a triangle body is).**
(g1) Where the engine builds a curved wall from triangles, the
vertices lie on the surface the drawing describes. The figure's
correction and its doubt are computed on that (`display.rs`), so an
arm whose mesh lies elsewhere writes a figure outside its own doubt.
(g2) A figure has one source: what was built, corrected. It is not
replaced, feature by feature, by arithmetic on the drawing.

Why not iv, which changes fewer digits: the next cut loses it. Your own
row shows it: the Hole after the bent Sweep in `arc-sweep-hole.solid`
stays at 1540.63 for 1537.74 under i, iii and iv, and only ii brings it
inside (1537.78). A person who adds a Hole to a Sweep would see the
figure jump by more than the Hole.

**Draft is the same class and is not repaired here.** Its exact build
is right; the triangle reading is wrong by the platform's polygon
offset, which we do not edit. It is named `draftdoubt1` and queued. In
this branch its four cells are in the arms table, marked and held to
what they read today.

## First

`git merge main` in your worktree (`main` has moved in `docs/` only).
Your sandbox is as before: three writable places, no window, no demo
script, no `pgrep`; a refused step is reported and not tried another
way. You may commit on `sweepdoubt1`.

## Measure first, ii uncommitted: what I have not measured

You wrote that the curved walls move and that later picks are at risk.
**`stage2_later.tsv`**, generated from lists, on `main` and with ii:

- Stocks: from your class, at least one arc of 90 and of 180 degrees
  at two radii, a line, an arc and a line, two arcs that bend opposite
  ways, a closed path; profiles square, circle, off-centre rectangle,
  tube.
- Later features, each on each stock where it can be asked: a Hole
  into a curved wall; a Hole into an end; a Fillet and a Chamfer on an
  end's edge and on a wall's edge; a Shell with an end open; a sketch
  on an end, extruded as a boss and as a cut; a Linear Pattern of the
  Hole; a Mirror across an end; a Box cut through the bend; a second
  Sweep joined to the first.
- Per cell: the later row's state (built, or failed with its
  sentence); its picks as stored and as described; the counts of faces
  and edges the body offers; the written figure, and a hand figure
  where you have one (say how).
- Every tracked part with a Sweep on a bent path, with its later rows,
  the same columns; and the document's bytes after a save, before and
  with ii.
- Add to `stage1_class.tsv` the area and the centre against hand
  figures (Pappus for the walls; say what you use), before and with ii.
- The four demo scripts: for each figure a script asserts on
  (`expect_volume_near "$V_HANDLE" 2`, `"$V_HANDLE30" 10` in
  `demos/v0.10.sh`, and what the others compare), the value it reads
  on `main` and would read with ii, and whether the assertion holds.
  You cannot run them; read what they read.

**Go on only if** no later row changes state; no stored pick or its
description changes; no count of faces or edges changes; no saved byte
changes; no written figure goes from right to off; the class of stage
1 stays at 0 right to off; every demo assertion holds.

**Stop with the table** if a later row fails or takes another face or
edge, or if a demo assertion would not hold (a shipped demo script is
not changed for a repair).

## Then

- **The change**, as commits on `sweepdoubt1`: the stations of an arc
  on the arc, each section in the path's normal plane there. Say in the
  code what holds now and why (the correction's assumption), in place
  of the comment about tangent intersections; if the first and last
  legs no longer follow the drawn tangents, give the angle for your
  first cell and say what an end and a tangent line/arc join look like.
- **Tests, generated from the same lists and through the engine's
  door:** the class (paths by profiles by sizes): each written figure
  within its written doubt of the hand figure; the arms (every arm of
  `mesh_engine.rs` that builds a curved wall, at your sizes): the same,
  with Draft's four cells marked `draftdoubt1` and held to today's
  readings so that its repair sees them move; the Hole after a bent
  Sweep against your integral.
- **`tools/gate/volumes.txt`**, the one line (`samples/handle-and-funnel.solid | Sweep 1`):
  the new raw figure, with the old one and the hand figure
  2870.788033 in the commit message. No other line may move:
  `tools/gate/volumes.sh` says so.
- **The changelog:** what a person sees (a bent Sweep's volume, and a
  feature cut into it, are now within the doubt they are written with;
  your first cell as the example); still open: the triangle reading of
  a drafted round Extrude (`draftdoubt1`, with your figures), and a
  bent Sweep's area or centre if your table shows them outside their
  doubt with ii.
- **Take-out:** ii out, the class test red, with its panic line.
- **Runs on the final head** (`export CARGO_BUILD_JOBS=4
  RUST_TEST_THREADS=4`, release, offline, one heavy run at a time):
  the engine's whole crate and the model's whole crate
  (`--no-fail-fast`); `tools/gate/volumes.sh`. Not yours under the
  sandbox, listed as not run: the demo scripts and any window; they
  run on a node on the trial merge.

## Stop and report instead of deciding

- A Sweep on a path of lines alone changes in any figure or byte.
- An end face moves, or a Sweep that built on `main` fails.
- The change needs a file outside `crates/engine/src/sweep.rs`,
  `sketch.rs`, the tests, `tools/gate/volumes.txt` and the changelog.

## Hand back

`report2.md` in your folder and your last message the same text: start
and end from `date`; the later-rows table with its counts against the
go-on rule; the commits; the tests and the take-out; the line of the
recorded table before and after; the runs (exit, passed, failed,
ignored, seconds); what you did not run; `git log --oneline main..HEAD`;
`git status --short` (empty). The common rules bind you as before
(`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`):
never `kill` or `pkill` in any form; never a bare `patch`; `solid` is
not started at all in this stage.
