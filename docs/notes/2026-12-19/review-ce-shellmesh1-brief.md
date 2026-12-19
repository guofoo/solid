# Review CE: `shellmesh1` at `c06b16f3` (a Shell with several faces open, the cavity built in one piece). The brief, 2026-12-19 (decision N-486)

You are a reviewer. You wrote none of this code and you start without its
author's context. Read the common rules first
(`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`), then
this brief, whole.

- **Branch** `shellmesh1`, head `c06b16f3`, three commits on `c2cd7817`:
  `e85ef069` (the construction), `3762f0e6` (the tests), `c06b16f3` (the
  changelog). Four files: `crates/engine/src/shell.rs`,
  `crates/engine/tests/shell_openings.rs`, `crates/engine/tests/finish.rs`,
  `CHANGELOG.md`.
- **Worktree for reading and building:**
  `/Users/edwardtan/git/solid-new/.worktrees/new/meshS`. Change no source
  there and commit nothing; a probe of yours lives in your folder or is
  taken out again; `git status --short` is empty when you finish.
  `main` for comparison: build it in a copy of your own under your
  folder (`git worktree` is not yours to use; `git archive main | tar -x`
  into your folder, with a link `mp` beside it as the worktree has, is).
- **Your folder** (named in the lines that came with this brief): the
  engineer's report (`report2.md`), its tables (`stage2_direct.tsv`, 412
  rows; `stage2_layers.tsv`; `stage2_inventory.tsv`; `takeout_matrix.tsv`)
  and the stage 1 report are copied there. Your report and your files go
  there, and nowhere else outside the worktree.

## What was found and ruled

On `main` a Shell with two or more faces open, on a body that has no
exact form, is built by a Boolean of sweeps, one per wall
(`shell.rs::wall_layers`). A measurement (stage 1) found 170 such Shells
that come out wrong, all from the platform's triangle Boolean on
coincident planes: an opening covered, a wall at the wrong thickness, the
stock left solid, a double sheet. The platform is not ours to change.

**Law M.** (a) The two ends of a proved prism, and any of the six faces
of a proved rectangular block, may be opened with the cavity built
directly, in one piece; the tool runs past every opened face by the
wall; what `prism` refused before it still refuses (the narrow neck of
`demos/v0.21.sh` keeps its two cavities, "about 4104 mm3"). (b) What
still takes `wall_layers` is counted and not changed.

The engineer reports: of 206 cases on each of two routes, 203 right, 3
refused (a 120 km block with 0.05 and 0.057 mm walls), none wrong; seven
uses of `wall_layers` left across four shapes, none wrong by volume; its
take-out red on content.

## The question, put exactly

Does the branch at `c06b16f3` lose work, or write a wrong part or
number, that `main` does not? And is the class closed: is any of the 170
still wrong, or wrong in a new way?

Faults of `main`'s that you meet on the way are recorded with their
steps and marked as `main`'s; they do not make the read unclean.

## What to do

1. **Replay.** At least 30 of the 170 from `stage2_direct.tsv`, spread
   over the seven mechanisms and the three scans, on `main` and on the
   head, by a probe of your own: the volume and the area against a
   figure by hand (a block of sides a, b, c with wall t: the cavity's
   side on an axis is the side less t for each closed face on that axis),
   each wall's thickness measured, the body closed.
2. **Take-out.** `e85ef069` reversed in your copy: the tests of
   `3762f0e6` fail on content. The panic lines.
3. **One step to the side.** Each with the figure by hand and the figure
   that came, on `main` and on the head.
   - (a) **Curved bodies.** The engineer's first trace showed a faceted
     preview taking the place of the exact result for a rounded tube; it
     says it put that right. `exact_shell` now takes a body for planar if
     `known_planar(solid)` or if, with more than one opening, every face
     of its display mesh has a normal. Find a body where that is wrong: a
     cylinder, a rounded tube, a Revolve, a Loft with curved sides, a
     block with one Fillet, an arc so shallow that its facets are one
     flat face, an imported body whose flat faces are splines; one, two
     and three openings. On the head the route and the written figure are
     `main`'s.
   - (b) **Nearly a block, nearly a prism.** `block_cavity` takes a
     triangle as lying on a face when its normal agrees with an axis
     within 1e-12. A block with one face turned by 1e-13, 1e-12, 1e-11,
     1e-9, 1e-6 and 1e-3 degree; a prism whose two ends are that far from
     parallel; a block turned in space by an angle that is no multiple of
     anything (the engineer has one turned block). Each is right or
     refused or built as on `main`: never wrong, and never right on one
     side of the threshold and wrong on the other.
   - (c) **Which faces.** All six open; five (a plate); two opposite (a
     tube); three that share a corner; the same face picked twice; a face
     whose triangles are in two groups. What is said when nothing would
     be left.
   - (d) **The wall.** t at half the smallest side, just under and just
     over; t of 1e-6; a block of 120 km with a 0.05 mm wall: is "Try a
     thinner wall" true there, and what would be.
   - (e) **Prisms.** An L, a concave outline, a prism with a hole through
     it, a notch narrower than twice the wall (it must refuse or keep its
     separate cavities as before); open at one end, at both.
   - (f) **What stands on the Shell: the probe that matters most.** A
     part saved by `main` with a Shell on a block with two or three faces
     open and then a Fillet, a Chamfer, a Hole or a Cut on an inner edge
     or an inner face, and a Sketch on an inner face; a Pattern and a
     Mirror of such a body. Opened on the head: every row builds, on the
     same edge and face, to the same figure; opening changes no byte and
     Save writes the same bytes. A row that says its pick is gone is a
     loss of work.
   - (g) The preview and the last answer are one solid (the display
     triangles against the built body) in ten cases.
   - (h) Cost in CPU or counts, not the clock: the heaviest case on
     `main` and on the head.
   - (i) Every tracked part with a Shell (the model's own scan): each
     row's state and volume on `main` and on the head.
4. **Runs** (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`; offline;
   release; one heavy run at a time):
   `cargo test --release --offline -p solid-engine --no-fail-fast`;
   `cargo test --release --offline -p solid-model --test volumes --test named_files --test sketch_file_roundtrip`;
   the seven guards
   (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
   `cargo build --release --offline -p solid -p solid-remote-client`;
   `tools/gate/volumes.sh`; `tools/gate/demos.sh`.
5. **One hidden window** on the head: a block shelled with three faces
   open, its volume on the bar against the hand figure; then (f)'s part
   opened by its path.

## Rules of the house that bind you

- The app's binary has no `--help`: a bare `solid`, `solid --help` or an
  unknown flag opens a real window on the owner's screen. Start it only
  hidden and private: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path,
  `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of your own. End each with the
  remote client's `quit`. Never `kill` or `pkill` a window. Never Open,
  Import STEP, Save As or an Export; never Save on a document without a
  path.
- Never a bare `patch` (it is an alias that fetches from the network):
  `git apply` or `/usr/bin/patch`.
- Nothing under `../mp` or `../solid` is edited. No install. No push.
- A wait is for something observed, never a sleep.
- **Run every command in the foreground and wait for it in the same
  turn;** a long run is one command with its output sent to a file in
  your folder.

## Hand back

`report.md` in your folder, and your last message the same text. First
line: "Clean" or "Not clean" and why, in one sentence, on the question
above. Then: the findings (each with its document, the steps, the figure
by hand, the figure that came, and whether `main` has it); what held; the
take-out's panic lines; probes (a) to (i) one by one; the runs (exit,
passed, failed, ignored, seconds); the windows started and each ended
with `quit`; every probe you did not run and why; `git status --short`
of the worktree (empty). Times from `date`.
