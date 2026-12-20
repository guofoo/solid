# `ready3`: five branches that are read clean, integrated on one branch and run once: the brief, 2026-12-20 (decisions N-562, N-069, N-606, N-607, N-609)

You are an engineer on a Rust CAD application (`solid`, on Makepad).
Read the common rules first:
`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.

**Your worktree:** `/Users/edwardtan/git/solid-new/.worktrees/new/ready2`
(the folder keeps the name of the batch before, so that its build is
reused; `target/` there was built from that batch's head and cargo
rebuilds what differs), on the branch `ready3`, which I made for you
at `1f86f11a`: today's
`main` with two branches already in it, `mirrorframe1` and
`entryomit1`, exactly as the engineer of the batch before merged them
(`c5518839`). You wrote none of the five branches. You integrate the
other three onto it; you repair nothing.

## Why

Five branches have each been read clean by a reviewer who did not
write them. The batch before this one held `mirrorframe1`,
`entryomit1` and a third branch, `chamfersize1`; its whole run went
red in the app's crate on that third branch alone (it changes what an
exact Chamfer cuts on a tapered rim, and two of `main`'s tests in
`mass_properties::about` hold the old figures). `chamfersize1` has
gone back to its engineer and is **not** in this batch. The two that
were not at fault are your base, and three more join them. The union
is run once (N-069).

## The three you merge, in this order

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
   (`e403bc58`) whole, which is already in your base, and an older
   `main`: what it brings of its own is three commits and four files
   (below).

`git merge --no-ff` each, one merge commit per branch.

## What I found by trying the merges

In that order, on your base, git merges all three and the **only
conflicts are in `CHANGELOG.md`** (at the first and the third merge;
the second depends on how you leave the first). Every entry of every
side whole, and the base's as it stands, no marker. Do not correct an
entry's wording: the architect does that in a commit of his own after
you.

If any other conflict appears, stop (below).

Files that two sides changed and git joined by itself. Read each where
the two sides meet and say, per file, what each side did there and
that the result has both:

- `crates/engine/src/exact.rs` (`timeoutmask1` and the base).
  `timeoutmask1` adds two functions to `impl Exact`, `timed_out()` and
  a test-only `worker()`. The base has a new `use` of
  `recipe::supported_length` and, further down in `impl Exact`,
  `origins.record_face_origins(...)` and `Makers::from_build(...)`.
- `crates/engine/src/mesh_engine.rs` (all three of `timeoutmask1`,
  `sweepdoubt1` and the base). `timeoutmask1`: `BuildBudget` (two
  fields and about 46 lines of its `impl`), the exact attempt in
  `impl MeshEngine` (`deadline.finish_attempt()`, the new
  `timed_out`), about a dozen places down the display route, one line
  in `impl Engine for MeshEngine`, `attempt_exact`, and about 890
  lines at the end of `mod tests`. The base: `BuildPicks` has
  `spread`, the mesh cache's key has `picks.spread.key()`, about ten
  places in `lower`, one line in `mod tests`. `sweepdoubt1`:
  `BuildPicks` gets `tangent`, the mesh cache's key gets a seventh
  part (`tangent_key`), `facets.tangent` is set beside
  `facets.finish`, and `lower`'s Sweep arm passes
  `&mut picks.tangent`. The cache key must have both `spread`'s and
  `tangent`'s parts; `BuildPicks` both fields.
- `app/src/combine.rs` (`freeread1` and the base). `freeread1` changes
  `FailureNote` and two places in `impl State`; the base changes three
  places in `mod tests`.
- `app/src/tests/sources.rs` (`freeread1` and the base), in
  `every_reader_of_a_tap_count_is_known`, three lines apart: the base
  has the row `("app/src/dimensions/ask_table.rs", 1)` and `freeread1`
  moves `("app/src/editor_entry/tests.rs", 4)` to `6`. Both must be
  there. (I counted six in the union's file.)

## Three gates on the tree

- `vendor/` on `ready3` is this tree, byte for byte:
  `git rev-parse HEAD:vendor` prints
  `4a764122991bc3010421f3da48ce7e9ad544f127`, which is
  `timeoutmask1`'s own (`git rev-parse b4852701:vendor`): the kernel's
  run on another machine is of that tree and stands only for it.
- `docs/`, `demos/` and `AGENTS.md` on `ready3` are the base's
  (`1f86f11a`). `tools/` is the base's except
  `tools/gate/volumes.txt`, which is `sweepdoubt1`'s:
  `git rev-parse HEAD:tools/gate/volumes.txt` equals
  `git rev-parse 45c89db1:tools/gate/volumes.txt`.
- **Outside the changelog each merge is git's own: no file is lost
  and none is chosen by hand.** For each of your three merge commits
  `M` and its branch `X`:
  `T=$(git merge-tree --write-tree M^1 X | head -1)` (git reports a
  conflict in `CHANGELOG.md`, or none, and nothing else), and
  `git diff --quiet $T M -- . ':!CHANGELOG.md'` holds. Give the three
  tree ids and the three exit statuses. Then what each merge brings,
  `git diff --stat M^1 M -- . ':!CHANGELOG.md'`: I count 5 files for
  `timeoutmask1`, 11 for `sweepdoubt1` and 4 for `freeread1`
  (`app/src/combine.rs`, `app/src/editor_entry/tests.rs`,
  `app/src/editor_entry/tests/law_v.rs`, `app/src/tests/sources.rs`).
  A different count is reported with the files. (Do not list a
  branch's files with `git merge-base`: `freeread1` and your base have
  two merge bases, `f9182407` and `e403bc58`, and a diff from either
  one alone shows `entryomit1`'s or `main`'s files as the branch's.)

## No side's test is dropped

For the files of the list above that hold tests
(`crates/engine/src/mesh_engine.rs`, `app/src/combine.rs`,
`app/src/tests/sources.rs`), the names of the test functions on each
side and on `ready3`: every one of every side is there. A table in
the report: file, side, tests, present.

## Runs (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time, in this order)

1. The engine's whole crate (`--no-fail-fast`).
2. The facade, one filter:
   `cargo test --release --offline -p makepad-csg-brep-model --lib -- deadline_tests`.
3. In the model's crate, by `--test`: `sweep_measures` and
   `loftnames` (the test files `sweepdoubt1` brings; the other two
   bring none), and `projection_history` (it is `entryomit1`'s, in
   your base, and `freeread1` was read on top of it).
4. `tools/gate/volumes.sh`.
5. The seven guards:
   `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
6. In the app's crate, **in one run of the test binary with all the
   filters together**: `mass_properties::` (the module that reads
   every kind of body's figures through Properties: a branch here
   moves a Sweep's figures, and the batch before went red in this
   module); `sections::` (the one app file `sweepdoubt1` brings is
   `app/src/sections/tests.rs`); `editor_entry::` (`freeread1`'s new
   tests are `interim_read` and `selection_read` in
   `editor_entry/tests/law_v.rs`); and `combine::`, where the base's
   tests meet `freeread1`'s change. `timeoutmask1` changes nothing
   under `app/`.

The app's test binary is heavy and others run it on this machine
today: runs 5 and 6 are made once each and last, never repeated to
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
three, or in the base, is red on `ready3`. The report then says which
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
run; `git log --oneline --first-parent 1f86f11a..HEAD`;
`git status --short`.
