# Review AI, second read: `status1` at `c5cd124c`, the repair of your findings (decision N-159)

To reviewer AI (the same reviewer; you wrote none of this code), resumed in
/Users/edwardtan/git/solid-new/.worktrees/v016 , detached at `c5cd124c`. The delta is
`git diff 63259ed6..HEAD` (eleven files, in the app only: `health.rs`, `answer_gate.rs`,
`refresh.rs`, `visit.rs`, `visit/notice.rs`, `selection/delete.rs`, `state.rs`, three
test files, the changelog). Decision **N-159** in
/Users/edwardtan/git/solid-new/docs/DECISIONS.md is my ruling on your first read
(`docs/notes/2026-12-06/review-ai-status1.md`); the engineer's hand-back with my reading
is `status1-handback-3.md` in docs/notes/2026-12-07/ ; its logs are in
/private/tmp/claude-501/s/283008210176/scratchpad/status1/ (r20 to r34). Clean means: no
loss of work, no wrong part or number, no false sentence. You change and commit nothing.

## What is claimed

- **Finding 1, the cause**: after Unsuppress on the enclosure 18 nested rows got their
  exact answers 0.5 to 12 s apart and one root build its exact display answer at +33 s;
  the old `settled()` became true only at +67.7 s, while the Mirrors' counts had been on
  the tree at +3.0 and +4.8 s. **Now a notice is said in the take the window shows it**:
  on the hidden window the counts appear in the tree and in the status in the same 0.4 s
  sample, and a rename 5 s later says only "Renamed to Sketch Z", through +80 s.
- On `63259ed6`, with the gate holding the long build, the long cell has 30 faults (the
  counts on the tree and not said; the rename saying them later); N-139's case 3 ("Hole
  1 (5 of 5)") not said.
- **A hidden part** is said hidden: "Showing Box 1" was said of a hidden part in 14 of
  14 orders, and the earlier round passed because it hid a Box, which hides nothing; the
  Hide column failed 3 of 46 cells.
- **The bar is a sketch's or Delete's question's**: no health is added to a sketch's
  words or to Delete's question; it is said again by the command that ends them. The
  discard prompt of New was left out (a test expects a failure on the bar while it
  stands): **I have ruled it in (decision N-163); a commit for it will come on top of
  this head while you read. I will tell you its hash; read it last.**
- **The small ones**: Delete's hint counted as shown only where shown; the visit's
  notice left out only beside its own words said again, by value; the table states its
  expected receipts and an empty one fails.
- **Each piece out** (long cells one order each): every part 232 of 568 cells; true
  claim 53 of 568; settled notice 9 of 571 and all three long cells; edit compose 0 on
  the old cells, and 11 faults each for findings 1, 2 and 3 on the new check (the
  status before any answer).
- Of your part `lone-draft60`: the body shown is `draft_preview`, the profile extruded
  straight with no draft, shown as the failed row's repair preview.
- Runs on `ce31ef25`: the app's crate 1028; demos 34; the model's file tests 3 and 7. On
  `c5cd124c` (one test and the changelog more): the two named-cell tests.

## What is asked, in this order

1. **Your finding 1 on the hidden window, by your own steps**, on this head: the
   enclosure, Hole 1 switched on; sample the tree's rows and the status together until
   every build has ended (your 46 s and 62 s figures): each count is said in the sample
   its row shows it; an unrelated edit made 5 s after (a rename), and one made at 20 s
   and at 40 s (while the long build is still pending), gets its own receipt and nothing
   else, to the end. Then the other way: **a count that changes late** (an answer that
   arrives after the first and changes a row's count or mark): the tree and the status
   change together, and no notice is said twice or lost.
2. **Is anything now said too early or of the wrong edit?** The rule is "what the tree
   last showed for that row before the edit". Two edits in quick succession, each
   changing a different row's count: each notice goes with the status of the take its
   row shows it, and is not laid to the later edit's receipt in a way a designer would
   read as caused by it. An Undo while the first is pending. A failure that arrives
   while a count is pending.
3. **A hidden part**: your finding 2's steps; then a part hidden while it fails, shown
   again; two parts, one hidden and failing, one shown and failing; "P is hidden" where
   "Showing Y" or "Nothing of P is shown" stood: each true of the window.
4. **A sketch open and a question standing**: your findings 3 and 4; then: a failure
   that arrives while a sketch is open (the bar stays the sketch's; the tree marks the
   row; Finish or Cancel says the health); Delete's question with a failure arriving
   (the bar stays the question's; answering it either way says the health). **New's
   discard prompt** on `c5cd124c` as it is (what the bar shows when a failure arrives
   while it stands, and what the second New then does), and again on the commit I will
   name.
5. **Each piece out, yourself**: every part, true claim, settled notice, edit compose
   (the new check): cells with faults beside 232, 53, 9 and the three long cells, 11.
   The gate that holds the long build in the table: is the long cell's order of answers
   the window's (the trace r20), or one a window never gives?
6. **The small ones** of N-159 (4), each in a line: Delete's hint; the table's expected
   receipts (an empty expectation fails); the visit's notice by value (no
   `text.contains`): `grep` the delta for `contains(`.
7. **`lone-draft60` and `bracket-draft80`** (your parts): what the window shows and
   says now; is "the extrude without its draft" said as what it is (a preview of the
   failed row's repair), and is that sentence in the changelog's known list?
8. **The changelog's section** for this branch: each sentence the delta changed; the
   known list (the one-line bar cuts a long status; a first Extrude whose draft fails).
9. **Runs**: the app's `health_table` and `orders` tests (they are slow: do not read a
   slow test as hung before the seconds in `tools/gate/hang-seconds`); the model's two
   file tests. The engineer's whole app crate and 34 demos on `ce31ef25` are relied on:
   say so.

## Rules that are not negotiable

As in your first brief, all of them: the app is started by hand only as
`MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<yours> SOLID_LOCK_DIR=<yours> <binary> --remote
<a COPY of a file, or a new path, in your scratch folder> > app.log 2>&1 &` and stopped
with `solid-remote N quit` (pgrep that it has gone). **The binary has no `--help`: `solid
--help`, a bare `solid` or any unknown flag opens a real window on the owner's screen.
Never start it in any other form.** Never kill, pkill or TaskStop a running app; never
touch a `solid` process you did not start. Never press Open, Import STEP, Save As, Export
STL or Export STEP in a window; never Save a document with no path (New's prompt is
probed on a document that has a path, in your scratch folder). **Never type `patch`**
(`git apply` / `git apply -R` or `/usr/bin/patch`), nor `log`, `ni`, `ns`, `nrb`, `nrd`,
`myip`, `myip2`. No network requests, no installs. `../mp/makepad`, `../mp/relax`,
`../solid` are read-only. Nothing is changed in the shared checkout or under
`docs/notes/`; never bare `git stash`; your worktree's `git status --short` is empty
when you finish; private copies, logs, parts and pictures go in
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAI/r2 . Offline builds,
`CARGO_BUILD_JOBS=6`; the machine is shared with four other workers: one heavy run at a
time. If the permission check refuses a command, do not work round it: list the probe
as not run and say what was refused. If I say "stand still", finish the command you are
in and start no build, test or app until "go on". Times from `date`. Every figure comes
from a command's own output; list every probe you did not run.

## What to hand back

About ninety minutes. Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAI/review-ai-status1-2.md . Your
final message, at most 300 words, leads with **Clean** or **Not clean**, then items 1 to
8 each in a line or two, findings worst first with steps an engineer can repeat and the
saved file, the runs with counts, what you did not run.
