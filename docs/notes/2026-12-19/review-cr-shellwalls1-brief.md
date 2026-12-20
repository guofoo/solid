# Review CR: shellwalls1 (`1d1879a0`) on its trial with today's main (brief for a fresh reviewer of another kind than its engineer), 2026-12-19 (decision N-578)

You wrote none of this code and start without its author's context.
Read the common rules (the copy in your folder, `notes/common-rules.md`),
rows N-536, N-548, N-559, N-570, N-571 and N-578 of `docs/DECISIONS.md`,
and the engineer's last report with its scoring files
(`docs/notes/2026-12-19/shellwalls1-commit-round-report-codex.md`,
`shellwalls1-commit-round-evidence/`). The earlier stages are beside
them (`shellwalls1-…`, `shellsolid1-…`) if you want the history.

## What is read

The trial named in the lines above this brief: today's `main` merged
with `shellwalls1` (`1d1879a0`), no conflict. Against `main` it changes
twelve files, none under `vendor/` or `app/`:

- `crates/engine/src/shell.rs`, `mesh_engine.rs` (the Shell from
  triangles now has three constructions: direct, difference, sampled);
- `crates/engine/src/shell/direct/{mod,convex,cells}.rs` (**A2**, new,
  494 lines): on flat stock the hollow body is built directly, from
  the two sets of supporting planes of a convex stock (up to 32) or
  from the cells between the wall coordinates of a right-angled one;
- `crates/engine/src/shell/verify.rs` (**V5**, new): what the older
  constructions return is checked: against an independent inset where
  there is one, else by sampled distances to the kept walls; a body
  that is not closed, has no material or shows no removal above 1e-10
  of the stock is refused with "The shell did not leave the requested
  walls and cavity. Try another thickness.";
- `crates/engine/src/shell/seams.rs`, `crates/engine/tests/shell_flat/`
  (three files), `crates/model/tests/shell_walls.rs`, `CHANGELOG.md`.

**The faults it repairs** are all in a Shell built from triangles
(the command's first answer, and the only answer for a body with no
exact form), shown with no word on `main`:

| Shell | `main` writes | the branch | by hand |
|---|---:|---:|---:|
| Box 100000000 × 120000001 × 60000000 mm, wall 0.06, open at +X and both Y ends | about 430000000000000 | about 1900000000000000 | 1872000014735999.99 |
| Block 80 × 60 × 40 with its four top edges chamfered 1 mm, wall 1, bottom open | about 192000 (the block, solid) | about 17000 | 17025.141 |
| Slab 1 km square, 10 m high, wall 0.05, open at the top and one side | about 51580000000 | about 51500000000 | 51499992450 |

Work each hand figure out yourself; the third column's coarse steps
are a known fault of the writing, not of the body (below).

## What to do

