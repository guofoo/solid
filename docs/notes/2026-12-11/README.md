# Notes of 2026-12-11

Before this: `../2026-12-08/README.md` (v0.34.2 tagged; three engineers and a tester
started on Fable 5.2 at 23:05). Nothing ran between 23:08 on the 8th and 14:50 on the
11th: the account's weekly limit ended all four agents within one to three minutes of
their start, and it reset on the 11th at 13:00.

## State at 14:56 by the clock: the owner's new rule (a mix of Codex and Opus, N-186); four workers started

- **The owner, at about 14:50: "continue, with the updated instructions: all subagents
  should be mix of codex using astra 6.3 and claude opus 5.5."** Decision N-186;
  `AGENTS.md` ("Who does what") says it. It lifts N-124's stop on Codex and replaces
  N-184. Codex's model id is `gpt-6.3-astra` (the CLI's own configuration; version
  0.177.1; a one-word trial from an empty folder answered at 14:53).
- **What the four Fable agents left** (one to three minutes each): `refgone2`
  merged `main` (`b7145277`) and moved its changelog section under v0.34.3
  (`bde1c82d`), with `app/src/edge_edit.rs` still uncommitted; `smalls1` merged
  `main` (`f3ac28fd`); `close2`'s set the draft aside (clean at `3543fbbe`; the
  draft is in `../2026-12-07/handover/`); the tester saved nothing. **A hidden app the
  tester had started on the 8th was still running** (two days, fifteen hours); I closed
  it at 14:53 by its remote client's `quit`. None of the agents of the 7th and the 8th
  can be reached from this session (it lists none): every branch has a fresh worker.
- **Started at 14:55, four of five places:**
  | work | kind | where | how it reports |
  | --- | --- | --- | --- |
  | `refgone2` (first: the edge called gone) | Claude, Opus 5.5, agent `a6f3a2c24e8ac7c64` | `.worktrees/refgone2`, from `bde1c82d` | a hand-back message |
  | `close2` (N-182) | Codex, `gpt-6.3-astra`, high; session `01a26751-ce78-79d0-963c-c9b9df2c754a`; my task `bk1qshp7k` | `.worktrees/v015`, from `3543fbbe` | the scratchpad's `codex/close2/`: `head.txt`, `report.md`, `last.txt` |
  | `smalls1` (N-178) | Codex, `gpt-6.3-astra`, high; session `01a26751-cea1-7042-a88c-e46e02e8c271`; my task `bcx1iw5xg` | `.worktrees/v019`, from `f3ac28fd` | `codex/smalls1/`, the same |
  | the thirteenth by-hand session, on the tagged build | Claude, Opus 5.5, agent `ab9850d4814909dbf` | the scratchpad's `tester13` | a hand-back message; `tester13/report.md` |
  The Codex prompts are kept here (`close2-codex-prompt.txt`,
  `smalls1-codex-prompt.txt`). A Codex run is started as
  `codex exec -m gpt-6.3-astra -c 'model_reasoning_effort="high"' --disable computer_use -s danger-full-access -C <worktree> -o <dir>/last.txt - < <dir>/prompt.txt > <dir>/codex.log 2>&1`,
  as a task of mine that can be stopped; a follow-up goes to the same session
  (`codex exec resume`).
