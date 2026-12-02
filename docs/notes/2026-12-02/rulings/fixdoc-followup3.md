`fixes2` is on `main` as v0.30.2 and at the gate; v0.30.1 passed it and is tagged. The
legacy Hole whose kind or size bypassed the resolved face is the third fault that only
your integration has found. Thank you.

The third pass. It is the first of the repairs for the second pair of reviews (of v0.22,
v0.23, v0.25 to v0.27, v0.30, v0.23.1 and v0.25.1), together with the last two findings of
the first pair.

## In your worktree

`git checkout -b fixes3 main` (`main` is at `badba0f`: your `fixes2`, and status lines).

## Merge, in this order

1. `fixshell` (the Shell's author: the first geometry review's findings 2 and 12: a drafted
   cone shelled with the wrong wall; a sphere and a torus refused before they were tried).
   Hand-back in `DIR/handbacks/fixshell.md`; it lists its eleven files. It is behind `main`
   by a long way but touches little outside the Shell.
2. `fixworkers` (the author of the worker repairs: a worker that dies no longer strands
   later commands; the two-edge Hole tool after a lost reply; a measurement on a section
   cap while the offset is moving). Hand-back in `DIR/handbacks/fixworkers.md`. It adds a
   small crate, `solid-worker`, that gives every worker the same handling of an unexpected
   exit: keep it a crate of the workspace with no outside dependency, and check that
   `docs/ARCHITECTURE.md`'s list of crates says so (one line; that file is otherwise mine).
   Its author expects two conflicts with `main`: the changelog, and tests appended by both
   sides to `app/src/finish/tests.rs` (keep both).
3. Then, as before, each of these if and only if its hand-back file is in `DIR/handbacks/`
   when you get to it: `fixsketch.md` (Trim against a converted edge; a stale sketch state;
   ring and row copies; names of undo steps), `fixribs.md` (a counterbore on a round face;
   a rib across a gap, a valid rib refused, a rib with a converted edge, a rib's unnamed
   face; a new Box placed inside a rib), `fiximport.md` (STEP import: content dropped on
   Save, one bad item losing the good ones, a native file named `.step`, a trim that
   disagrees with its edge, a cone's bounds in either order, a counterbore that breaks an
   edge). Whatever is not there stays for a fourth pass.

The rule is the same: no test of either side deleted, weakened or ignored; two repairs that
cannot both hold come back to me.

## Then

- One changelog entry at the top, `## v0.30.3: the repairs for the second reviews
  (2026-12-02)`, in the form of your other two, saying which branches are in it.
- On a release build of `fixes3`: every `demos/*.sh` once, `cargo test --release --offline
  --no-fail-fast`, the model suite with `SOLID_SKETCH_COMPARE=1`. `CARGO_BUILD_JOBS=4`.
- One measurement I need from you, because the machine was too busy for the author to make
  it: the exact build of the enclosure of `demos/v0.21.sh` (43,626.569 mm³) took 2.46 s
  when v0.21 was tagged and about 3.5 s on `fixshell` under load. Measure it on `main`
  (`badba0f`) and on `fixes3`, alternating, five times each, with `SOLID_ENGINE_TRACE=1`,
  and give the two medians and the load. If the Shell's new checks cost more than about a
  fifth of the build, say where the time goes; do not change them.
- Hand back in your last message and in `DIR/report-fixes3.md`, **leading with "Can this be
  merged: Yes" or "No"**, in the form of your last two.

The environment rules are the ones you were given. Commit on `fixes3` only.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/fixdoc