1. **The three by your own steps**, in hidden windows of `main` and of
   the trial where the sizes allow a window, else through the engine's
   door: the body's raw volume and area, what Properties writes word
   for word on the first answer and on the final one, and whether the
   opening is open and every wall there (measure the inner wall at
   sample points: it lies the wall's thickness inside).
2. **Take-outs, each alone, restored after:** A2 out (the direct
   construction not tried); V5 and the volume check out. The named
   tests of `shell_flat` and `shell_walls` red, with panic lines.
3. **One step to the side.** The engineer's tables are 4,368 flat
   recipes and 1,568 plane controls. Go where they did not:
   - *A right Shell now refused or changed.* Flat stocks of your own:
     an L, a T, a U and a comb of ten teeth; a block with a through
     slot; a prism of 33 and of 40 sides (over the 32 planes); a wedge
     and a drafted extrusion; a box turned 30 degrees about two axes;
     two boxes joined by a Union; a box after a Cut; a face split in
     two coplanar pieces. One to five openings, opposite and adjacent,
     and every face open. Walls from 0.001 to just under half the
     least width, and at half and over. Each built body against your
     hand volume and area. **A Shell that was right on `main` and is
     refused, wrong or outside its written step on the trial is a
     finding; so is a Shell the trial shows that is not the part**
     (a wall missing, an opening covered, the stock left solid).
   - *Later features.* Thirty documents saved by `main` with a Shell
     from triangles and a later Fillet, Chamfer, Hole, Cut, Pattern
     or sketch on one of its faces: on the trial every stored pick
     resolves to the same face or edge, nothing reads "is gone", the
     file saves byte for byte. The direct body has other triangles
     than the cut one had.
   - *The exact answer.* Twenty Shells that are exact on `main`:
     exact on the trial, the same figures.
   - *The tracked parts:* every Shell among them, first and final
     answer, route, figures and shown text on both builds. The final
     answers must be the same. Say what the first answers do.
   - *The sentence.* Make "The shell did not leave the requested
     walls and cavity. Try another thickness." appear in three ways.
     Is it true of each? Where `main` said "The shell must leave a
     cavity and some material. Reduce its thickness." and the trial
     now says the new sentence, which is the truer advice?
   - *Cost.* CPU seconds (user and system of the process, no clock)
     of the first answer on `main` and on the trial for a comb of
     forty teeth and a prism of 32 sides.
4. **The changelog against the build.** The branch replaces an entry
   of the same unreleased version ("Thin walls with several faces
   open") with "Shell on flat faces" and shortens the `shellsay1`
   line. Try each sentence of the new entry and each example of its
   still-open list. Then the sentences that were dropped: are they
   still true on the trial (a rectangular block with any combination
   of faces open; a straight prism with both ends open; walls of 0.05
   and 0.057 mm refused on the 120 km block; 0.05 refused and 0.06
   built with three faces open), and is anything a person should
   know no longer said?
5. **Runs,** one at a time, release, offline, four threads: the
   engine's whole crate; the model's whole crate (`--no-fail-fast`);
   the seven guards
   (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
   `tools/gate/volumes.sh`; and with `tools/gate/demos.sh` the demos
   that make a Shell or open a part with one: v0.4, v0.6, v0.9, v0.14,
   v0.16, v0.21, v0.23, v0.26, v0.28. One test of the model's crate,
   `exact_profiles`' resized pillow blocks, goes red on a busy machine
   on `main` too ("the exact build timed out", decision N-577): if you
   meet it, rerun that binary alone on both builds and report both.
   Not yours: the app's whole crate and the other demos.

## Decided, not a finding by itself

- The step a figure from triangles is written to can be large (406
  cells with a step over a tenth of the volume; `coarsestep1`), and
  the doubt of a flat body from triangles (`flatdoubt1`).
- A thin spot on a curved part that the checks miss (`shellcurve1`),
  an exact Shell with a wrong volume after rounding four top edges
  (`shellmass1`), a bevel dropped on the history plate (`shelldrop1`),
  an edge that bows by 0.001 mm shelled as straight (`shallowarc1`):
  each is in the changelog's still-open list or in work.
- Shell refusing an opening with a narrow bevel around it (the
  changelog's example of 134.615 mm³): refused, not shown wrong.
- 33 older rows that miss 1e-6 in raw volume at a billion millimetres.

## Rules

Your two worktrees are yours to build and run in; you commit nothing,
and a private change for a probe is put back (`git checkout -- <file>`).
The app is started only hidden (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`,
a file path, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` under your
folder) and ended with the remote client's `quit`; never `kill` or
`pkill` in any form, signal 0 included, and never a window script
under `timeout`. The `solid` binary has no `--help`: `solid --help`,
`solid` alone or an unknown flag opens a real window on the owner's
screen. Never Open, Import STEP, Save As, Export STL or Export STEP on
a window, and never Save a document without a path. The window's
`settled` answer can be true while a worker is still computing: read
a figure "at rest" by watching it until it stops changing, with a
bound. A part you keep is named `.solid.unchecked`. `patch` in this
shell is an alias that fetches from the network: use `git apply` or
`/usr/bin/patch`. Every cargo command and every program you write
yourself keeps to four threads. Nothing is pushed or published.

## Hand back

`report.md` in your folder and as your last message. First line
`Clean` or `Not clean — …`: clean means no loss of work and no wrong
part or number (N-101). Then: the three replays with your hand
figures; the take-outs with panic lines; your steps to the side with
counts; the changelog; "`main` has it too", apart; the runs with exit,
passed, failed, ignored, seconds; times from `date`; every probe you
did not run.
