# Notes of 2026-12-12

The state before midnight is in `docs/notes/2026-12-11/README.md` (its last entries: `smalls1`
merged, N-193; the port's rows ruled, N-194). The cut of v0.34.3 is today at 16:00 (N-193).

## State at 00:06 by the clock: each worker's share of the machine is four threads (N-195)

- **Measured at 00:05:** load 73 to 79 on 18 cores (6 performance, 12 efficiency). Three
  whole runs of the app's test crate, one per worker, used 1,484% of a core between them:
  a test binary starts 18 test threads.
- **N-195:** `CARGO_BUILD_JOBS=4` and `RUST_TEST_THREADS=4` on every cargo command of a
  worker that shares the machine; a release check, alone, sets neither. In `AGENTS.md`
  and in the briefs' rules block (`codex/common-rules.md` in the scratchpad). The owner
  asked how such a limit is given; the numbers are mine and theirs to change.
- **Told by a message at 00:06:** `refgone2`'s engineer, `port1`'s engineer, reviewer AM (from
  their next run; nothing running is stopped). `points1` and `arc1` (Codex) get it at
  their next round.
- **Owed:** the wall and CPU time of the next whole run of the app's crate under the
  limit, against 10,339 s (review AL, 2026-12-11).
- **At work, five:** `refgone2`'s engineer (Opus), `port1` (Opus), review AM's second read
  of `close2` (Opus), `points1` (Codex), `arc1` (Codex).

## State at 00:08 by the clock: the port's repairs of rows 6, 10, 11, 12 done (its word); rows 4 and 1 ruled (N-196)

- **`port1`'s engineer** (a message at about 00:07): rows 6, 10, 11 and 12 repaired, tests
  unchanged, being committed one by one with rule-outs; every repair gives the same
  answers on v0.34.2's tree on the old platform. It asked three rulings.
- **N-196:** row 4's second candidate dropped; four cells of `main`'s record corrected in
  the records commit (v0.34.2 accepts Coincident of a line's own ends there: its fault);
  row 1's cut at 1e-8 of the largest miss accepted as a stopgap, held by removal tests.
  The follow-up piece is `conflict1` (the platform's own `Report.conflicts`), after the
  port merges; on the roadmap.
- **Owed by the port before its review:** rows 8 and 9 (not ruled), row 13 (a), the
  conditions of N-189 and N-190, the records commit, the merge of `main`, the final
  whole run under the four-thread share.
- **Owed by me when its changelog piece is in:** the sentence under v0.34.2's corrections
  on the zero-length line.

## State at 00:15 by the clock: `close2`'s second read not clean (N-197), third round started; the port's guard out and its axes ruled (N-198)

- **Review AM, second read** (handed back about 00:12): `review-am-close2-second-read.md`
  and its figures `review-am-close2-r2-figures.txt`. Not clean on one finding: the second
  round refuses true trades where a typed angle is a hair off an axis (272 cells of the
  grid; the rectangle with `30 179.9999` then leans 2 mm at the first edit). Everything
  N-191 asked is confirmed. Its whole run of the app's crate: 1 h 46 min wall, not under
  the four-thread share (started before it).
- **N-197:** what "follows from the close" means (no freedom of the sketch without the
  length changes it); the cue's promise becomes a later piece, `cue1` (on the roadmap).
- **`close2`, third round:** the same Codex session resumed at 00:14 (my task
  `bt2fa2neo`; follow-up `close2-codex-followup-2.txt`; outputs `last3.txt`,
  `report3.md`, `codex3.log` in `codex/close2/`). The third read is reviewer AM's
  (agent `a00fd75ecb317e78b`). If that is not clean: a fresh engineer (N-103).
- **`port1`** (a message shortly before this entry): seven commits since `2528fb2a` (rows 10, 11, 12, 6,
  4, 1, and the guard out), each with a rule-out by a run. **N-198:** the guard out is
  accepted; the axes of a freedom are asserted by meaning.
- **At work, five:** `refgone2`'s engineer (Opus), `port1` (Opus), `close2`'s engineer
  (Codex, third round), `points1` (Codex), `arc1` (Codex).

## State at 00:26 by the clock: the port's last open rows ruled (N-199); a platform regression for the owner

- **`port1`'s engineer** (a message shortly before this entry): row 14 corrected by itself (the current
  path settles 4, not 2; the platform's doing); rows 8 and 9 measured; row 13 (a) probed
  with two hand figures; row 13 (b) within 1.5 times and 6.5 times cheaper in CPU; the
  conditions of N-189 and N-190 with figures. Its changelog draft:
  `port1-changelog-piece-draft.md` (a copy, if it existed when this was written).
- **N-199:** rows 8 and 9 are the platform's (the mesh of a shelled curved body is worse
  since `f748b1293`, `csg_sdf` `surface_mesh.rs`): the two cells are kept as named faults,
  our bound and the rule untouched. **To the owner, with the figures.** Row 14 accepted
  on the corrected facts; row 13 accepted.
- **Left of the port:** the records commit, the merge of `main`, the final whole run, the
  Codex review, my N-085 comparison.
- **At work, five:** as at 00:15.

## State at 01:01 by the clock: N-199 corrected (N-200); the port's final whole run is going

- **`port1`'s engineer** (a message shortly before this entry): records commit `5282a742`;
  `main` merged (`078821b9`, no conflict); the final whole run started at 01:00 under
  four threads; the hand-back follows when it ends.
- **N-200, a correction of mine:** the coarse volume of rows 8 and 9 is what the window
  writes of the stand-in mesh until the exact body arrives ("about 900" on both
  platforms for the first cone; "about 1500" old, "about 1000" new for the second);
  afterwards 861.017 and 1,446.274 on both. What I told the owner at 00:26 was too
  strong, and I have said so. The platform's mesh is still worse (an STL of the stand-in:
  862.18 old, 864.77 new; 1,450.17 old, 1,464.11 new).
- **Row 14's line:** a staircase that snaps settles twice an edit on both platforms; CPU
  39.59 s old against 1.48 s new.
- **Next for the port:** its hand-back, then a Codex reviewer in a worktree under
  `.worktrees/new/` (the updated platform), and my comparison of the kernel's tests and
  the volume table (N-085).

## State at 03:28 by the clock: `refgone2`'s question answered (N-201); `points1` handed back and in review (N-202)

- **`refgone2`'s engineer** (a message read at 03:24): `main` merged into the branch
  (`503b950f`, `2797011e`), a seam test repaired (`fb4ed822`), and one cell where the two
  sides disagree. **N-201:** one cap of three for every short notice; the oracle of
  `smalls1` is extended. Then the app's whole crate under four threads, then its hand-back,
  then review AL's second read (the Codex session of the first read).
- **`points1`** (Codex) ended at 03:25: `points1-handback-codex.md`. Rulings 1 and 2 built;
  ruling 3 handed back. **N-202:** to review as it is; closing an outline over a Coincident
  is `weld1`, later.
- **Review AO** (Opus) started at 03:28 on a trial merge `ab2a9d43` in the `tester`
  worktree: `review-ao-points1-brief.md`.
- **`port1`:** its final whole run (started 01:00) is still going. The Codex reviewer's
  prompt is written (`codex/review-port1/prompt.template.txt` in the session folder) and
  waits for the hand-back and the head.
- **`close2`** round 3 and **`arc1`** (both Codex) are running.
- **At work, five:** `refgone2`'s engineer (Opus), `port1` (Opus), review AO (Opus),
  `close2`'s engineer (Codex), `arc1` (Codex).

## State at 03:32 by the clock: two briefs written ahead (N-203, N-204)

- `seed1-brief.md` (N-203: an idle repeat says why on its row, in its panel and in the
  suppression's receipt; not health on the bar, which corrects N-188 (2)).
- `smalls2-brief.md` (N-204: sentences read whole; a fillet's failure names the right
  edge; Fillet's panel; eight small sentences).
- Both start after v0.34.3's release check (N-193). Not yet briefed: `weld1` (N-202),
  `conflict1` (N-196, after the port), `cue1` (N-197, after `close2`).
- **At work, five:** as at 03:28. No hand-back since.

## State at 03:39 by the clock: `arc1` handed back and in review (N-205)

- **`arc1`** (Codex) ended about 03:36: `arc1-handback-codex.md`. No regression between
  the builds; the tangent arc built; the link measures its hand figure.
- **Review AP** (Opus) started at 03:39 on a trial merge `66cfbde3` in the `v019` worktree:
  `review-ap-arc1-brief.md`.
- `arc1` and `points1` conflict with each other in `app/src/sketch_ui.rs` and the
  changelog; each merges into `main` alone without a conflict.
- **At work, five:** `refgone2`'s engineer, `port1`, review AO, review AP (all Opus);
  `close2`'s engineer, third round (Codex). The two reviews of Codex branches had to be
  of the other kind; the next two places (the port's review, `refgone2`'s second read)
  are Codex's.

## State at 03:58 by the clock: N-195's measurement is in (N-206)

- **The app's whole crate under four threads** (`close2`, third round): 1,106 passed;
  real 11,523 s, user 32,685 s, sys 4,491 s. Log and times: `codex/close2/round3/app.txt`
  and `app.time` in the session folder (not copied: 1,100 lines of test names).
- 57 tests run over a minute: 29 in `refresh::tests::health_table`, 12 in
  `refresh::tests::orders`, 2 each in `refresh::tests::meanings` and
  `patterns::tests::circular_axis`, one each in twelve other places.
- **N-206:** the share stays; `testtime1` first after the release check; a reviewer does
  not rerun the app's whole crate on a head its engineer ran it on.
- `refgone2`: the oracle's commit is in (`84661d0c`); its whole run is going.
  `close2`: the third round's whole run passed; its hand-back has not come.
  `port1`: the final run is in the app's last tests (started 01:00).

## State at 04:16 by the clock: `close2`'s third round handed back; third read started (N-207)

- **`close2`** (Codex) ended at 04:14: `close2-handback-codex-3.md` (with its run
  timings). Head `b7aad797`.
- **Review AM, third read** (the same Opus reviewer, resumed at 04:16; worktree `reviewA`
  moved to `b7aad797`): asked for the cost of the new probe and its thread, a true trade
  refused by a failed probe, freedoms off the axes, the scale; no whole run of the app's
  crate (N-206).
- **At work, five:** `refgone2`'s engineer, `port1`, reviews AO, AP and AM (all Opus).
  No Codex worker is running: the next two places (the port's review, `refgone2`'s second
  read) are Codex's, and `testtime1`, `seed1` and `smalls2` are divided when they start.

## State at 04:49 by the clock: one failure in the port's final run, ruled (N-208)

- The port's final run (started 01:00) is in the model's tests: 1,804 passed, 1 failed,
  7 ignored at 04:48. The failure: `crates/model/tests/dimensions.rs:319`, a refusal that
  names "Fix: Point 1" where the Fix is not part of the conflict. **N-208:** row 12's
  repair names too much; the cell stands; the engineer narrows the repair (message sent
  about 04:49).
- Reviews AO, AP and AM are running; `refgone2`'s engineer is in its whole run.

## State at 05:31 by the clock: `close2`'s third read (N-209); a fresh engineer on the cost

- **Review AM, third read** (handed back about 05:27): `review-am-close2-third-read.md`,
  `review-am-close2-r3-figures.txt`. Every answer right; one finding: a close holds the
  window's thread 33 s beside 63 free arcs.
- **N-209:** a fixed number of solves; a fresh engineer (N-103).
- **`close2`, fresh engineer:** a new Codex session started at 05:30 in `.worktrees/v015`
  (my task `bw76mw1g9`; prompt `close2b-codex-prompt.txt`; outputs in `codex/close2b/`).
  Its session id is in `codex/close2b/codex.log`.
- Kept outside the temporary folder: `.worktrees/keep/main-bin-v0.34.2/` and
  `.worktrees/keep/common-rules.md` (files unused for some days were emptied at 00:01).
- **At work, five:** `refgone2`'s engineer, `port1`, reviews AO and AP (Opus); `close2`'s
  fresh engineer (Codex).

## State at 06:42 by the clock: `refgone2` handed back a second time; its second read started (N-210)

- **`refgone2`'s engineer** (Opus; read at 06:39): `refgone2-handback-opus-2.md`. Head
  `e679051c`. The app's crate under the limit: 1,110 passed, 0 failed (9,015 s wall,
  42,775 s CPU); 34 demos; 39 volumes; model 861 and engine 458 on `2797011e`. It does not
  show the three repairs' cells failing with each repair out.
- **N-210:** the second read is review AL's Codex session, resumed at 06:42 in
  `.worktrees/audit` (moved from `bde1c82d` to `e679051c`; my task `bofzicgxe`; prompt
  `review-al-refgone2-second-read-prompt.txt`; it writes `report-2.md`, verdict first, in
  `codex/review-refgone2/`). The removal runs are the reviewer's to show.
- A trial merge of `e679051c` into `main` has no conflict.
- `close2`'s fresh engineer has committed (`.worktrees/v015` is at `e6ac7fb8`) and is in
  its run of the app's crate.
- **At work, five:** `port1` (Opus), reviews AO and AP (Opus), `close2`'s fresh engineer
  (Codex), `refgone2`'s second read (Codex). Three Opus, two Codex.

## State at 06:51 by the clock: review AO of `points1` not clean on two findings (N-211); the branch is back with its engineer

- **Review AO** (Opus; handed back, read at 06:50): `review-ao-points1.md`, working notes
  `review-ao-points1-working-notes.md`. No work lost, no wrong part or number. Finding 1:
  a typed join stores an angle that follows already, and the legs can no longer be
  edited. Finding 2: the changelog says more than the build (the chain's own first corner
  is not joined by typing).
- **N-211:** a join keeps a size only where it takes a freedom away, and says what it did
  not keep; the self-close is a later piece, `selfclose1` (roadmap), and the changelog is
  made true here; the second round runs the app's crate without the three status-table
  modules.
- **`points1`, round 2:** the Codex session resumed at 06:51 in `.worktrees/v016` (my task
  `bk6dg01r5`; `points1-codex-followup-1.txt`; outputs `last2.txt`, `report2.md`,
  `codex2.log` in `codex/points1/`). Second read: review AO.
- `testtime1`'s brief is written (`testtime1-brief.md`): stage 1 is a measurement only.
- **At work, five:** `port1` (Opus), review AP (Opus), `close2`'s fresh engineer (Codex),
  `refgone2`'s second read (Codex), `points1` round 2 (Codex). Two Opus, three Codex.

## State at 07:49 by the clock: `close2`'s fresh engineer handed back (N-212); the fourth read starts with one targeted probe

- **`close2`, fresh engineer** (Codex; ended 07:43): `close2b-handback-codex.md`. Head
  `e6ac7fb8`. Two more solves a trade at any size; 63 arcs 0.315 s (was 34.682 s); the
  reviewer's own probes give the third read's answers (its word); the app's crate 1,116
  passed (6,032 s); 34 demos; engine 451.
- **Read by me:** the engine gets a call `probe_points`; the check now moves every free
  point at once. Possible gap: a body of several points that moves only together is
  moved by the mean of its points' moves, which is small; a second-order dependence on
  it may no longer be seen. A prediction, not a run.
- **N-212:** reviewer AM (Opus, resumed at 07:49) builds those cases first, on both heads,
  and hands back at once; then the rest of the fourth read. Its worktree `reviewA` is at
  `b7aad797` and it moves it to `e6ac7fb8` itself.
- **At work, five:** `port1` (Opus), review AP (Opus), review AM (Opus), `refgone2`'s
  second read (Codex), `points1` round 2 (Codex).

## State at 08:11 by the clock: the gap in `close2`'s cost repair is real (N-213); the branch is back with the fresh engineer

- **Review AM, fourth read, step 1** (07:52 to 08:06): `review-am-close2-fourth-read-step1.md`,
  figures `review-am-close2-r4-step1-figures.txt`. `e6ac7fb8` trades 33 of 216 constructed
  cases that `b7aad797` rightly refuses, and two chains through the Line tool (13 and 21
  corners). The body's measured move is the mean the reading predicted.
- **N-213:** one point dragged at a time again, over the chain's component only, within 64
  solver calls; over that a trade is declined; two drags a point if AM's cases allow; the
  component's walk exhaustive over relation kinds; N-209's bound of four is replaced.
- **`close2`, fresh engineer, round 2:** Codex session resumed at 08:11 in `.worktrees/v015`
  (my task `bzxiabkqs`; `close2b-codex-followup-1.txt`; outputs `last2.txt`,
  `report2.md`, `codex2.log` in `codex/close2b/`). Then reviewer AM, both steps.
- **At work, five:** `port1` (Opus), review AP (Opus), `refgone2`'s second read (Codex),
  `points1` round 2 (Codex), `close2` round 2 (Codex). Two Opus, three Codex.

## State at 08:39 by the clock: `refgone2` merged into `main` for v0.34.3 (N-214); four findings back to its engineer

- **Review AL, second read** (Codex; 06:42 to 08:36): `review-al-refgone2-second-read.md`;
  nine parts in `review-al-2-parts/` (`.solid.unchecked`). The first read's three findings
  are repaired and every repair fails its tests when taken out. No loss of work, no wrong
  part or number. Four findings: Delete overcalls a Chamfer after an earlier divider has
  gone; Edges drops one of two kinds on two picks of one edge; a row named "the edge" is
  capitalised; four changelog sentences.
- **N-214:** merged at `22022f0b` on N-101's definition, against the reviewer's wider
  headline, and said so. None of the four is a step back from `main`. The merged tree is
  the one the engineer ran whole. The changelog's four sentences corrected on `main`; the
  three code findings listed as left; the round for them is v0.34.4's.
- **v0.34.3 holds so far:** `smalls1`, `refgone2`.

## State at 08:41 by the clock: `points1` round 2 handed back and in its second read (N-215)

- **`points1`** (Codex; ended 08:40): `points1-handback-codex-2.md`. Head `c5812de4`. The
  join keeps a size only if it takes a freedom away and says what it left out. The app's
  crate without the status tables: 1,044 passed in 1,171 s (5,830 CPU seconds, against
  about 40,000 with them).
- **Second read:** review AO (Opus, resumed), `.worktrees/tester` at the trial merge
  `bbc78556` (`main` `f54e593e` with `refgone2`, and `c5812de4`). Narrow runs.
- **N-215:** `points1`, `arc1` and `close2` now conflict pairwise in
  `app/src/sketch_tools/relations.rs`: they merge one at a time; each later one merges
  `main`, its engineer resolves, its reviewer reads the resolution.
- **`refgone2`'s engineer** (Opus, resumed 08:39) has the four findings of the second
  read, for v0.34.4, and stops before its whole runs.
- **At work, five:** `port1`, review AP, `refgone2`'s engineer, review AO (Opus);
  `close2` round 2 (Codex). Four Opus, one Codex: the next places are Codex's.

## State at 08:55 by the clock: review AP of `arc1` not clean on one finding (N-216); the branch is back with its engineer

- **Review AP** (Opus; read at 08:54): `review-ap-arc1.md`. No wrong number. Finding 1: the
  joint at a tangent arc's far end gets no Tangent where v0.34.2 inferred one (the link
  saves 2 Tangents, not 4). Finding 2: an end 0.0001 mm off the line drops Line 1's
  Horizontal in silence.
- **N-216:** only the joint the gesture made is left out of the automatic Tangent; the arc
  is refused wherever an earlier relation would not be kept.
- **`arc1`, round 2:** the Codex session resumed at 08:55 in `.worktrees/v017` (my task
  `b0axmghug`; `arc1-codex-followup-1.txt`; outputs `last2.txt`, `report2.md`, `codex2.log`
  in `codex/arc1/`). Second read: review AP.
- **At work, five:** `port1`, `refgone2`'s engineer, review AO (Opus); `close2` round 2,
  `arc1` round 2 (Codex). Three Opus, two Codex.

## State at 08:59 by the clock: review AO's second read of `points1` in, two findings (N-217); the branch is back with its engineer for a short third round

- **Review AO, second read** (Opus; 08:41 to 08:56): `review-ao-points1-second-read.md`,
  `review-ao-points1-second-read-working-notes.md`. No loss of work, no wrong part or
  number. Finding A: a size the join left out is not said when a click closes the outline.
  Finding B: a joined size the solver refuses refuses the whole side.
- **N-217:** the note is said by whichever act commits the chain; a refused size is left
  out and said; a refused join places the end where typed.
- **`points1`, round 3:** the Codex session resumed at 08:58 in `.worktrees/v016` (my task
  `bmkn7o29m`; `points1-codex-followup-2.txt`; outputs `last3.txt`, `report3.md`,
  `codex3.log` in `codex/points1/`). Third read: review AO, on a new trial merge.
- **At work, five:** `port1` and `refgone2`'s engineer (Opus; each waiting on a run of its
  own at 08:58: the model's `exact_time` and `delete_table`); `close2` round 2 (its demos
  were running at 08:58), `arc1` round 2, `points1` round 3 (Codex). Two Opus, three Codex.

