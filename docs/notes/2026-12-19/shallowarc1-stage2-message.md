# shallowarc1, stage 2: the exact Shell's check measures where it cannot refit; and one more table (message to the agy engineer), 2026-12-19 (decision N-523)

Your stage 1 found three causes where I had asked about one. Ruled so
far:

- **Cause B is repaired now, by you (below).** The exact Shell is built
  right and then refused by its own check, 66 of 66, and the part a
  person gets in its place is the flattened one.
- **Cause A is ruled in principle and built later,** on `aboutdigits1`
  (in review; it changes the files the doubt lives in): the triangle
  route keeps to its own chord tolerance (no arc is built further than
  0.02 mm from itself: a bow of 0.3 mm on a chord of 200 is not), and
  what it drops inside that tolerance is in the doubt. Not "at least
  four chords for every arc": four chords on a bow of 1e-7 mm are
  slivers for the mesh Boolean. I need your table for this form first
  (item 5).
- **Cause C is the kernel's** (a bow under 1.25e-7 of its chord is
  built straight and written exact, off by 7 parts in 1e8): listed as
  still open, not repaired in this work.

## The rule for the check (N-523)

`vendor/csg_brep_model/src/ops/shell_check.rs` reads each face's
carrier by refitting it and compares centres and radii to 1e-6 mm. On
an arc of radius 200,000 the refit drifts by 5e-4 to 0.38 mm, or
fails, and the check refuses a Shell that is right.

- (V1) **The check refuses on what it measured, never on what it could
  not measure** (N-511). The comparison of refitted carriers may accept
  a face; it may not refuse one. Where it does not accept (the refit
  failed, or its centre is not where the parent's is), the check
  measures the face itself: points on the shell's face, their distance
  along the normal to the parent's surface, against the wall, to the
  same 1e-6; the normal reversed within the same angle. That measure
  decides.
- (V2) **Nothing refused today for a measured wrong offset is
  accepted.** The tests of the Shell repairs that hold a refusal, and
  their take-outs, stay as they are.
- (V3) The numbers stay (1e-6 mm, the angle). If a cell needs one
  changed, stop with the table.
- Say how many points and where, and why a wrong offset of a cylinder
  or cone cannot pass between them. In the table, every face that
  today's comparison refuses and the measure accepts, one line each
  with its hand figure: there should be none outside the shallow arcs.

## First

`git merge main` in your worktree (branch `shallowarc1`; notes only
since you started).

## Measure first (the change uncommitted)

`stage2_check.tsv`, through the engine's door:

1. Your 704 cells: `main` and the change. The 66 refused-and-right
   cells accepted, exact, right to the written digit, the inner wall at
   h + s − t. No cell accepted that is off its hand figure by more than
   its written step, beyond the one you already named (w = 200, s = 1,
   one face open: list it, it is not this work's).
2. Every Shell item of the tracked parts (`git ls-files '*.solid'`):
   route and figure before and after, equal.
3. The Shell repairs' own tests (`crates/engine/tests/shellexact1.rs`,
   `shell_openings.rs`, the facade's Shell tests): all pass unchanged.
4. Wrong offsets of your own making that the sampled check must
   refuse: a wall off by 2e-6, 1e-5 and 1e-3 mm; an inner face tilted;
   an offset right at the ends and wrong in the middle. Each refused.

**Go on only if** 1 to 4 hold. Otherwise stop with the table.

5. **A table only, nothing kept:** `stage2_T.tsv`, cause A in the form
   above, as a private change saved as `T.diff` in your folder: (i) an
   arc gets as many chords as its own chord tolerance needs, whatever
   the cap per circle says, and one chord only when its bow is inside
   that tolerance; (ii) for an arc built as one chord, the dropped
   segment's area times the depth it runs through is added to the
   doubt. Over the 704 cells and the tracked parts, with (V) in: off to
   right, off to failed, **right to failed**, right with changed
   digits (each such cell: finer or coarser, and why), and whether any
   line of `tools/gate/volumes.txt` would change.

## Then (for the check only)

- Commits: the facade's as commits of their own (I read every change
  under `vendor/csg_brep_model` myself); nothing under
  `vendor/csg_brep`; tests; the changelog's still-open line for
  `shallowarc1` made true (what is repaired, what stays: cause A, cause
  C, the bowed-out outline with three faces open).
- Tests through the engine's door: your three replay cells and a
  generated table over chords and bows, built volume against the hand
  figure, exact; the wrong offsets of item 4 at the facade.
- Take-out: the sampled measure out, the replay cells not exact.
- Runs on the final head (`export CARGO_BUILD_JOBS=4
  RUST_TEST_THREADS=4`, release, offline, one heavy run at a time): the
  engine's whole crate and **the model's whole crate** (`--no-fail-fast`);
  the seven guards; `tools/gate/volumes.sh` (no line changes); the
  facade's whole crate last
  (`cargo test --release --offline -p makepad-csg-brep-model --no-fail-fast`;
  it holds a test that waits idle for 900 s by design).

## Hand back

`report2.md` in your folder and your last message the same text: the
two tables with their counts against the go-on rule; the commits, the
facade's first; the take-out; the runs (exit, passed, failed, ignored,
seconds); what you did not run; `git log --oneline main..HEAD`;
`git status --short` (empty). Times from `date`.

**Run every command in the foreground and wait for it in the same
turn; no background tasks at all** (your last run left one waiting when
it ended). If a command is refused by your permission mode, do not end
the turn on it: note it in `progress.md` and do the step another way,
or leave it out and list it. Read nothing outside your worktree and
your report folder with your file tool. Under `vendor/` you change only
`vendor/csg_brep_model`. The other rules at the end of your brief bind
you as before.