- **Reviews, each by the other kind than the writer:** `refgone2` (Claude-written) by
  a Codex reviewer with review AG's reports 5 and 6; `close2` and `smalls1`
  (Codex-written rounds) by reviewers on Opus 5.5 with the earlier reports (AK's four
  reads; AJ's two). The fifth place is kept for the first of them.
- **Owed:** the grade of v0.34.2 after the by-hand session; a box for v0.34.3 when the
  first branch has a clean read.

## State at 14:57 by the clock: the fifth place: a Codex review of `refgone2` started on what is settled

- **Review AL of `refgone2`** (Codex, `gpt-6.3-astra`, extra-high effort; session
  `01a26753-3271-7eb2-8314-044bb9b67b2f`; my task `by8idab41`): in `.worktrees/audit`, detached at `bde1c82d`; its
  folder is the scratchpad's `codex/review-refgone2/`; its prompt is
  `review-refgone2-codex-prompt.txt`. It is of the other kind than everyone who wrote
  or read the branch (N-108). It starts now, beside the engineer, on what N-180 settled
  (`07120081`, `667f4067`, the two merges): the rule-outs review AG's sixth read did
  not finish, the known faults replayed, a step to the side, the merges. The
  engineer's four items are named to it as in work, not findings. It gets the
  engineer's new head by a follow-up to the same session.
- **At work, five:** Codex three (`close2`, `smalls1`, review AL), Claude on Opus 5.5
  two (`refgone2`'s engineer, the by-hand tester).

## State at 15:09 by the clock: the platform the owner updated on the 10th does not build (N-187); a copy of the old one for the repairs; the port briefed and waiting for a place

- **Found at 14:58** by `refgone2`'s engineer, and by each Codex run on its own: the owner
  moved `../mp/makepad` to branch `work` at `57c69fb07` on 2026-12-10 11:56 (from `main`
  at `15cf31c3a`, where v0.34.2 was built), relax to `044548143`. The facade
  (`vendor/csg_brep_model`) has six errors against it. **Neither `main` nor the tag
  builds in the main checkout today.**
- **Decision N-187.** (1) A copy of the old platform, `.worktrees/mp-v0.34.2/` (`git
  archive`; nothing changed in the owner's checkouts), behind the link `.worktrees/mp`
  since 15:01: every worktree builds against it. (2) A trap met at once: the copy's old
  file times made stale artifacts read as fresh; every file was given the current time at
  15:03:37, and a build of the facade at the tag then compiled 73 crates and passed
  (the scratchpad's `gate-snapshot-facade.out`). **No result of a worktree build before
  15:04 today counts.** `refgone2`'s engineer cleaned its target and rebuilt (its own
  finding, at the same minute as mine). The three Codex runs each use a private copy of
  the tree and of the old platform with a target of its own (`codex/<name>/mp`,
  `tree` or `product` or `src`). (3) **The port, `port1`**: worktree
  `.worktrees/new/port1` (the only one that reaches the owner's checkout, by
  `.worktrees/new/mp`), brief `port1-brief.md`, the platform's change to the types in
  `platform-csg-types-15cf31c3a-57c69fb07.diff`. **It waits for a place** (five are at
  work); the by-hand tester's place is expected first. Its facade commits are read by me
  (N-085); every changed number comes back as a table and I rule.
- `ARCHITECTURE.md`'s platform lines now say which revisions were in place when (the
  update of 12-04 had never been recorded).
- **To do at the port's merge:** point `.worktrees/mp` back at `/Users/edwardtan/git/mp`,
  `cargo clean --release` in every worktree before its next build, each branch merges
  `main` and runs its whole runs once more.

## State at 15:34 by the clock: the thirteenth by-hand session reported; v0.34.2 graded 81 (N-188); the port's engineer has the freed place

- **The thirteenth by-hand session** (Opus 5.5, on the frozen tagged build, 14:55 to 15:29):
  three parts finished, about 30 volumes at the hand figure, nothing lost, no crash.
  Marks 22/25, 21/25, 15/20. Its report whole: `by-hand-13-report.md` (the last section
  is the report; it could not write `report.md`, so this is its `notes.md`). Its 24
  parts: `by-hand-13-parts/*.solid.unchecked`. **They carry that name because the check
  that lets a part in as `.solid` (N-122, N-131) cannot run on `main` today** (the main
  checkout does not build, N-187): rename and check them at the first merged-tree check.
  The eight pictures its findings cite: `by-hand-13-pics/`. No app left running.
- **The grade of v0.34.2: 81 of 100** (mine: code 17 of 20, record 6 of 10), written into
  the entry of v0.34.2 with the session's account and its three corrections to the entry.
  Decision N-188: what the session found is v0.34.4 (`seed1`, `points1`, `arc1`,
  `smalls2`), started as places come free. The roadmap has the row; the README's status
  line says the grade and that the tree does not build on the updated platform.
- **`port1`'s engineer** (Claude, Opus 5.5, agent `ad910ed4f1a8a748f`) started at 15:31
  in `.worktrees/new/port1`, in the tester's place.
- **At work, five:** `refgone2`'s engineer (Opus), review AL (Codex), `close2` (Codex),
  `smalls1` (Codex), `port1` (Opus).

## State at 17:10 by the clock: `close2` handed back by its Codex engineer; review AM (Opus) started on it; `refgone2` and `port1` in their long runs

- **`close2`** (Codex, ended 17:09, exit 0): head `89f453d0` (code and cells
  `7f9693ae`, changelog `89f453d0`), clean tree, "can be merged after independent
  review". Its report: `close2-handback-codex.md`; its rule-out diffs and logs:
  `close2-evidence/`. Its word: AK-3's three scripts pass (moves of 0.003 and 0.001 mm,
  each said); the commit's check out fails 26 cells, the cue's order out 12; 1,083 app
  tests, 34 demos, 3 and 7 file tests, all in a private copy on the v0.34.2 platform.
  Two things given to the reviewer: it changed its own new cells' expectations after they
  first failed, and the cue can predict vertical where the receipt says "was not squared".
- **Review AM of `close2`** (Claude, Opus 5.5, agent `a00fd75ecb317e78b`, the other kind
  than its writer): `.worktrees/reviewA` detached at `89f453d0`; scratch `reviewAM/`.
- **`refgone2`** (16:36): code `97a3513f`, changelog `3ae30b6e`, `main` merged again at
  `899ff6dd` (no code since `97a3513f`); every rule-out fails its cells (its word); the
  whole runs started 16:36 on `899ff6dd`. Review AL (Codex) is still on `bde1c82d`: it
  gets `899ff6dd` by a follow-up when its run ends.
- **`port1`**: compiles on makepad `57c69fb07` (head `2528fb2a`); my read of its facade
  commit `9e9883ea`: no change asked (`architect-read-port1-facade.md`); long runs since
  15:40.
- **The machine:** load 70 to 90 on 18 cores at 16:35 (`refgone2`'s engineer's word and
  `uptime`), 51 at 17:10: five workers, three of them with a private copy of the tree
  building from nothing, and the owner's own programs. Every long run takes hours.
- **At work, five:** `refgone2`'s engineer (Opus), review AL (Codex), `smalls1` (Codex),
  `port1` (Opus), review AM (Opus).

## State at 18:31 by the clock: `smalls1` handed back by its Codex engineer; review AN (Opus) started on it; the port's first difference

- **`smalls1`** (Codex, ended 18:30, exit 0): head `988cc161`, clean tree, "can be merged
  after independent review". Report: `smalls1-handback-codex.md`; rule-out diffs, logs
  and runs: `smalls1-evidence/`. Its word: review AJ's diff applied compiles and fails
  nine panel tests; each new status cell fails with its repair out, and
  `STATUS1_OUT_HOLD=1` now fails D; app 1,103 passed, 0 failed, 4 ignored; file tests 3
  and 7; 34 demos; in a private copy on the v0.34.2 platform. Not run by it: the whole
  of model and engine, the volumes, the hidden window. **Its last commit renames a
  fixture (`app/src/history/lost_picks.rs` to `lost_picks_tests.rs`) so that the guard
  of the seam passes: the first thing the reviewer is asked to judge.**
- **Review AN of `smalls1`** (Claude, Opus 5.5, agent `a7cf23e6b7d874559`):
  `.worktrees/reviewB` detached at `988cc161`; scratch `reviewAN/`.
- **`port1`** at 17:48 on `2528fb2a` (its word): kernel 2589 passed, 0 failed; facade 44
  passed, 0 failed, 10 ignored; demos 34 passed; volumes 39 as recorded. The solver
  comparison at 363 of about 828 with **one failure so far**:
  `fully_fixed_edits_match_review_j_baseline` (a refusal names one more relation,
  "Coincident: Point 1, Origin"; its reading: platform commit `f748b1293` pins every
  singly-held Fix exactly, so a stalled solve's residual lands on the origin's
  coincidence). It will probe every row of that table after the runs. The whole suite
  is still to run.
- **Review AM of `close2`**: waiting on its own runs (since about 17:45).
- **The machine:** load 75 at 18:30.
- **At work, five:** `refgone2`'s engineer (Opus, whole runs), review AL (Codex),
  `port1` (Opus), review AM (Opus), review AN (Opus). **Codex one, Claude four: the
  next places go to Codex** (the pieces of v0.34.4) to bring the mix back (N-186).

## State at 19:18 by the clock: the port's table of differences (eight rows) and my rulings on it (N-189)

- `port1` at 19:15 (its word): solver comparison 822 passed, 6 failed, 4 ignored (828 and
  0 on the old platform); demos 34, volumes 39 as recorded; the whole suite running, one
  app test failed so far (a body of triangles' volume digits, not read). The table as it
  stood: `port1-differences-at-1915.md`.
- **Rulings (N-189), sent to the engineer at 19:17:** rows 4 (a zero-length line
  accepted), 6 (a part of the notes that no longer opens) and 2 (what relations make one
  stored as two numbers) are repaired in the engine, each with its existing test
  unchanged; rows 3, 5, 7 and the channels (poses that settle by up to 1.06e-7 mm) are
  accepted on four conditions shown by runs, and the records are written again only
  after the repairs, as one commit of records alone; row 1 (a refusal naming one more
  relation) waits for its probe; row 8 waits to be read.
- **What this means for v0.34.3:** the port is not a one-day piece. By N-187 (4), v0.34.3
  is tagged on the copy of the old platform if its three reviews are clean before the
  port is, and says so.

## State at 19:20 by the clock: N-189 (3) corrected (N-190): the port's repairs are two, not three

- The engineer stopped before building my ruling on row 2 and showed it could not pass
  the test unchanged: the failing record (`LEFT` in `one_pose.rs`) counts equalities the
  engine has never made one (ruling 6 (ii), not done), as the old solver's bits happened
  to leave them. My "which undoes `exact2a`" was false; I had ruled from the table's
  line without reading the test. Read since (lines 82 to 120, 188 to 192): it is as the
  engineer says.
- **N-190:** row 2 joins the accepted poses, on the same conditions and two more; the
  repairs that remain are row 4 (a zero-length line accepted) and row 6 (a part that no
  longer opens). Sent to the engineer.
- `port1`'s whole suite at this time: in the app's unit tests, 654 passed, 1 failed (its
  word).

## State at 19:27 by the clock: review AM of `close2` not clean (N-191); the branch is back with its Codex engineer

- **Review AM** (Opus 5.5, ended about 19:25): `review-am-close2.md`, its hand-back word
  for word (it could not write a file; its probes are in the scratchpad's `reviewAM/`).
  Not clean on one finding: on AK-3's own chains the commit drops the typed length of the
  side that swings under "follows from the close", which is false (three freedoms where
  there were two; the first edit then leans the side 7.5 degrees). **v0.34.2 as tagged
  does the same one to four pixels off the row.** Otherwise as N-182 asked: 32,764
  closes, none moved unsaid.
- **N-191:** a trade only where it adds no freedom; never under the swing; otherwise not
  squared and said. Follow-up to the engineer: `close2-codex-followup-1.txt`.
- **`close2`, second round:** the same Codex session resumed at 19:28 (my task
  `bpprrv2sk`; `codex exec resume` from the worktree; log `codex/close2/codex2.log`,
  last message `last2.txt`, report `report2.md`). The second read goes to the same
  reviewer (agent `a00fd75ecb317e78b`, by a message).
- **Owed to the record:** the fault of v0.34.2 (rows 406 and 409) goes into v0.34.3's
  changelog piece with figures from a run on the tagged build; I add a line under the
  corrections of v0.34.2's entry when those figures are in.
- **At work, five:** `refgone2`'s engineer (Opus, whole runs), review AL (Codex),
  `close2`'s engineer (Codex), `port1` (Opus), review AN (Opus).

## State at 21:56 by the clock: `refgone2` handed back; review AL not clean on three faults (N-192); the branch is back with its engineer

- **`refgone2`'s engineer** (Opus 5.5) handed back about 21:45: `refgone2-handback-opus.md`.
  Head `899ff6dd`; its word: model 857, engine 458, app 1,090, 34 demos, 39 volumes, all
  on the v0.34.2 platform.
- **Review AL** (Codex, on `bde1c82d`): `review-al-refgone2-codex.md` is its report as it
  stood at 21:24; its run was still replaying two demos (a missing fixture and a changed
  click in its own copy, by its own account). The final text replaces this file when the
  run ends. Five findings: two stored picks found as one edge are counted twice and saved
  as one name twice; a capital letter changes a row's name in the notice (and in
  `status_lost`, which v0.34.2 has too); Delete is silent about a Chamfer on a rim that
  stays split (this branch's own regression); the notice is cut short at 1320 x 900 (the
  layout's, `smalls2`); two sentences of the changelog.
- **N-192:** the rulings. **Follow-up to the engineer:** `refgone2-followup-1.md`, sent by
  a message at 21:55 to the same agent (`a6f3a2c24e8ac7c64`). The second read goes to the
  same Codex session (`01a26753-3271-7eb2-8314-044bb9b67b2f`, by `codex exec resume`
  once its run has ended), and covers the four hand-over items with the repairs.
- **`port1`:** its whole suite still running (its log last written 21:54); one file
  changed and not committed (`crates/engine/src/sketch/solver.rs`).
- **At work, five:** `refgone2`'s engineer (Opus, second round), review AL (Codex, ending),
  `close2`'s engineer (Codex, second round), `port1` (Opus), review AN (Opus). The next
  free place goes to `points1` on Codex (brief `points1-brief.md`).

## State at 22:01 by the clock: `close2`'s second round handed back; the second read is with reviewer AM

- **`close2`'s Codex engineer** ended its second round at 21:56 (exit 0):
  `close2-handback-codex-2.md`, its replays `close2-round2-replays.md`. Head `b2b374a1`
  (code `6b9ad666`). Its word: at AK-3's rows and at rows 406 and 409 the close is now
  not squared, nothing moves, every typed length is kept (three freedoms, Line 4 still
  30 mm after Length 2 to 50); app 1,087, 34 demos, file tests 3 and 7.
- **What I read in it and have not ruled:** the changelog's own first example (30 right,
  40 up, Alt and 30 towards (0, 40.007)) is now "was not squared", while the cue still
  says the last corner moves 0.007 mm to (0, 40). The cue announcing what the commit
  does not do is listed as a known limit "on any chain". Whether "commit what the cue
  says" (swing to where the circle touches, keep every typed length, square) is the
  better answer at those rows is mine to rule after the second read: question 6 to the
  reviewer measures what a designer gets who adds Vertical by hand.
- **The second read:** reviewer AM (the same Opus agent `a00fd75ecb317e78b`, by a message
  at 22:01; worktree `.worktrees/reviewA`, to be moved to `b2b374a1`). Seven questions,
  in my message (N-191 on the grid; the 12 changed expectations; no true older answer
  changed; the rule-outs; the cue; the step aside; its findings 2 and 3).
- **v0.34.2's changelog:** the false trade added under its corrections, with the figures
  the reviewer and the engineer both measured on the tagged build.
- **`points1`:** branch made in `.worktrees/v016` from `main`; its Codex prompt is
  `points1-codex-prompt.txt`. Not started: it waits for review AL's run to end.
- **At work, five:** `refgone2`'s engineer (Opus), review AL (Codex, ending), `port1`
  (Opus), review AN (Opus), review AM's second read (Opus).

## State at 22:31 by the clock: review AL ended (not clean, as ruled in N-192; two gaps in the tests added); `points1` started on Codex

- **Review AL** ended at 22:30 (exit 0, its worktree clean, nothing of its left running):
  `review-al-refgone2-codex.md` is now its final report with its last message;
  `review-al-evidence/` holds the parts (as `.solid.unchecked`), its tests and its narrow
  changes. The five findings stand as ruled (N-192). New at the end, two gaps in the
  tests and no fault of the build: the failed-Chamfer guard is held by no test of its
  own, and one face remaining at an end that two faces make is held by none. Both sent
  to the engineer at 22:31 as an addition: a cell each, shown failing under the reviewer's
  narrow change. Its second read (the four hand-over items with the repairs) is by
  `codex exec resume` of session `01a26753-3271-7eb2-8314-044bb9b67b2f`.
- **`points1`** (v0.34.4, N-188): a Codex engineer on `gpt-6.3-astra`, high effort,
  started at 22:31 in `.worktrees/v016` on the branch `points1` (my task `bhjom7kyr`;
  session `01a268f3-0811-7b12-8f51-0b18b88565ce`; folder `codex/points1/` in the scratchpad).
- **Seen and not touched:** a `solid` window the owner started from their own terminal at
  20:34 in the main checkout (`samples/plate.solid`).
- **At work, five:** `refgone2`'s engineer (Opus), `port1` (Opus), review AN (Opus),
  review AM's second read (Opus), `points1` (Codex). `arc1` (Codex, prompt
  `arc1-codex-prompt.txt`, worktree `.worktrees/v017`) takes the next free place.

## State at 23:29 by the clock: review AN clean, `smalls1` merged (N-193); v0.34.3 is cut on 12-12 at 16:00; `arc1` started on Codex

- **Review AN** (Opus 5.5) handed back clean on `988cc161`: `review-an-smalls1.md`, word
  for word. One small thing left and said in the changelog piece (Fillet's panel with a
  part's last row selected).
- **The merge:** `14d94b98` on `main`, made in the `gate` worktree (which now stands at
  it). The merged tree is the reviewed head in everything but the changelog, the README
  and `docs/`; the reviewer's runs stand for it; nothing was run again by me.
- **N-193:** the merge, and the timebox: v0.34.3 is cut on 2026-12-12 at 16:00 with what
  is merged after a clean review by then.
- **Open branches after the merge:** `refgone2` conflicts in `health_table.rs`,
  `crates/engine/src/part_reference.rs` and the changelog: its engineer was told at 23:27
  to merge `main` before its whole runs and how (N-069). `close2`: the changelog only.
  `port1`: nothing. `points1` (started before the merge) merges `main` at its hand-back.
- **`arc1`** (v0.34.4, N-188): a Codex engineer on `gpt-6.3-astra`, high effort, started
  about 23:28 in `.worktrees/v017` on the branch `arc1`, at `main` with `smalls1` in it
  (my task `bn2me6r2y`; session `01a26927-3033-79d1-afaa-47106c6c2066`; folder
  `codex/arc1/`; prompt `arc1-codex-prompt.txt` as sent).
- **At work, five:** `refgone2`'s engineer (Opus), `port1` (Opus), review AM's second read
  of `close2` (Opus), `points1` (Codex), `arc1` (Codex). Free worktrees: `reviewB`,
  `audit` (kept for review AL's second read), `v018`, `v019` (the branch `smalls1` is
  merged), `tester`, `fixhist`.

## State at 23:34 by the clock: the port's whole suite ended (13 failures, seven new rows); ruled as N-194

- **`port1`'s engineer** reported at about 23:30: on `2528fb2a`, 16:53 to 23:28, 2,487 passed,
  13 failed, 8 ignored (the old platform: 2,500, 0, 8). Six failures are rows 1 to 7;
  seven are new, rows 8 to 14. Its table as it stood: `port1-differences-at-2340.md`.
- **N-194:** rows 10, 11 and 12 are repairs in the engine (their tests unchanged); row 1
  is judged relation by relation after row 12's repair; rows 8 and 9 (two volumes
  written three places coarser) are not accepted until the cause of the bound is known;
  row 13 (a) waits for a probe, 13 (b) and 14 accepted on conditions. Sent to the
  engineer by a message at 23:34.
- **The port and the cut:** with five repairs and two open judgements it is unlikely to
  merge by 12-12 16:00; v0.34.3 is then tagged on the copy of the old platform (N-187 (4)).
- **At work, five:** as before (`refgone2`'s engineer, `port1`, review AM's second read,
  `points1`, `arc1`).