## State at 09:12 by the clock: `refgone2` round 3 and `close2` round 2 handed back, each in its next read (N-218)

- **`refgone2`, round 3** (Opus; read at 09:08): `refgone2-handback-opus-3.md`. Head
  `983ba2d7`. The four findings repaired, narrow runs only. **Third read first:** review AL
  (Codex, session resumed at 09:10 in `.worktrees/audit` at `983ba2d7`; my task
  `bmg85l6zz`; `review-al-refgone2-third-read-prompt.txt`; outputs `last3.txt`,
  `report-3.md`, `codex3.log` in `codex/review-refgone2/`). The engineer's whole runs
  (model, app with the status tables, 34 demos, volumes) come after a clean read.
- **`close2`, round 2** (Codex; ended 09:10): `close2b-handback-codex-2.md`,
  `close2b-handback-codex-2-report.md`. Head `6d67e980`. **Fourth read, both steps:**
  reviewer AM (Opus, resumed at 09:12), `.worktrees/reviewA` at the trial merge `bc60bf1e`
  (`main` `ddfe7e13` and `6d67e980`).
- **At work, five:** `port1`, reviewer AM (Opus); `arc1` round 2, `points1` round 3,
  review AL (Codex).
- **For 16:00:** `close2` is the one of the three sketch branches nearest a merge.

