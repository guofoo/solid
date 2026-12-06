# Review AD: `refreshflake` before its merge (read-only)

You are a reviewer on "Solid", a SolidWorks-class 3D CAD application in Rust on the Makepad
framework. You wrote none of this branch and you start without its author's context. The
branch `refreshflake` repairs a fault in what the status line says after a rebuild: which
of several workers' answers arrived first decided whether a failed feature was named. Its
engineer says "Can this be merged: Yes, after review". You read it and run it and you try
to break it. You fix nothing and commit nothing.

Read first, whole:
- /Users/edwardtan/git/solid-new/AGENTS.md (the rules; "Checking the running app").
- Decisions N-116 (one rule writes the status: the settled status begins with the receipt
  of what the person did, a build's notice follows), N-125 and N-128 in
  /Users/edwardtan/git/solid-new/docs/DECISIONS.md .
- In /Users/edwardtan/git/solid-new/docs/notes/2026-12-06/ : `refreshflake-brief.md` (what
  was asked), `refreshflake-cause.md` (the cause and rulings C1 to C5: the invariant is
  "what the settled status says does not depend on which answer arrived first; every row
  the tree marks failed in the displayed part is named, once"), `refreshflake-handback.md`
  (what the engineer says it did, and the architect's reading with questions for you).

Setup:
- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/audit , detached at the branch's
  head `1163069b`. Build there (`CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid
  -p solid-remote-client`; the tests: `cargo test --release --offline -p solid --no-run`).
  The branch's work is `git log --no-merges main..1163069b` (two commits, app only).
- Your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewAD (make it).
- A frozen build of `main`'s program to compare with:
  /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-bc746045/ (`solid`, `solid-remote`).

"Clean" means: no loss of work, no wrong part or number, nothing a saved file loses or
changes, and nothing the status says that is false or that hides a failure. Say plainly
which findings are of that kind and which are small.

## What to do, in this order (about seventy minutes by the clock)

1. **Each repair out, in a private copy** (`git archive 1163069b` into your scratch
   folder, its own target): R1 (a body's history speaks for its part when the part's own
   root is not built in the round), R2 (a nested answer after a history that covers its
   row is skipped), R3 (one wait summary per batch). The engineer's counts of the order
   tables that then fail: 2, 4, 2. Yours?
2. **The order tables, read** (`app/src/refresh/tests/orders.rs`, `app/src/answer_gate.rs`):
   a round has three kinds of answer (the display worker's, the nested worker's, the
   histories) and can have several of a kind. "Five orders each": how many orders can a
   round's answers arrive in, which five are taken, which are not and why? Write the
   missing orders yourself in the private copy (also: an answer of one kind released
   between two answers of another; a final answer before its own preview's kin) and run
   them for the engineer's six rounds. An order whose settled status or tree differs
   from the others is a finding, with the two statuses side by side.
3. **Rounds the engineer did not write**, in the private copy with the same gate: a part
   rolled back with **two** failing features below the bar; rolled back with a failing
   feature *above* the bar (it is not built: nothing is said of it); a second part that
   also fails; a failing feature under a Mirror or a Pattern (the counts in the row);
   a tool open (Edit Edges, Edit Sketch) while the round runs; Undo taken between two
   answers. For each: the same status and tree in every order, each failed row named
   once, nothing named that the tree does not mark.
4. **The line that skips an answer** (`app/src/replies.rs`): `if result.is_err() &&
   history_covers(id) || history.row(id).is_some() { continue; }` skips a nested answer
   that is **Ok** too when the history has a row for it, before the steps that take a
   sketch's frame and end a row's "(checking)". Find an order in which something an Ok
   answer brought is lost (a row left reading "(checking)", a sketch on a face drawn in
   the wrong place, a failed mark that stays after a repair), or say why there is none.
5. **R3's sentence is found by its first and last words** (`one_wait_summary` in
   `app/src/history.rs`): what else can begin with a part's failure and end "features
   wait for it"; a feature whose name ends in a full stop or holds ". "; two parts that
   fail in one batch (is the second part's summary kept?).
6. **On the hidden window**, on your build and on the frozen `main`: the designer's
   bracket (`docs/notes/2026-12-03/by-hand-7/bracket.solid`, a copy): roll back above
   the Chamfer's neighbours as the test does (select Cut 1, Roll Back), type a Chamfer
   size that fails (15): the whole status, the tree, Properties of the failed row; then
   Roll Forward; then Undo. Is every sentence true at that moment ("Every other feature
   before Cut 1 is built")? The same with the part not rolled back: the failure is said
   once (not twice: that was `delete4`'s finding). And the engineer's note: with Edit
   Edges open, a typed size's receipt is replaced by the tool's own line: does `main`
   do the same?
7. **What stood before still stands**: the app's whole test crate, once (939 by the
   engineer; it holds `holes6`'s 612-cell timing table, its receipt invariant and
   `delete4`'s tables); then the module `refresh::tests` alone five times.

If time runs short, 1, 2, 4 and 6 come first.

## Rules that are not negotiable

Read-only: no file edited in the worktree, nothing committed; private copies for faults
put back and for tests of your own. To apply or reverse a diff use `git apply` / `git
apply -R`: **never type `patch`** (in this shell it is an alias that fetches a package
from the network), and never `log`, `ni`, `ns`, `nrb`, `nrd`, `myip`. `../mp/makepad`,
`../mp/relax` and `../solid` are read-only; no network requests, no installs. Offline
builds with `CARGO_BUILD_JOBS=6`; the machine is shared with four other workers: one
heavy run at a time, **in the foreground of your own turn: never leave a run in the
background and end your turn.** After any change of tree, rebuild before a run, and
write the binary's path and its commit at the top of every run's log. A test binary run
directly needs `SOLID_TEST_HANG_SECONDS` set (as `cargo test` sets it from
`tools/gate/hang-seconds`).

By hand the app is started only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a
folder of yours> SOLID_LOCK_DIR=<a folder of yours> <the binary> --remote <a COPY of a
file, in your scratch folder> > app.log 2>&1 &` (it prints `[makepad-remote] pid=N`;
drive it with the `solid-remote` beside that binary; `solid-remote N help` lists the
commands; the scripts under `demos/` and `demos/lib/` show how rows are pressed, fields
typed and text read; an earlier reviewer's driver is at
`/private/tmp/claude-501/s/283008210176/scratchpad/reviewAB/probes/w.py`, to copy and
adapt), and stopped with `solid-remote N quit` (confirm with pgrep that it has gone),
**also when a probe of yours is stuck: quit the app first.** **The binary has no
`--help`: `solid --help`, a bare `solid` or any unknown flag opens a real window on the
owner's screen. Never start it in any other form.** Never kill, pkill or TaskStop a
running app; never touch a `solid` process you did not start. Never press Open, Import
STEP, Save As, Export STL or Export STEP in a window, and **never Save a document with no
path.** Build nothing and change nothing in the shared checkout
/Users/edwardtan/git/solid-new . Times from `date`. Honest reporting: a probe not run is
listed as not run.

## What to hand back

Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAD/review-ad-refreshflake.md ,
its first line **"Clean"** or what holds the merge. Then the findings worst first, each
with its kind, CONFIRMED or SUSPECTED, the steps (the order of answers), the two statuses
where they differ, whether it holds the merge or is small, and whether `main` has it
too; your counts for step 1; the orders of step 2; the rounds of step 3; the answers to
4 and 5; the window's sentences of step 6; the runs; and every probe you did not run,
and why. Your final message: at most 300 words, the first line the report's first line,
then the findings in a line each, the counts, and the report's path.
