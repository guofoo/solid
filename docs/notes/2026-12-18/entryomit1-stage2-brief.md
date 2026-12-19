# entryomit1, stage 2: the history builds what a sketch follows on the stock the projection follows (the repair of the walk-up alone), 2026-12-18

For the engineer who measured stage 1. Your measurement is accepted, and
its first finding comes first, as the brief said: stage 2 is the repair of
`FollowedEdgeWalkUp` and nothing else. The narrowing (A), which the counts
choose over (B), and the two owed tests are stage 3, after this stage is
reviewed and merged. Now you change source and commit, on `entryomit1`.

Everything cited here is inside your worktree
(`/Users/edwardtan/git/solid-new/.worktrees/new/trialD`, brought up to
`main`): decision N-459 in `docs/DECISIONS.md`, your own report as
`docs/notes/2026-12-18/entryomit1-stage1-report-agy.md`, this brief as
`docs/notes/2026-12-18/entryomit1-stage2-brief.md`. Your report folder is
the same
(`/private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/`).
**Your file tool reads and writes only inside those two places.**

## What is ruled: law V

**The history builds what a sketch follows on the stock the projection
follows, with what failed on that stock left out.**

- **(a)** Which stock a followed edge is read from is found in one place:
  the walk up from the edge's author through the features that take it as
  their stock (`crates/model/src/document/projection.rs:59-64` today). The
  projection, the history's walk of what must build first
  (`crates/model/src/document/history.rs:108`) and `failed_support`
  (`history.rs:51`) all use that one place.
- **(b)** A feature that fails on that stock and passes its stock on is
  left out there as it is in its own part. The sketch's row does not fail
  on it, and what is built from the sketch is built.
- **(c)** A feature on that stock that fails and cannot pass its stock on
  makes the sketch wait for it, with the waiting sentence the history
  already has (`waiting_reason`), never "is gone".
- **(d)** "is gone" is said only when the stock was built and the edge is
  not on it.
- **(e)** `entry_projection_changed` (`app/src/combine.rs:862`) is not
  widened: "History owns a row it solved itself" stays true because the
  history is made right. Do not make the opening distrust the history.

## 1. Measure first, before any source change (tables into your folder and `progress.md`)

- **(i) The fault in the model alone.** Your document (Box 1 of 40 × 20 ×
  30, Sketch 1 following its front/right edge with a rectangle tied to it,
  Extrude 1, then Fillet 1 of radius 200 on Box 1) through the document's
  own history build, no app: the rows of Box 1, Fillet 1, Sketch 1 and
  Extrude 1, their sentences, and Extrude 1's volume and bounds against
  hand figures, with the Box 40 wide and 60 wide. Say the hand figures in
  the test.
- **(ii) The second variable your table 2 did not cross.** For each of the
  19 routes with the failing feature `on` the stock: the following sketch
  **used by a feature** (so the history owns its row) and **free** (so a
  nested job does). For each: is the history's row what the query with the
  omissions says (your `q_omit`)? Count the false failures. Say for each
  row of your stage 1 table which of the two its sketch was.
- **(iii) The transitive case** you did not run (an upstream sketch of the
  followed stock that itself follows an edge through a walk-up).
- **(iv) A failing feature that cannot pass its stock on** (`can_pass`,
  `history.rs:219-231`): what the sketch's row says today.
- **(v) Real parts.** Every tracked `.solid` in the repository through the
  history build: the rows (built, failed with which sentence, waiting)
  as a table before the change. The same scan after it is compared line by
  line.
- **(vi) Other readers of the stored owner** (`support_ids`,
  `references_of`, whatever else reads `projected_sources`): list each and
  what it does in your document. Report only; build only what law V needs.

## 2. The repair

One helper for (a), used by the three places. Commits of their own: the
tests first and red, then the repair, then the changelog. `git add` with
paths, never `-A`.

## 3. The table that holds it

In the model's tests, generated from your 19 routes, on real documents: by
route, by `on` and `off`, by "used by a feature" and "free", with the
transitive case and (iv). Each cell asserts the rows and, where a feature
is built from the sketch, its volume against a hand figure. In the app,
one cell: your document at Edit Sketch opens without "is gone", with no
job sent, and what is saved after an edit is the hand figure at 60 wide
(30, not 20).

Take-outs, each red on content and then restored: the helper's use in the
history's walk removed; its use in `failed_support` removed, if (iv) needs
it. Review BW's narrow take-out
(`docs/notes/2026-12-18/review-bw-evidence/out-narrow.diff`) must still go
red: run it once.

## Stop and report instead of deciding

- `tools/gate/volumes.sh` does not say "all as recorded";
- the scan of (v) shows a row that was built and now fails, or a built
  volume that changed (a row that was a false failure and now builds is the
  repair's reach: list every one);
- anything under `vendor/`, `crates/engine`, `crates/viewport` would
  change, or more of `app/` than the one cell and its fixtures;
- law V (c) or (d) cannot be held without changing a sentence that a test
  on `main` fixes: say which test and stop.

## Runs you owe (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` first; offline; release)

- `cargo test --release --offline -p solid-model --no-fail-fast` (the whole
  crate: you touch its tests);
- `cargo test --release --offline -p solid -- editor_entry::` and the
  guards `-- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`;
- `tools/gate/volumes.sh`;
- `cargo build --release --offline -p solid -p solid-remote-client`, then
  `tools/gate/demos.sh` (34).

Not yours: the app's whole crate on the head merged with `main` (the
architect's, on the node).

## Rules of the road (unchanged)

- **Do not start the application yourself** (only `tools/gate/demos.sh`
  starts it, hidden). The `solid` binary has no `--help`: `solid --help`,
  a bare `solid` or an unknown flag opens a real window on the owner's
  screen.
- **Keep your state on disk**: `progress.md` after every step, each table
  as a `.tsv` the moment it exists; commit as you go.
- **Do not end your turn while a command of yours is still running.**
- If a write is refused, do not retry it: say which path and go on.
- No short bare words as commands: `git apply` or `/usr/bin/patch` (never
  a bare `patch`), `/bin/cp`, `/bin/mv`, `/bin/rm`, `/bin/mkdir`,
  `/bin/cat`; search with `git grep`.

## The changelog (on the branch)

What a person sees: a feature that fails on a body no longer makes a
sketch in another part, which follows an edge of that body, say that its
edge is gone, nor the features built on that sketch fail.

## Hand back (`report2.md` in your report folder, and your last message)

First line "Repaired:" with the counts of 1 (ii) before and after, or
"Stopped:" with the rule. Then the tables of 1; the helper and its three
users; the table's counts; each take-out with its panic line; the scan of
(v) before and after; the runs (exit, passed, failed, ignored, seconds);
every probe you did not run; `git log --oneline main..HEAD` and `git
status --short` (empty). Times from `date`.
