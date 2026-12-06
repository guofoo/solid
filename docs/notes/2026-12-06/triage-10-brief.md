# Triage of by-hand 10's wrong numbers: are they this release's? (read-only diagnosis)

To a fresh engineer. You are an engineer on "Solid", a SolidWorks-class 3D CAD application
in Rust on the Makepad framework. A designer's session on the candidate of v0.34.1 found two
wrong numbers and one wrong refusal. The tag is already held for another fault; whether
these hold it too depends on facts you are to find. **You repair nothing and commit
nothing.** You diagnose, by running.

Read first: /Users/edwardtan/git/solid-new/AGENTS.md , decision N-125 in
/Users/edwardtan/git/solid-new/docs/DECISIONS.md (a point release is held for a wrong
number it brings or that lies in what it says it repairs; one the last tag already has is
listed and leads the next batch), and the designer's notes:
/Users/edwardtan/git/solid-new/docs/notes/2026-12-06/by-hand-10/by-hand-10.md (lines 24, 35
and 92 are your three cases; its parts are in `parts/` beside it).

## The three cases, each with the same four questions

For each: **(i)** does it reproduce on the candidate, by the designer's steps; **(ii)**
does the build of the tag v0.34 do the same (same number, same words), and if not, which
of the frozen builds between them is the first to do it; **(iii)** the cause, shown by
running (a log line, a small probe, a test in a private copy), in two sentences, with the
file and line; **(iv)** what the v0.34.1 entry of the CHANGELOG (in your worktree) claims
that it contradicts, if anything, quoted.

**1. Through All writes 23119.999 for 23120.** `parts/box-throughall-23119.999.solid`: a
box 40 x 20 x 30, a 2 x 22 rectangle sketched on a face, Extrude Cut, Through All:
"23119.999"; the same cut Blind 20 or 30 reads 23120 (by hand 24000 - 880). Is the built
body wrong (a face of the cut misplaced: by how much, which face, why does Through All
differ from Blind) or is the body right and the number written wrong (then: the body's
volume to twelve digits, the bound the window used, and why it wrote a digit the bound
does not bear)? The changelog's section "The digits a body can bear" is this release's
claim about what the window writes. Go one step to the side: three more Through All cuts
of your own (another face, a round cut, a cut through a part that is not a box) against
hand figures: how wide is it?

**2. The Edges panel's length.** `parts/clamp.solid` (a clamp ring, a 2 mm slit through
it): select Chamfer 1, press Edges: "Picked: 2 edges, 60.829 mm in all" where each rim is
20 pi less the slit's arc = 60.829 mm, so 121.66 in all; take one rim out: "Picked: 1 edge,
14.706 mm in all" for a rim 60.829 long; the hover line reads "Edge between Extrude 1 and
Extrude 2, 14.706 mm". Both rims are chamfered and the volume is right, so the question is
the length: where is it computed, what is 14.706 (one piece of a rim the kernel holds in
several?), and **is that length used for anything but the words** (any refusal, any choice
of edges, any size check of a Fillet or Chamfer)? If it decides something, say what.

**3. A Tangent refused as redundant that is not.** Notes line 35: in a sketch, a line drawn
with its ends snapped onto two circles' tops so that it lies exactly tangent; Tangent,
line then circle: "The relation is redundant. The sketch already holds it." No Tangent is
in the relations list and the freedoms stay 6. Then "the next clicks went out of step" and
a Tangent between the two circles was added. Make the smallest sketch that does it
(through the document's commands in a test, or on the hidden window). Which test answers
"redundant" (and why it is wrong at a pose that happens to satisfy the relation), and
what state the Tangent tool is left in after that refusal. This release changed Tangent
(Tangent at a point, file version 45, the branch `trim2`): is the false "redundant" its
doing or older?

## What you have

- Your worktree, for reading and for private probes: /Users/edwardtan/git/solid-new/.worktrees/v017
  (detached at the candidate's commit fbd91829; nothing is committed there and no tracked
  file is left changed when you finish: `git status --short` empty). Build there if a probe
  needs it (`CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`).
- Your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/triage10 (make it;
  copies of parts, logs, probes).
- Frozen builds, each a folder with `solid` and `solid-remote`, under
  /private/tmp/claude-501/s/283008210176/scratchpad/ :
  `main-bin-bc746045` (the candidate); `reviewAB/bin-v034` (built from the tag v0.34 by a
  reviewer an hour ago: the one to answer "v0.34" from); between them, in order:
  `main-bin-bcf42d04` (after `kernel1`), `main-bin-b9f1f85e` (after `kernel2`),
  `main-bin-c84ea8e3` (after `cpaxis`), `main-bin-5cf94c13` (after `fillet2`),
  `main-bin-26754ccd` (after `holes6`). (`main-bin` without a suffix is NOT the tag's
  build; do not use it.) An older build may refuse a newer file in words: then make the
  part again on that build by the same steps.

## Rules that are not negotiable

- The app is started by hand only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a
  folder of yours> SOLID_LOCK_DIR=<a folder of yours> <a binary> --remote <a COPY of a
  file, in your scratch folder> > app.log 2>&1 &` (it prints `[makepad-remote] pid=N`;
  drive it with the `solid-remote` beside that binary: `solid-remote N help` lists the
  commands; the scripts under `demos/` and `demos/lib/` in your worktree show how rows
  are pressed, fields typed and text read), and stopped with `solid-remote N quit`
  (confirm with pgrep that it has gone), also when a probe of yours is stuck: quit the
  app first. **The binary has no `--help`: `solid --help`, a bare `solid` or any unknown
  flag opens a real window on the owner's screen. Never start it in any other form.**
  Never kill, pkill or TaskStop a running app; never touch a `solid` process you did not
  start. Never press Open, Import STEP, Save As, Export STL or Export STEP in a window,
  and never Save a document with no path.
- **Never type `patch`** (in this shell it is an alias that fetches a package from the
  network: use `git apply`), nor `log`, `ni`, `ns`, `nrb`, `nrd`, `myip`. No network
  requests, no installs. `../mp/makepad`, `../mp/relax` and `../solid` are read-only.
  Nothing is changed in the shared checkout /Users/edwardtan/git/solid-new or under
  `docs/notes/`.
- Offline builds with `CARGO_BUILD_JOBS=6`; the machine is shared with four other
  workers: one heavy run at a time, in the foreground of your own turn; never leave a run
  in the background and end your turn.
- A check that a body is exact uses the display worker's final answer. Times from `date`.
  Honest reporting: what you did not run is listed as not run.

## What to hand back

Seventy-five minutes by the clock, case 1 first, then 2, then 3. Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/triage10/triage-10.md . Your final
message, at most 300 words: for each case one block: **new in this release / v0.34 has
it** (and the first build that has it); the cause in two sentences with file and line;
the claim it contradicts, or "none"; how wide it is; and what you did not run.
