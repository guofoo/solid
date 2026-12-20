# `ready2`: three branches that are read clean, integrated on one branch and run once: the brief, 2026-12-19 (decisions N-562, N-069, N-590)

You are an engineer on a Rust CAD application (`solid`, on Makepad).
Read the common rules first:
`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.

**Your worktree:** `/Users/edwardtan/git/solid-new/.worktrees/new/ready2`,
on the new branch `ready2`, made from `main` (`378c7569`). You wrote none
of the three branches. You integrate them; you repair nothing.

## Why

Three branches have each been read clean by a reviewer who did not
write them, and each has had its own whole run. `main` has moved under
all three (the first batch, `ready1`, is in it), and they share files
with it and with each other. They are merged here, once, and the union
is run once (N-069).

## The three, in this order

1. `mirrorframe1` (`c585d5d5`): a sketch, Hole or Plane put on a
   mirrored or patterned copy stays on that copy (file version 46).
2. `entryomit1` (`e403bc58`): a sketch that follows an edge reads the
   same whether or not a feature uses it, when a later feature has
   failed.
3. `chamfersize1` (`4b718598`): a Chamfer cuts Size along each face on
   the exact build. It changes four files of the vendored facade
   (`vendor/csg_brep_model`); nothing else here touches `vendor/`.

`git merge --no-ff` each, one merge commit per branch.

## What I found by trying the merges

On the first batch's trial, git merges all three without conflict
except the changelog (below) and **one place in
`crates/engine/src/repeat.rs`**, between `mirrorframe1` (commit
`ee11659a`) and `copysay1`, which is in `main` (commit `6492796f`).
Inside `Solid::Tagged { solid, mut tag }`, in
`if let Some(item) = owner.filter(|_| hole) { … }`, after the
`let (indices, step) = match self.operation { … };` and before
`let previous = std::mem::take(&mut tag.hole_instances);`, each side
adds lines at the same point:

- `main` adds one line: a Hole's row gets the repeat's name once,
  `if !tag.instance_kinds.iter().any(|(id, _)| *id == item) { tag.instance_kinds.push((item, self.name.clone())); }`.
- `mirrorframe1` adds a block: `let copies = indices.clone().filter(…).map(…);`
  and `tag.drill_steps.push(crate::names::frames::DrillStep::new(item, placement_matrix(self.position, self.rotation), copies));`.

Neither reads what the other writes. **Keep both, each whole,
`main`'s line first.** If the two do not compile together as they
stand, or a test of either side is red with both in, stop with the
error or the cells: it goes back to `mirrorframe1`'s engineer.

Files that two sides changed and git merged by itself, which you read
where the two sides meet (say, per file, what each side did there and
that the result has both):

- `mirrorframe1` and `main`: `crates/engine/src/bindings.rs`,
  `crates/engine/src/lib.rs`, `crates/engine/src/names.rs`,
  `crates/model/src/document.rs`
- `entryomit1` and `main`: `app/src/combine.rs`,
  `app/src/editor_entry/tests.rs`, `app/src/replies.rs`,
  `crates/model/src/document/history.rs`
- `chamfersize1` and `main`: `crates/engine/src/display.rs`,
  `crates/engine/src/exact.rs`, `crates/engine/src/lib.rs`
- `mirrorframe1` and `chamfersize1`: `crates/engine/src/lib.rs`
- All: `CHANGELOG.md`. Every entry of every side whole, and `main`'s
  as it stands, no marker. Do not correct an entry's wording: the
  architect does that in a commit of his own after you.

## Two gates on the tree

- `vendor/` on `ready2` is, byte for byte, `chamfersize1`'s:
  `git rev-parse HEAD:vendor` equals `git rev-parse 4b718598:vendor`
  (the kernel's and the facade's runs on another machine were of that
  tree and stand only for it).
- `docs/`, `tools/`, `demos/` and `AGENTS.md` on `ready2` are `main`'s.

## No side's test is dropped

For each of the three: the names of the tests it adds or changes
against `main` (functions under `#[test]`, rows of tables that
generate tests, and the three `.solid` fixtures under
`crates/model/tests/copy_frames/`). Every one is in `ready2`, with the
same body. A table in the report: branch, tests added, tests present.

## Runs (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time)

- The seven guards:
  `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- The engine's whole crate (`--no-fail-fast`).
- In the app's crate, by module filter, every module in which any of
  the three adds or changes a test (list them from the three diffs and
  show the list), `editor_entry::tests::` and `combine::` among them,
  and `patterns::` for `main`'s side of the conflict.
- In the model's crate, by `--test`, every test file under
  `crates/model/tests` that any of the three adds or changes
  (`copy_frames`, `imported_step`, `projection_history`, `loft_grids`
  among them), and `copysay`, `copywords`, `hole_copies` and
  `repeat_history` for `main`'s side of the conflict.
- The facade's `chamfer_size` test
  (`cargo test --release --offline -p makepad-csg-brep-model --test chamfer_size`).
- `tools/gate/volumes.sh`.

**Not yours:** the model's and the app's whole crates, the facade's
and the kernel's whole crates and the demos. They are run once on your
head after the hand-back.

## What you may supply, and where you stop

A fixture or a call in one side's new test code that lacks a field or
an argument the other side made required, where no assertion of that
test reads the value, you supply as the other side's own code does,
one commit each, named in the report with its diff. You change no
line of product code beyond the conflict above and no assertion. Stop
and report, with the file, the region and both sides, if: a conflict
appears that is not named above; a merge needs a line of product code
written or chosen; an assertion, an expected value or any file outside
`tests` would have to change; a test that is in one of the three, or
in `main`, is red on `ready2`. The report then says which two sides
meet there: it goes back to the engineer of one of them.

## Rules

Commit on `ready2` only. `git apply` or `/usr/bin/patch`, never the
bare `patch`. One heavy run at a time, four threads. No window, no
demo script, no process listing. Nothing is pushed.

## Hand back

`report.md` in your folder and your last message the same text: start
and end from `date`; a stop first if there was one; the three merge
commits; the conflict's resolution as a diff; the read of each shared
file; the two gates; the table of tests; the runs with exit, passed,
failed, ignored, seconds; every check not run;
`git log --oneline --first-parent main..HEAD`; `git status --short`.
