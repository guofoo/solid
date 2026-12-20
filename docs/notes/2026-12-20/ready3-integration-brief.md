# `ready3`: three branches that are read clean, integrated on one branch and run once: the brief, 2026-12-20 (decisions N-562, N-069, N-606, N-607)

You are an engineer on a Rust CAD application (`solid`, on Makepad).
Read the common rules first:
`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.

**Your worktree:** `/Users/edwardtan/git/solid-new/.worktrees/new/ready3`,
on the new branch `ready3`, made from `main`. The header above this
brief gives `main`'s head at the hour you start; outside `docs/` that
tree is the one I tried the merges on (the second batch's trial,
`81d5f1b3`). You wrote none of the three branches. You integrate them;
you repair nothing.

## Why

Three branches have each been read clean by a reviewer who did not
write them. `main` has moved under all three (two batches are in it),
and they share files with it and with each other. They are merged
here, once, and the union is run once (N-069).

## The three, in this order

1. `timeoutmask1` (`b4852701`): an exact build that ran out of time
   says so, and is not shown as another kind of failure. It changes
   one file of the vendored facade,
   `vendor/csg_brep_model/src/engine.rs`; nothing else here touches
   `vendor/`.
2. `sweepdoubt1` (`45c89db1`): a Sweep's written volume, area and
   centre carry the doubt of its bends. It moves one line of
   `tools/gate/volumes.txt`.
3. `freeread1` (`b1fa2792`): what the window reads while a feature is
   being edited does not change the document. It holds `entryomit1`
   (`e403bc58`) whole, which is already in `main`.

`git merge --no-ff` each, one merge commit per branch.

## What I found by trying the merges

In that order, on that tree, git merges all three and the **only
conflicts are in `CHANGELOG.md`** (at the first and the third merge;
the second depends on how you leave the first). Every entry of every
side whole, and `main`'s as it stands, no marker. Do not correct an
entry's wording: the architect does that in a commit of his own after
you.

If any other conflict appears, stop (below).

Files that two sides changed and git joined by itself. Read each where
the two sides meet and say, per file, what each side did there and
that the result has both:

- `crates/engine/src/exact.rs` (`timeoutmask1` and `main`).
  `timeoutmask1` adds two functions to `impl Exact`, `timed_out()` and
  a test-only `worker()`. `main` adds `pub mod integral;` and changes
  three places further down in `impl Exact`.
- `crates/engine/src/mesh_engine.rs` (all three of `timeoutmask1`,
  `sweepdoubt1` and `main`). `timeoutmask1`: `BuildBudget` (two fields
  and about 46 lines of its `impl`), the exact attempt in
  `impl MeshEngine` (`deadline.finish_attempt()`, the new
  `timed_out`), about a dozen places down the display route, one line
  in `impl Engine for MeshEngine`, `attempt_exact`, and about 890
  lines at the end of `mod tests`.
  `main`: `BuildPicks` has `spread`, the mesh cache's key has
  `picks.spread.key()`, about ten places in `lower`, one line in
  `mod tests`. `sweepdoubt1`: `BuildPicks` gets `tangent`, the mesh
  cache's key gets a seventh part (`tangent_key`), `facets.tangent` is
  set beside `facets.finish`, and `lower`'s Sweep arm passes
  `&mut picks.tangent`. The cache key must have both `spread`'s and
  `tangent`'s parts; `BuildPicks` both fields.
- `app/src/combine.rs` (`freeread1` and `main`). `freeread1` changes
  `FailureNote` and two places in `impl State`; `main` changes three
  places in `mod tests`.
- `app/src/tests/sources.rs` (`freeread1` and `main`), in
  `every_reader_of_a_tap_count_is_known`, three lines apart: `main`
  adds the row `("app/src/dimensions/ask_table.rs", 1)` and
  `freeread1` moves `("app/src/editor_entry/tests.rs", 4)` to `6`.
  Both must be there. (I counted six in the union's file.)
- `vendor/csg_brep_model/src/engine.rs` (`timeoutmask1` and `main`).
  This one is read by the architect and is not yours to judge: you
  check the gate below and nothing else.

## Three gates on the tree

- `vendor/` on `ready3` is this tree, byte for byte:
  `git rev-parse HEAD:vendor` prints
  `fdca9609ebb88bbac3f543f8bac6d9543d74a22d` (the kernel's and the
  facade's runs on another machine are of that tree and stand only
  for it).
- `docs/`, `demos/` and `AGENTS.md` on `ready3` are `main`'s. `tools/`
  is `main`'s except `tools/gate/volumes.txt`, which is
  `sweepdoubt1`'s: `git rev-parse HEAD:tools/gate/volumes.txt` equals
  `git rev-parse 45c89db1:tools/gate/volumes.txt`.
- **No side's file is lost.** For each of the three, list the files it
  changed since its merge base with `main`
  (`git diff --name-only $(git merge-base main X) X`). A file that
  only that branch changed (neither `main` since that base nor either
  of the other two) is on `ready3` the branch's blob, byte for byte
  (`git rev-parse HEAD:<file>` equals `git rev-parse X:<file>`). Give
  the count per branch and name every file that is not, with the
  sides that changed it: those are the files to read, and they should
  be the ones listed above and the changelog and no other.

## No side's test is dropped

For the files of the list above that hold tests
(`crates/engine/src/mesh_engine.rs`, `app/src/combine.rs`,
`app/src/tests/sources.rs`), the names of the test functions on each
side and on `ready3`: every one of every side is there. A table in
the report: file, side, tests, present.

## Runs (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time, in this order)

1. The engine's whole crate (`--no-fail-fast`).
2. The facade, two filters:
   `cargo test --release --offline -p makepad-csg-brep-model --lib -- deadline_tests`
   and
   `cargo test --release --offline -p makepad-csg-brep-model --test chamfer_size`.
3. In the model's crate, by `--test`, every test file under
   `crates/model/tests` that any of the three adds or changes
   (`sweep_measures`, `loftnames` and `projection_history` among them;
   list them from the three diffs and show the list).
4. `tools/gate/volumes.sh`.
5. The seven guards:
   `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