## State at 09:44 by the clock: `points1` round 3 handed back and in its third read (N-219)

- **`points1`, round 3** (Codex; ended 09:42): `points1-handback-codex-3.md`. Head
  `49ecc15d`. Findings A and B repaired by its word; the app's crate without the status
  tables 1,060 passed in 1,006 s.
- **Third read:** review AO (Opus, resumed at 09:44), `.worktrees/tester` at the trial
  merge `75d73f7c` (`main` `9a1367ed` and `49ecc15d`); its report will be `report-3.md`.
- **N-219:** the close's automatic directions stay ahead of the joined side's typed
  sizes; the status tables are skipped because they cannot reach the changed branch of
  `App::status`; the pending note is the thing to break.
- **At work, five:** `port1`, reviewer AM, review AO (Opus); `arc1` round 2, review AL
  (Codex).

## State at 09:47 by the clock: `close2` merged for v0.34.3 on a clean fourth read (N-220)

- **Review AM, fourth read** (Opus; 09:12 to 09:44): `review-am-close2-fourth-read.md`,
  `review-am-close2-fourth-read-figures.txt`. **Clean.** The one step back is the UI
  thread's time on a closing Return in a big sketch (1.1 s against 0.7; 3.1 s in the worst
  case found).
- **Merged:** `main` at `1c7790d3` (merge of `close2` `6d67e980`); the tree the reviewer
  read, but for documents. The changelog's piece now lists the cost with its figures.
