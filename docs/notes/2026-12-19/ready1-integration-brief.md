# `ready1`: three branches that are read clean, integrated on one branch and run once: the brief, 2026-12-19 (decisions N-562, N-563)

You are an engineer on a Rust CAD application (`solid`, on Makepad).
Read the common rules first:
`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.

**Your worktree:** `/Users/edwardtan/git/solid-new/.worktrees/new/ready1`,
on the new branch `ready1`, made from `main` (`30dac0bd`). You wrote none
of the three branches. You integrate them; you repair nothing.

## Why

Three branches have each been read clean by a reviewer who did not
write them and wait only for a whole run on another machine. (A fourth,
`aboutdigits1`, was in this batch when it was planned; its own run came
back green and it is in `main` now, so the three meet it there.) They
change the same files, so merging one would send the others back for a
new trial and a new run each, hours apart. They are merged here, once,
and the union is run once (N-069).

## The three, in this order

1. `dimvalue1` (`3050d3aa`): a dimension keeps the digits that were
   typed.
2. `repeattoggle1` (`f4bfa2f8`): a Pattern or a Mirror suppressed and
   resumed.
3. `copysay1` (`c3310ae7`): the notices of a Hole row name each copy as
   the selection does.

`git merge --no-ff` each, one merge commit per branch.

## What I found by trying the merges

Git merges all three, on a `main` that has `aboutdigits1`, without
conflict except in **one file,
`app/src/fields/tests.rs`**, between `dimvalue1` and `copysay1`: each
adds, at the same place, a test named
`a_measure_loses_only_the_solvers_noise_and_the_edit_field_shows_every_stored_digit`,
with different bodies. `dimvalue1`'s types 19.98765432109 into a
dimension and asserts six places in the field and every digit in the
saved document. `copysay1`'s makes a dimension by clicking a curve of
that length and asserts the rounded 19.987654 is stored and shown.

**Keep both.** `dimvalue1`'s keeps the name, since the name is that
branch's subject. `copysay1`'s body stays whole under a name that says
what it holds. Both comments say the name is an old one kept on
purpose: find what requires it (a guard, a list) and say in the report
what you found and that it is still met. If `copysay1`'s assertion
does not hold on the merged code, do not change it and do not change
the code: stop, with the values.

Files that two branches changed and git merged by itself, which you
read where the two sides meet (say, per file, what each side did
there and that the result has both):

- `dimvalue1` and `copysay1`: `app/src/fields.rs`
- `dimvalue1` and `main`'s `aboutdigits1` (merged as `ba2b65b1`):
  `app/src/fields.rs`, `app/src/main.rs`, `app/src/refresh.rs`,
  `app/src/replies.rs`, `app/src/tests/sources.rs`
- `repeattoggle1` and `copysay1`: `crates/engine/src/names.rs`,
  `crates/engine/tests/absent_original_instance.rs`,
  `crates/model/src/document/patterns.rs`
- `repeattoggle1` and `main`'s `aboutdigits1`: `crates/engine/src/exact.rs`,
  `crates/engine/src/exact/recipe.rs`
- `copysay1` and `main`'s `aboutdigits1`: `app/src/fields.rs`,
  `crates/engine/src/finish.rs`, `crates/engine/src/lib.rs`,
  `crates/engine/src/mesh_engine.rs`, `crates/engine/tests/finish.rs`
- All three: `CHANGELOG.md`. Every entry of every side whole, and
  `main`'s as it stands (it was corrected in `30dac0bd`), no marker.

## No side's test is dropped

For each of the three: the names of the tests it adds or changes
against `main` (functions under `#[test]`, and rows of tables that
generate tests). Every one is in `ready1`, with the same body, except
the one renamed. A table in the report: branch, tests added, tests
present.

## Runs (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time)

- The seven guards:
  `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- The engine's whole crate (`--no-fail-fast`).
- In the app's crate, by module filter, every module in which any of
  the three adds or changes a test (list them from the three diffs and
  show the list), `fields::` and `patterns::` among them.
- In the model's crate, by `--test`, every test file under
  `crates/model/tests` that any of the three adds or changes.
- `tools/gate/volumes.sh`.

**Not yours:** the model's and the app's whole crates and the demos.
They run on another machine on your head.

## Stop rule

You change no line of product code and no assertion. Stop and report,
with the file, the region and both sides, if: a conflict appears that
is not the one above; a merge needs a line of product code written or
chosen; a test that is in one of the three, or in `main`, is red on
`ready1`. The
report then says which two branches meet there: it goes back to the
engineer of one of them.

## Rules

Commit on `ready1` only. `git apply` or `/usr/bin/patch`, never the
bare `patch`. One heavy run at a time, four threads. No window, no
demo script, no process listing. Nothing is pushed.

## Hand back

`report.md` in your folder and your last message the same text: start
and end from `date`; a stop first if there was one; the three merge
commits; the conflict's resolution as a diff; the read of each shared
file; the table of tests; the runs with exit, passed, failed, ignored,
seconds; every check not run; `git log --oneline --first-parent main..HEAD`;
`git status --short`.