6. In the app's crate, **in one run of the test binary with all the
   filters together**: every module in which `sweepdoubt1` adds or
   changes a test (`sections::`), every module in which `freeread1`
   adds or changes a test since `e403bc58` (I count `dimensions::`,
   `editor_entry::`, `fields::` and `refresh::tests::`; list them from
   the diff and show the list), and `combine::`, where `main`'s tests
   meet `freeread1`'s change. `timeoutmask1` changes nothing under
   `app/`.

The app's test binary is heavy and others run it on this machine
tonight: runs 5 and 6 are made once each and last, never repeated to
see a figure again. If one is red, report it with its output.

**Not yours:** the model's and the app's whole crates, the facade's
and the kernel's whole crates and the demos. They are run once on
your head after the hand-back.

## What you may supply, and where you stop

A fixture or a call in one side's new test code that lacks a field or
an argument the other side made required, where no assertion of that
test reads the value, you supply as the other side's own code does,
one commit each, named in the report with its diff. You change no
line of product code and no assertion. Stop and report, with the
file, the region and both sides, if: a conflict appears outside the
changelog; a merge needs a line of product code written or chosen; an
assertion, an expected value or any file outside `tests` would have
to change; a gate above does not hold; a test that is in one of the
three, or in `main`, is red on `ready3`. The report then says which
two sides meet there: it goes back to the engineer of one of them.

## Rules

Commit on `ready3` only. `git apply` or `/usr/bin/patch`, never the
bare `patch`. One heavy run at a time, four threads; a program of
your own keeps to four threads. No window, no demo script, no process
listing. Nothing under `docs/`. Nothing is pushed.

## Hand back

`report.md` in your folder and your last message the same text: start
and end from `date`; a stop first if there was one; the three merge
commits; the changelog's resolution in a sentence; the read of each
shared file; the three gates with their figures; the table of tests;
the runs with exit, passed, failed, ignored, seconds; every check not
run; `git log --oneline --first-parent main..HEAD`;
`git status --short`.