- **`closework1`** added to v0.34.4 in the roadmap: the close goes to the worker by the
  work it will take; three truth cells for the walk.
- **In v0.34.3 so far:** `smalls1`, `refgone2` (second read), `close2`.
- **Next for `points1` and `arc1`:** each merges `main` and resolves in `relations.rs`
  against `close2`, and its reviewer reads the resolution.
- **At work, four:** `port1`, review AO (Opus); `arc1` round 2, review AL (Codex).

## State at 09:48 by the clock: `testtime1` stage 1 started in the free place (N-221)

- **`testtime1`, stage 1** (measurement only): a Codex engineer, session `01a26b5e-b06e-7e30-9fbe-0a5edbdee232`,
  started at 09:48 in `.worktrees/v018` on branch `testtime1` (from `main` `c3f1a445`); my
  task `bpimkffux`; prompt `testtime1-codex-prompt.txt`; outputs `last.txt`, `table.md`,
  `report.md`, `codex.log` in `codex/testtime1/`. Hands back by 15:30.
- **At work, five:** `port1`, review AO (Opus); `arc1` round 2, review AL, `testtime1`
  (Codex).

## State at 10:10 by the clock: review AO's third read of `points1` in, one finding (N-222); round 4 merges `main` and repairs it

- **Review AO, third read** (Opus; 09:44 to 10:07): `review-ao-points1-third-read.md`,
  `review-ao-points1-third-read-working-notes.md`. A and B hold. Finding C: an earlier
  chain's note is said again by Rib, Hole or Sweep on an act that committed nothing.
- **N-222:** the note is part of what a commit returns, not state; the pending strings and
  the hook in `App::status` come out.
- **`points1`, round 4:** the Codex session resumed at 10:09 in `.worktrees/v016` (my
  task `b6h3gn8mj`; `points1-codex-followup-3.txt`; outputs `last4.txt`, `report4.md`,
  `codex4.log` in `codex/points1/`): part 1 merges `main` and resolves against `close2`
  in `relations.rs`, part 2 repairs C. Fourth read: review AO.
- **At work, five:** `port1` (Opus); `arc1` round 2, review AL, `testtime1`, `points1`
  round 4 (Codex). One Opus, four Codex: the reads that follow are Opus's.

## State at 10:30 by the clock: review AL's third read of `refgone2` not clean (N-223); round 4 ruled as three designs

- **Review AL, third read** (Codex; 09:10 to 10:26): `review-al-refgone2-third-read.md`,
  `review-al-refgone2-third-read-report.md`, sixteen parts in `review-al-3-parts/` (kept
  as `.solid.unchecked`: `old-after` and `old-before` were written by an older model on
  purpose). Three steps back from `main`: Delete leaves out a Chamfer where a later notch
  is switched off; Edges says each sentence twice for three picks; "The the edge between"
  on a file of an older build. Nothing of round 3 is merged.
