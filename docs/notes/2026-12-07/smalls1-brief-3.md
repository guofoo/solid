# `smalls1`, third round: N-166 (3) met for the fields; the cells the status table is owed (decisions N-178, N-175 (4))

To the engineer of `smalls1`, resumed, in your own worktree
(/Users/edwardtan/git/solid-new/.worktrees/v019, branch `smalls1`, head `0c4c694f`).
`status1` is on `main` since 14:57 (`8b4b1125`), and `close1` since about 15:10.
`smalls1` is for v0.34.3; nothing of yours is late.

## Read first

- In /Users/edwardtan/git/solid-new/docs/DECISIONS.md on `main`: **N-178** (the ruling on
  review AJ's second read), N-166 (3) (what it holds you to), N-175 (4) (the cells owed to
  the status table), N-165 and N-175 (the status: a failure wherever it stands, a notice
  only in its own command's receipt).
- /Users/edwardtan/git/solid-new/docs/notes/2026-12-07/review-aj-smalls1-2.md : review AJ's
  second read. Its evidence: `docs/notes/2026-12-07/review-aj-2-evidence/f2-sites-back.diff`
  (the twelve field sites put back to `show_number`) and its log.
- /Users/edwardtan/git/solid-new/docs/notes/2026-12-07/review-ai-status1-3.md : the last
  sections (the read of `a6ef9e53`): the table finding on the hold's switch.

## What to do, in this order

1. **`git merge main`** into `smalls1` (your branch sits on `status1`'s first head; `main`
   now holds its last, `a6ef9e53`, and `close1`). Resolve; no test of either side is
   dropped or weakened (N-069). If a cell of `status1`'s tables fails on the merged head
   because of a repair of yours, tell me which before changing it.
2. **F2b (N-178): N-166 (3) as written.** With review AJ's diff applied (the twelve sites
   back to `show_number`), the tree must not compile, or cells must fail. Either the sites
   cannot be given a text but by the field's function (a type the panel's field takes that
   only that function makes), or the table reads each field's text from the panel as the
   window builds it. Build the smaller. **The reviewer's diff is the test of it**: apply
   it in a private copy (`git apply`, never `patch`), show what happens, in the hand-back.
3. **N-175 (4), owed to the status table** (`app/src/refresh/tests/health_table.rs`,
   `app/src/health.rs`): a cell with a selected short row (said without its name); a cell
   on the "N more rows have notices" path; combine and repeat notices read at every take
   and not only in named cells; the stale comment at `app/src/state.rs:219`.
4. **Review AI's table finding on `a6ef9e53`:** `STATUS1_OUT_HOLD=1` fails none of D's
   three cells (`finding_d_*`), which commit `ec99dcb0` names for it; only "short: a
   sketch opened beside a short count" in the named full-count cell feels it. Either a D
   cell is made to feel the hold (a failure or a short notice standing while the question
   or the cue stands), or the changelog and the table's comment say truly which cell
   holds it. Show the switch out failing what you name.
5. The changelog, as a commit of its own; every quoted sentence and number one you ran.

Each repair is done when its test fails with the repair taken out; show that for each.

## The release check

A release check of v0.34.2 starts at about 15:15 and runs alone for two to three hours.
**Until I send "go on" you start no build, no test and no app.** You may read, merge and
write all through it: do item 1's merge and resolution, and write items 2 to 4 as far as
you can without a build. If you have written all you can, say so in one line and wait.

## Rules

Every rule of your earlier briefs binds as before, all of them: your worktree only; the
app only hidden with private folders, stopped by `quit`; the binary has no `--help` (it
opens a real window); never `patch`, `log`, `ni`, `ns`, `nrb`, `nrd`, `myip`, `myip2`; no
network; never bare `git stash`; never rewrite history. **A run of more than a minute is a
task you can stop, never a detached script; a rule-out is never made in a tree a run is
building from** (N-179). You run the whole test crate of every crate whose tests you
touched (N-130): the app's whole crate and the 34 demos once, on the final head, after
"go on".

## Hand back

The head's hash in one line when the code is committed. The final message, at most 250
words: **Can this be merged** first; the commits; review AJ's diff applied (does not
compile, or which cells fail); the new cells and what each fails without; the hold's
switch; the runs with counts and the head each ran on; what you did not run.