- **N-223:** Delete names a dependent wherever it is not sure; one record of an edge's
  unheld ends and one function for its sentences; stored text of unknown form is quoted,
  not dressed. A row rolled back is live (N-214's first ruling corrected).
- **`refgone2`, round 4:** the Opus engineer resumed between 10:29 and 10:30 with
  `refgone2-followup-3.md`; narrow runs; hands back by 15:30. Fourth read: review AL.
- **At work, five:** `port1`, `refgone2`'s engineer (Opus); `arc1` round 2, `testtime1`,
  `points1` round 4 (Codex).

## State at 10:55 by the clock: `port1` handed back; its review (AQ) started (N-224)

- **`port1`** (Opus; read at 10:53): `port1-handback-opus.md`, `port1-differences-final.md`,
  `port1-changelog-piece.md`. Head `7c75e5f8`. Builds and passes on makepad `57c69fb07`;
  three cells fail in compare mode only (radii 1.0e-9 to 1.5e-9 from the reference).
- **Review AQ** (Codex, session `01a26b9c-18b8-79c2-9a9f-443580b314d2`, started at 10:55): worktrees
  `.worktrees/new/reviewP` (detached `7c75e5f8`, updated platform) and
  `.worktrees/reviewB` (detached at the tag `v0.34.2`, old platform); my task `bdo2lshw4`;
  prompt `review-aq-port1-prompt.txt`; outputs `last.txt`, `report.md`, `codex.log` in
  `codex/review-port1/`. It stops at 15:30 and is resumed after the release check.
- **At work, five:** `refgone2`'s engineer (Opus); `arc1` round 2, `testtime1`, `points1`
  round 4, review AQ (Codex). One Opus, four Codex.

## State at 11:03 by the clock: `points1` round 4 handed back and in its fourth read (N-225)

- **`points1`, round 4** (Codex; ended 11:02): `points1-handback-codex-4.md`. Head
  `1c34c2b1`: `main` merged and resolved against `close2`; the join's note returned with
  the receipt; the app's crate without the status tables 1,085 passed in 1,056 s.
- **Fourth read:** review AO (Opus, resumed at 11:03), `.worktrees/tester` at the trial
  merge `592ef3dd` (`main` `eccac7eb` and `1c34c2b1`); its report will be `report-4.md`.
- **At work, five:** `refgone2`'s engineer, review AO (Opus); `arc1` round 2,
  `testtime1`, review AQ (Codex).

## State at 11:09 by the clock: `arc1` round 2 handed back and in its second read (N-226)

- **`arc1`, round 2** (Codex; ended 11:07): `arc1-handback-codex-2.md`. Head `07a9bbcb`.
  The far joint gets its Tangent; an end too near the tangent line is refused. The app's
  crate without the status tables 1,058 passed in 1,018 s; the model's whole crate 861.
- **Second read:** review AP (Opus, resumed at 11:09), `.worktrees/v019` at `07a9bbcb`
  (the branch's head: a trial merge with `main` conflicts in `relations.rs` since `close2`).
- **N-226:** the refusal near the line is a formula predicting the solver; ruled that the
  click is decided by the chain's trial, the formula at most a hint for the hover.
- **Next for `arc1`:** one merge of `main` (with `points1` in it or not, as review AO's
  fourth read decides), the ruling above, and what review AP finds; then AP reads the
  resolution.
- **At work, five:** `refgone2`'s engineer, review AO, review AP (Opus); `testtime1`,
  review AQ (Codex).

## State at 11:21 by the clock: `points1` merged for v0.34.3 (N-227)

- **Review AO's fourth read** (Opus; 11:03 to 11:18): **clean**.
  `review-ao-points1-fourth-read.md` (the only copy of its report).
- **Merged:** `main` `2f9648c6` = the trial merge `592ef3dd` but for four files under
  `docs/`. The changelog piece moved under v0.34.3, with the one path the read did not
  reproduce listed as not yet checked.
- **Left by the read, to a fresh engineer (`points1b`):** finding D (the corner check in
  the joined side's loop is held by no test) and the Hole path through the worker.
- **v0.34.3 holds now:** `smalls1`, `refgone2` (second read), `close2`, `points1`.
- **At work, four:** `refgone2`'s engineer, review AP (Opus); `testtime1`, review AQ
  (Codex). One place free, for `points1b`.

## State at 11:23 by the clock: `points1b` started (N-227)

- **`points1b`** (a fresh Codex session, `01a26bb5-55e1-7de1-a900-419302758685`, started at 11:22):
  `.worktrees/v016`, branch `points1b` from `main` `b68dc9da`; my task `beov1g30t`;
  prompt `points1b-codex-prompt.txt`; outputs `last.txt`, `report.md`, `codex.log` in
  `codex/points1b/`. Hands back by 15:30; its review is review AO's.
- **At work, five:** `refgone2`'s engineer, review AP (Opus); `testtime1`, review AQ,
  `points1b` (Codex).

## State at 11:28 by the clock: `arc1`'s second read clean in what it ran; round 3 briefed (N-228)

- **Review AP's second read** (Opus; 11:09 to 11:24, head `07a9bbcb`):
  `review-ap-arc1-second-read.md`, `-figures.txt`, `-probes.rs.txt`,
  `-probe-edits.diff.txt`. Finding 1 repaired; finding 2: no drop inside what the formula
  allows in 23 families; over-refusal after a typed angle.
- **N-228:** N-226's trial at the click is withdrawn on those figures; the sweep is kept as
  a generated table; the limit goes in the changelog.
- **Round 3 for `arc1`'s Codex engineer:** `arc1-codex-followup-2.txt`: merge `main`
  (`close2`, `points1`), the table, the changelog; hand back by 15:30; then review AP.

## State at 11:43 by the clock: `refgone2` round 4 handed back; by-hand session 14 started (N-229)

- **`refgone2`, round 4** (Opus; 11:38): `refgone2-handback-opus-4.md`. Head `b5dba7fc`.
  Its fourth read (review AL, Codex) is **written and waiting for a Codex place**:
  `review-al-refgone2-fourth-read-prompt.txt` (in the scratchpad:
  `codex/review-refgone2/followup3.txt`); `.worktrees/audit` is detached at `b5dba7fc`.
- **By-hand session 14** (Opus, started at 11:43): `by-hand-14-brief.md`; its folder
  `scratchpad/tester14/`; the frozen build `scratchpad/main-bin-2f9648c6/` (durable copy
  `.worktrees/keep/main-bin-2f9648c6/`); stops at 13:45. Its message is its report.
- **At work, five:** by-hand 14 (Opus); `testtime1`, review AQ, `points1b`, `arc1` round 3
  (Codex).

## State at 11:52 by the clock: `points1b` handed back and in review (N-230)

- **`points1b`** (Codex; 11:22 to 11:51): `points1b-handback-codex.md` (message and whole
  report). Head `ec5daf3d`, tests only. Both corner checks held by a near-tangent arc;
  the Hole path does not reproduce.
- **Its review:** review AO (Opus, resumed at 11:52), `.worktrees/tester` at the trial
  merge `0d610095`.
- **At work, five:** by-hand 14, review AO (Opus); `testtime1`, review AQ, `arc1` round 3
  (Codex). `refgone2`'s fourth read (review AL, Codex) takes the next place.

## State at 12:14 by the clock: by-hand 14 done, nothing stops the tag; `refgone2`'s fourth read started (N-231)

- **By-hand session 14** (Opus; 11:42:45 to 12:12:03): `by-hand-14-report.md`,
  `by-hand-14-notes.md`, `by-hand-14-parts/` (30 parts, `.solid.unchecked`),
  `by-hand-14-pics/`. Marks 23, 22, 15. Five findings, listed in v0.34.3's entry and
  placed (N-231); the changelog's second example of the close corrected.
- **Review AL's fourth read of `refgone2`** (Codex, the same session, resumed at 12:13):
  my task `b2p6j5gm4`; outputs `last4.txt`, `report-4.md`, `codex4.log` in
  `codex/review-refgone2/`; with an eighth item, the session's finding 1. Stops at 15:30.
- **At work, five:** review AO (Opus); `testtime1`, review AQ, `arc1` round 3, review AL
  (Codex).

## State at 12:19 by the clock: `points1b` merged for v0.34.3 (N-232)

- **Review AO of `points1b`** (Opus; 11:52 to 12:18): **clean**. `review-ao-points1b.md`.
- **Merged:** `main` `2b748dc1` (two test files). The changelog's "Not yet checked" line
  replaced by what is checked; an older fault of the open path listed (N-232).
- **v0.34.3 holds now:** `smalls1`, `refgone2` (second read), `close2`, `points1`,
  `points1b`.
- **At work, four:** `testtime1`, review AQ, `arc1` round 3, review AL (all Codex). One
  place free, for an Opus worker.

## State at 12:20 by the clock: `seed1` started (N-233)

- **`seed1`** (Opus engineer, started at 12:20): `.worktrees/v016`, branch `seed1` from
  `main` `182f07a2`; brief `seed1-brief.md`; scratch `scratchpad/seed1/`. Hands back by
  15:30 with what is done; resumed after the release check.
- **At work, five:** `seed1` (Opus); `testtime1`, review AQ, `arc1` round 3, review AL
  (Codex).

## State at 12:51 by the clock: `seed1`'s first hand-back; four points back to it (N-234)

- **`seed1`** (Opus; 12:20 to about 12:49): `seed1-handback-opus-1.md`. Head `8e62f22c`.
  Resumed at 12:51 for four points (a cell for its `health.rs` line; Undo of a deletion;
  the oracle of the status tables, which it widened beyond its ruling; the hidden window).
- **At work, five:** `seed1` (Opus); `testtime1`, review AQ, `arc1` round 3, review AL
  (Codex).

## State at 13:27 by the clock: `arc1` round 3 handed back and in its third read (N-235)

- **`arc1`, round 3** (Codex; 11:28 to 13:26): `arc1-handback-codex-3.md`,
  `arc1-round3-test-files3.diff.txt`, `-rules3.txt.txt`, `-r3-cut.txt.txt`,
  `-families3-head.txt` (the first 20 kB of 551 kB). Head `5ca7f45c`. The app without the
  status tables 1,103; the engine 459; the model 861; 34 demos.
- **Third read:** review AP (Opus, resumed at 13:27), `.worktrees/v019` at the trial merge
  `1adb4b3e` (`main` `c5f17a8c` and `5ca7f45c`). Stops at 15:30.
- **At work, five:** `seed1`, review AP (Opus); `testtime1`, review AQ, review AL (Codex).

## State at 13:33 by the clock: `testtime1` stage 1 in; stage 2 ruled and started (N-236)

- **`testtime1`, stage 1** (Codex; 09:48 to 13:31): `testtime1-handback-codex-1.md`,
  `testtime1-stage1-table.md`. Head `cae3aa1e`. 30,609 CPU seconds; 86 per cent in the
  three status modules; 12,352 s spinning in waits.
- **Stage 2** (the same Codex session, resumed at 13:32): `testtime1-codex-followup-1.txt`:
  the harness waits for the workers' notices; my task `bkytsqkaw`; outputs `last2.txt`,
  `report2.md`, `table2.md` in `codex/testtime1/`. Hands back by 15:30; whole runs after
  the release check.
- **At work, five:** `seed1`, review AP (Opus); `testtime1` stage 2, review AQ, review AL
  (Codex).

## State at 13:39 by the clock: `seed1` second hand-back; review AR started (N-237)

- **`seed1`, second round** (Opus; 12:51 to about 13:36): `seed1-handback-opus-2.md`,
  `seed1-c-link-mark.png`. Head `4ca50850`.
- **Review AR** (a fresh Codex session, `01a26c31-d76f-7221-ad2d-64c207db7621`, started at 13:38):
  `.worktrees/reviewA` at the trial merge `ea796de0`; my task `buknj6vt1`; prompt
  `review-ar-seed1-prompt.txt`; outputs `last.txt`, `report.md`, `codex.log` in
  `codex/review-seed1/`. Stops at 15:30.
- **At work, five:** review AP (Opus); `testtime1` stage 2, review AQ, review AL, review AR
  (Codex).

## State at 13:50 by the clock: review AL's fourth read not clean; a fresh engineer on `refgone2` (N-238)

- **Review AL, fourth read** (Codex; 12:13 to 13:44): `review-al-refgone2-fourth-read.md`
  (its message and whole report), `review-al-4-evidence/` (nineteen probes as `.txt`,
  thirteen parts as `.solid.unchecked`). Not clean: repeated sentences for a sketch's
  lines and for two edges that read alike; an empty saved description misquoted; two
  clauses no cell holds. The split edge traced to `8d18ccc2` (N-135, point 5).
- **Round 5:** a fresh Opus engineer, started at 13:50, `.worktrees/refgone2`, brief
  `refgone2-round5-brief.md`, folder `scratchpad/refgone3/`. Part A (the three designs)
  today, Part B (the split edge) after the release check. Stops at 15:30.
- **`CHANGELOG.md`:** the by-hand bullet on the split edge corrected (a step back from
  v0.34.2; the false sentence; the way to one piece).
- **At work, five:** review AP, `refgone2` round 5 (Opus); `testtime1` stage 2, review AQ,
  review AR (Codex).

## State at 13:55 by the clock: `arc1`'s third read clean; `smalls2` started (N-239)

- **Review AP, third read of `arc1`** (Opus; 13:27 to 13:53): `review-ap-arc1-third-read.md`,
  `review-ap-arc1-third-read-figures.txt`. Clean in what it ran. `arc1` merges after
  v0.34.3's tag, after a short round 4: `arc1-codex-followup-3.txt` (written, **not yet
  sent**: it waits for a Codex place after the release check).
- **`smalls2`** (Opus engineer, started at 13:55): `.worktrees/tester`, branch `smalls2`
  from `main` `0881881c`; brief `smalls2-brief.md` with today's section; folder
  `scratchpad/smalls2/`. Stops at 15:30.
- **At work, five:** `refgone2` round 5, `smalls2` (Opus); `testtime1` stage 2, review AQ,
  review AR (Codex).

## State at 14:35 by the clock: `refgone2` round 5, first hand-back; four gaps back (N-240)

- **`refgone2`, round 5** (Opus; 13:50 to 14:33): `refgone2-handback-opus-5.md`,
  `refgone2-round5-partB-diagnosis.txt`. Head `835aa928`. Resumed at 14:35 for four
  gaps (a sketch's records from its first projection only: evidence and a cell; the guard
  by selection; Take Away Lost's words; the file tests) and one question (why the saved
  pick has no stored ends). Stops at 15:30.
- **At work, five:** `refgone2` round 5, `smalls2` (Opus); `testtime1` stage 2, review AQ,
  review AR (Codex).

## State at 14:40 by the clock: `smalls2`'s first slice; rulings on B and D.11 (N-241)

- **`smalls2`** (Opus; 13:55 to 14:39): `smalls2-handback-opus-1.md`, frames
  `smalls2-a4-panel-fit.png`, `smalls2-a5-tree-ellipsis.png`, `smalls2-a7-bar-wrap.png`,
  the cause `smalls2-a-cause.txt`. Head `e9de24af`. Resumed at 14:40 for B (the edge by the
  engine's name), D.11 (the refusal at Sketch on Face) and the proof that a one-line
  status moves nothing. Stops at 15:30.
- **At work, five:** `refgone2` round 5, `smalls2` (Opus); `testtime1` stage 2, review AQ,
  review AR (Codex).

## State at 14:47 by the clock: review AR of `seed1` not clean; round 3 to its engineer (N-242)

- **Review AR** (Codex; 13:38 to 14:45): `review-ar-seed1.md` (its message and whole
  report), `review-ar-seed1-mixed.rs.txt`. Not clean: creation receipts that claim copies,
  Duplicate and enabling silent, ruling 4 held weakly.
- **`seed1`, round 3** (the same Opus engineer, resumed at 14:47): one rule for the
  addition where a receipt is finished, a table from the list of commands, the mixed
  cell. Stops at 15:30.
- **At work, five:** `refgone2` round 5, `smalls2`, `seed1` (Opus); `testtime1` stage 2,
  review AQ (Codex).

## State at 15:05 by the clock: `seed1` round 3, first hand-back

- **`seed1`, round 3** (Opus; 14:47 to 15:04): `seed1-handback-opus-3.md`,
  `seed1-round3-notes.txt`. Head `3a153107`. The one rule is in
  `App::say_newly_idle` (the idle repeats compared with the set kept at the last
  refresh). Left for after the release check: the table generated from `Command`, a cell
  for the oracle's "idle" from the model, creation cells for Mirror and Circular, the
  whole runs. For its reviewer: the set kept between refreshes (what is said at open, at
  New, at Recent, after recovery).
- **At work, four:** `refgone2` round 5, `smalls2` (Opus); `testtime1` stage 2, review AQ
  (Codex). No worker is started now: the release check follows their hand-backs.

## State at 15:08 by the clock: `refgone2` round 5, Part A whole (N-243)

- **`refgone2`, round 5, second hand-back** (Opus; 14:35 to about 15:08):
  `refgone2-handback-opus-6.md`. Head `ee72fda7`. Part A waits for review AL's fifth read
  (after the release check). Part B (the split edge) after the check, with N-243's rule
  at the root: a name stored without ends is never resolved by what the row's other
  picks leave over.
- **At work, three:** `smalls2` (Opus); `testtime1` stage 2, review AQ (Codex).

## State at 15:15 by the clock: `smalls2`, second hand-back

- **`smalls2`** (Opus; 14:40 to 15:15): `smalls2-handback-opus-2.md`. Head `39c59f1b`.
  B says "this edge" only of the edge picked (the run-on edge unnamed so far); D.11 not
  built, rightly (a Separate body extrude is accepted, so the refusal is never certain at
  Sketch on Face: my ruling's condition is not met); a one-line status moves nothing.
  Left for after the release check: the run-on edge's name (a field of the engine's
  build error), the panel's "1 edge", the bar's three-line cap and its table, whole runs.
- **At work, two:** `testtime1` stage 2, review AQ (Codex), to stop at 15:30.

## State at 15:29 by the clock: the release check of v0.34.3 is running alone (N-244)

- **Release check:** started at 15:28:16 on `f5743f34` in `.worktrees/gate`; my task
  `b1i3w6gf6`; `scratchpad/gate/v0.34.3/` (`check.out`, `build.log`, `tests.log`,
  `demos.log`, `volumes.log`). **No worker is started until it has ended.**
- **`testtime1`, stage 2** (Codex; 13:32 to 15:19): `testtime1-handback-codex-2.md`,
  `testtime1-stage2-table.md`. Head `b3bed562`. CPU down 53 per cent on six tests; wall
  time unchanged; the takes differ (and differ between two old runs).
- **Review AQ of `port1`** (Codex; 10:55 to 15:27): `review-aq-port1.md`,
  `review-aq-port1-lines.tsv.txt`, `review-aq-port1-runs.tsv.txt`. Not clean.
- **At work: none.** Waiting for the check: `refgone2` Part B and review AL's fifth read of
  Part A; `arc1` round 4 (`arc1-codex-followup-3.txt`, not sent); `seed1` round 3's rest;
  `smalls2`'s rest; `testtime1`'s repetitions and whole runs; `port1`'s next round.

## State at 15:31 by the clock: review AQ of the port ruled (N-245); the release check is running

- **`port1`'s next round:** `port1-round-after-review-aq-brief.md` (written, **not yet
  sent**: after the release check, to the same Opus engineer). A: three faults of the
  fallback at open; B: the comparison's predicate; C: the changelog draft; D: two older
  faults listed and made pieces after the port.
- **Release check:** running alone since 15:28:16 (task `b1i3w6gf6`).

## State at 18:17 by the clock: v0.34.3 is tagged (N-247); the grade is 84

- **Release check:** green, 15:28 to 18:17 on `f5743f34` (`release-check-v0.34.3.md`, its
  script beside it): 2,620 tests, 34 demos, 39 volumes, the solver comparison 861, v0.34's
  demo four more times.
- **Grade:** 84 of 100 (23, 22, 15 from the fourteenth by-hand session; 16 and 8 mine).
- **Starting now:** review AL's fifth read of `refgone2` (Codex), `arc1` round 4 (Codex),
  `refgone2` Part B (Opus), `smalls2`'s rest (Opus), the port's next round (Opus).
  Waiting for a place: `testtime1` (Codex), `seed1` (Opus). Their messages:
  `after-check-messages.md`, `review-al-refgone2-fifth-read-prompt.txt`,
  `arc1-codex-followup-3.txt`, `port1-round-after-review-aq-brief.md`.

## State at 18:26 by the clock: the port's third check ruled (N-248); `arc1` round 4 back, being checked

- **`port1`:** A1 and A2 built; A3 ruled within a bound (a crossing judged at the sketch's
  zero); the class goes to `zero1` after the port.
- **`arc1`:** round 4 handed back (`arc1-handback-codex-4.md`, head `4fbdcba5`); review
  AP's short fourth read is running in `.worktrees/v019`; then it merges.
- **Running (five):** review AL's fifth read (Codex), `refgone2` Part B, `smalls2`,
  `port1`, review AP's check (all Opus). `testtime1` (Codex) takes the next place.

## State at 18:40 by the clock: `arc1` is merged (N-250); `testtime1` resumed

- **`main`:** `a8d0d7cd` = the tag v0.34.3 + `arc1` (review AP's fourth read clean:
  `review-ap-arc1-fourth-read.md`).
- **`port1`:** the crossing at the zero is out of the port at the bound (N-249); its diff:
  `port1-a3-crossing.diff.txt`; the engineer goes on with B, C, the class table, the merge
  and the suite.
- **Running (five):** review AL's fifth read and `testtime1` (Codex;
  `testtime1-codex-followup-2.txt`); `refgone2` Part B, `smalls2`, `port1` (Opus).
  Waiting: `seed1` (Opus), then `closework1` (brief not written).

## State at 19:10 by the clock: `refgone2` Part B handed back (N-252); `seed1` resumed

- **`refgone2`:** Part B at `8c67a43c` (`refgone2-handback-opus-7.md`); review AL reads it
  as its sixth read when the fifth has ended (`review-al-refgone2-sixth-read-prompt.txt`;
  move `.worktrees/audit` to `8c67a43c` first).
- **`port1`:** part B of its round ruled (N-251); the engineer is waiting on its own runs.
- **`closework1`:** brief written (`closework1-brief.md`), not started.
- **Running (five):** review AL's fifth read, `testtime1` (Codex); `smalls2`, `port1`,
  `seed1` (Opus).

## State at 19:42 by the clock: `seed1` round 3 whole (N-253), back with its reviewer

- **`seed1`:** head `3dd33e4c` (`seed1-handback-opus-4.md`); review AR's second read
  started at 19:42 (`review-ar-seed1-second-read-prompt.txt`), in `.worktrees/reviewA`.
- **Running (five):** review AL's fifth read, `testtime1`, review AR (Codex); `smalls2`,
  `port1` (Opus, each waiting on its own runs).
- **Waiting:** `refgone2` Part B for review AL's sixth read; `closework1` for a place.

## State at 19:48 by the clock: review AL's fifth read ruled (N-254); `refgone2` round 6 started

- **`refgone2`:** fifth read not clean on words (`review-al-refgone2-fifth-read.md`,
  `review-al-5-evidence/`); round 6 with the same engineer on top of Part B (`8c67a43c`);
  then review AL reads Part B and round 6 together.
- **Running (five):** `testtime1`, review AR of `seed1` (Codex); `smalls2`, `port1`,
  `refgone2` round 6 (Opus).
- **Waiting:** `closework1` (brief written). New on the roadmap: `refsay1`.

## State at 20:18 by the clock: review AR's second read ruled (N-255); a fresh engineer on `seed1`

- **`seed1`:** second read not clean (`review-ar-seed1-second-read.md`,
  `review-ar-2-evidence/`); round 4 with a fresh Codex engineer (`seed1-round4-brief.md`),
  in `.worktrees/v016`; its review goes to an Opus reviewer.
- **Running (five):** `testtime1`, `seed1` round 4 (Codex); `smalls2`, `port1`,
  `refgone2` round 6 (Opus).

## State at 20:34 by the clock: `smalls2` whole (N-256), with a fresh reviewer

- **`smalls2`:** head `b2dd2bd4` (`smalls2-handback-opus-3.md`); review AS (Codex, fresh)
  started at 20:34 in `.worktrees/v015` (`review-as-smalls2-prompt.txt`).
- **`port1`:** A, B, C committed, `main` merged (`811dbbf5`); the whole suite is running
  on the merged head on the updated platform.
- **Running (five):** `testtime1`, `seed1` round 4, review AS (Codex); `port1`,
  `refgone2` round 6 (Opus).

## State at 20:53 by the clock: `refgone2` round 6 handed back (N-257); review AL's sixth read started

- **`refgone2`:** head `62905860` (`refgone2-handback-opus-8.md`); review AL reads Part B
  and round 6 together (`review-al-refgone2-sixth-read-prompt.txt`), in `.worktrees/audit`.
- **Running (five):** `testtime1`, `seed1` round 4, review AS of `smalls2`, review AL
  (Codex); `port1` (Opus, its whole suite running).
- **Next places go to Opus:** the reviewer of `seed1` round 4, whatever reviews AS and AL
  find, `closework1`.

## State at 21:28 by the clock: `seed1` round 4 handed back (N-258); review AT started

- **`seed1`:** head `147ebad7` (`seed1-handback-codex-5.md`); review AT (Opus, fresh)
  in `.worktrees/reviewA` (`review-at-seed1-round4-brief.md`), started at 21:28.
- **`port1`:** its whole suite still running on the merged head `811dbbf5`.
- **Running (five):** `testtime1`, review AS of `smalls2`, review AL of `refgone2`
  (Codex); `port1`, review AT of `seed1` (Opus).

## State at 22:31 by the clock: review AL's sixth read not clean (N-259); `refgone2` round 7

- **`refgone2`:** the sixth read (`review-al-refgone2-sixth-read.md`,
  `review-al-6-evidence/`) found a wrong part with nothing said (540 mm3 on the tag, 2700
  on the head, one file), caused by N-243's root rule, which is withdrawn. Round 7 to the
  same Opus engineer (`refgone2-round7-message.md`), sent at 22:31. Review AL reads a
  seventh time afterwards.
- **Running (five):** `testtime1`, review AS of `smalls2` (Codex); `port1`, review AT of
  `seed1`, `refgone2` round 7 (Opus).

## State at 22:43 by the clock: `testtime1` stage 2 whole (N-260); review AU started

- **`testtime1`:** head `c2ba64c4` (`testtime1-handback-codex-3.md`, tables
  `testtime1-stage2-table3.md`, `testtime1-stage2-states3.md`): the three status modules at
  13,200 CPU seconds from 32,987, the same 6,968 settled observations. Review AU (Opus,
  fresh) in `.worktrees/v019` (`review-au-testtime1-brief.md`), started at 22:43. Stage 3
  (exact builds remembered in tests, seven conditions) after it.
- **Running (five):** review AS of `smalls2` (Codex); `port1`, review AT of `seed1`,
  `refgone2` round 7, review AU of `testtime1` (Opus).
- **Next places go to Codex:** `closework1`, review AL's seventh read, `testtime1` stage 3.

## State at 22:48 by the clock: review AS of `smalls2` not clean (N-261); `closework1` started

- **`smalls2`:** review AS (`review-as-smalls2.md`, `review-as-evidence/`): five demos
  red, three false sentences, two repairs with no cell. The round's message is written
  (`smalls2-round2-message.md`) and **not yet sent**: it goes to the same Opus engineer
  when an Opus place is free.
- **`closework1`:** stage 1 (measurement only), a fresh Codex engineer in
  `.worktrees/fixhist`, branch `closework1` from `main`, started at 22:46
  (`closework1-codex-prompt.txt`).
- **Named:** `approx1` (the link at r5.5 shows two things by two paths; on the tag too).
- **Running (five):** `closework1` (Codex); `port1`, review AT of `seed1`, `refgone2`
  round 7, review AU of `testtime1` (Opus).

## State at 23:02 by the clock: `closework1` stage 1 in, stage 2 started (N-262)

- **`closework1`:** the measurement (`closework1-handback-codex-1.md`, `closework1-grid.csv`,
  `closework1-counts.txt`): up to 4.6 s of the window's thread for one closing Return; the
  measure `W` and the bound of 14,000,000 units accepted. Stage 2 (the build) by resuming
  the same Codex session at 23:02 (`closework1-codex-followup-1.txt`).
- **Running (five):** `closework1` (Codex); `port1`, review AT of `seed1`, `refgone2`
  round 7, review AU of `testtime1` (Opus). `smalls2`'s round waits for an Opus place.

## State at 23:28 by the clock: `refgone2` round 7 handed back (N-263); one item back before the read

- **`refgone2`:** head `43281e5b` (`refgone2-handback-opus-9.md`): the tag's line back in
  the matcher, the tables with the hand figures (1260, 540, 1620, 1980). One false length
  in Edges' hint (14 mm for a 15 mm piece), which the engineer reported, went back to it
  at 23:28. Review AL's seventh read follows.
- **Running (five):** `closework1` stage 2 (Codex); `port1`, review AT of `seed1`, review
  AU of `testtime1`, `refgone2` (Opus). `smalls2`'s round waits for an Opus place.

## State at 23:40 by the clock: review AT of `seed1` not clean (N-264); `smalls2`'s round sent

- **`seed1`:** review AT (`review-at-seed1-round4.md`): the four repairs hold; a second act
  made while a check hides an idle mark gets the idle sentence. The rule is corrected
  (idle is a fact of the document under the rollback, never of a build). The fifth round's
  message is written (`seed1-codex-followup-1.txt`) and **not yet sent**: the same Codex
  engineer, when a place is free.
- **`smalls2`:** the round after review AS was sent to its Opus engineer at 23:40.
- **Running (five):** `closework1` stage 2 (Codex); `port1`, review AU of `testtime1`,
  `refgone2` (the hint), `smalls2` (Opus).
- **Waiting for places (both Codex):** review AL's seventh read of `refgone2` (prompt
  drafted in the scratchpad), `seed1`'s fifth round.

## State at 23:42 by the clock: three hand-backs (N-265)

- **`refgone2`:** the hint repaired (`refgone2-handback-opus-10.md`, head `bf17cb52`; the
  tag has the same wrong number). Review AL's seventh read started at 23:41
  (`review-al-refgone2-seventh-read-prompt.txt`), in `.worktrees/audit`.
- **`seed1`:** round 5 (N-264) started at 23:41 by resuming the Codex engineer.
- **`closework1`:** stage 2 handed back (`closework1-handback-codex-2.md`, head
  `41d4de34`). Its review, AV (Opus, fresh; `review-av-closework1-brief.md`, with WORKTREE
  to be filled in), **waits for an Opus place**.
- **Running (five):** review AL, `seed1` round 5 (Codex); `port1`, review AU of
  `testtime1`, `smalls2` round 2 (Opus).
