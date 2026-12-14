# Notes of 2026-12-13

The day's reviews, hand-backs, briefs and prompts, kept as they reached the architect
(AGENTS.md rule 12). The state before midnight is in `../2026-12-12/README.md`; decisions
are in `docs/DECISIONS.md` from N-266.

## State at 00:26 by the clock: the port handed back with its whole suite green (N-266)

- **`port1`:** head `cdf09fb0` on the updated platform (`port1-handback-opus-2.md`,
  `port1-zero-class-table.txt`): 2,648 tests passed, none failed; 39 volumes as recorded;
  34 demos. Review AQ's second read (Codex, the same session) started at 00:26
  (`review-aq-port1-second-read-prompt.txt`), in `.worktrees/new/reviewP` at `cdf09fb0`,
  with `.worktrees/reviewB` at the tag v0.34.3 for the old platform.
- **Waiting for an Opus place:** review AV of `closework1` (brief in
  `../2026-12-12/review-av-closework1-brief.md`; its worktree is `.worktrees/v017`,
  detached at `41d4de34`).
- **Running (five):** review AL's seventh read of `refgone2`, `seed1` round 5, review AQ
  of `port1` (Codex); review AU of `testtime1`, `smalls2` round 2 (Opus).

## State at 00:29 by the clock: `seed1` round 5 in; review AV of `closework1` started (N-266)

- **`port1`:** the kernel review that is the architect's is done for `cdf09fb0` (nothing
  under `vendor/` since the facade commit read in N-246; the volumes run by the architect:
  `port1-volumes-by-the-architect.txt`, 39 as recorded).
- **`seed1`:** round 5 handed back (`seed1-handback-codex-6.md`, head `cc3b7aab`, 840
  cells). Review AT's second read is written (`review-at-seed1-second-read-message.md`) and
  **not yet sent**: it waits for an Opus place; `.worktrees/reviewA` is to be moved to
  `cc3b7aab` first.
- **`closework1`:** review AV (Opus, fresh) started at 00:28 in `.worktrees/v017`.
- **Running (five):** review AL's seventh read of `refgone2`, review AQ's second read of
  `port1` (Codex); review AU of `testtime1`, `smalls2` round 2, review AV (Opus).

## State at 00:55 by the clock: review AL's seventh read not clean; round 8 sent (N-267)

- **`refgone2`:** the seventh read (`review-al-refgone2-seventh-read.md`,
  `review-al-7-evidence/`): no lost work and no wrong body; a wrong hint length and two
  false promises before a click. Round 8 (`refgone2-round8-message.md`) sent to the same
  Opus engineer, in `.worktrees/refgone2`. Afterwards review AL reads an eighth time
  (Codex, the same session; `.worktrees/audit` to be moved to the new head).
- **`seed1`:** review AT's second read still **not sent**: it waits for an Opus place.
- **Running (five):** review AQ's second read of `port1` (Codex); `refgone2` round 8,
  review AU of `testtime1`, `smalls2` round 2, review AV of `closework1` (Opus).

## State at 01:00 by the clock: review AV of `closework1` not clean; round 3 started (N-268)

- **`closework1`:** review AV (`review-av-closework1.md`, `review-av-evidence/`): the three
  dear cases no longer hold the window and the receipt survives held input; not clean on
  the route (the acts that end a chain on their way; everyday commits sent to the worker).
  Round 3 (`closework1-codex-followup-2.txt`) started by resuming the Codex engineer, in
  `.worktrees/fixhist`. Afterwards review AV reads again (Opus; `.worktrees/v017` to be
  moved to the new head).
- **For the port's merge:** the price of a unit of the measure (7 ns) is measured again on
  the updated platform with the branch's instrument.
- **`seed1`:** review AT's second read still **not sent**: it waits for an Opus place.
- **Running (five):** review AQ's second read of `port1`, `closework1` round 3 (Codex);
  `refgone2` round 8, review AU of `testtime1`, `smalls2` round 2 (Opus).

## State at 02:04 by the clock: `closework1` round 3 in; review AV reads again (N-269)

- **`closework1`:** round 3 handed back (`closework1-handback-codex-3.md`, head `27acd8c5`,
  grid `closework1-grid-round3.csv`, window figures `closework1-window-compare-round3.txt`):
  twelve acts ask the route (120 cells), the measure held on both sides. Review AV's second
  read (`review-av-closework1-second-read-message.md`) sent, in `.worktrees/v017` at
  `27acd8c5`. If it finds the measure wrong at the edge of a case: no fourth fit, a ruling
  on trying on the window under a count (N-269).
- **`seed1`:** review AT's second read still **not sent**: it waits for an Opus place.
- **Running (five):** review AQ's second read of `port1` (Codex); `refgone2` round 8,
  review AU of `testtime1`, `smalls2` round 2, review AV's second read (Opus).

## State at 02:12 by the clock: `refgone2` round 8 in; one addition before the eighth read (N-270)

- **`refgone2`:** round 8 handed back (`refgone2-handback-opus-11.md`, head `8ec6f8e5`):
  one decision for a click, the clause rendered from it, 1,052 states and 7,860 promises
  carried out. One addition sent back first (`refgone2-round8-addition.md`): states with two
  split picks. Review AL's eighth read is drafted in the session folder
  (`scratchpad/codex/review-refgone2/followup7.draft.txt`, `HEAD8` to be filled in); it
  starts when the addition is handed back (Codex, the same session; `.worktrees/audit`).
- **`seed1`:** review AT's second read still **not sent**: it waits for an Opus place.
- **Running (five):** review AQ's second read of `port1` (Codex); `refgone2`'s addition,
  review AU of `testtime1`, `smalls2` round 2, review AV's second read (Opus).

## State at 02:21 by the clock: review AL's eighth read of `refgone2` started (N-271)

- **`refgone2`:** the addition handed back (`refgone2-handback-opus-12.md`, head
  `13c546de`: 3,862 states, 23,474 promises). Review AL's eighth read
  (`review-al-refgone2-eighth-read-prompt.txt`) started, in `.worktrees/audit`. Clean: it
  merges. Not clean on the words or the hint: a fresh engineer (N-103).
- **`seed1`:** review AT's second read still **not sent**: it waits for an Opus place.
- **Running (five):** review AQ's second read of `port1`, review AL's eighth read of
  `refgone2` (Codex); review AU of `testtime1`, `smalls2` round 2, review AV's second read
  of `closework1` (Opus).

## State at 02:34 by the clock: `smalls2` round 2 in with two demos red; round 3 sent (N-272)

- **`smalls2`:** round 2 handed back (`smalls2-handback-opus-4.md`, head `005e67e9`): the
  eight rulings built; demos 31 of 34, then v0.30 corrected; v0.20 and v0.24 red since the
  bar first wrapped. Ruled: the view does not move when a sentence arrives (the further
  lines are painted over the canvas and take no input). Round 3
  (`smalls2-round3-message.md`) sent to the same Opus engineer, in `.worktrees/tester`.
  Afterwards review AS reads again (Codex; `.worktrees/v015` to be moved to the new head).
- **`seed1`:** review AT's second read still **not sent**: it waits for an Opus place.
- **Running (five):** review AQ's second read of `port1`, review AL's eighth read of
  `refgone2` (Codex); review AU of `testtime1`, `smalls2` round 3, review AV's second read
  of `closework1` (Opus).

## State at 02:46 by the clock: review AU clean; review AV's second read not clean; review AT sent (N-273)

- **`testtime1`:** review AU **clean** (`review-au-testtime1.md`, `review-au-evidence/`).
  Before the merge, the architect's run of the app's tests outside the three status
  modules on the branch's head `c2ba64c4` (started 02:43 in `.worktrees/v018`; its log in
  the session folder `scratchpad/testtime1-merge/app.txt`). Green: merge, with a changelog
  line and a sentence in the architecture file about the instrument's unstable hook.
- **`closework1`:** review AV's second read **not clean** (`review-av-closework1-second-read.md`):
  a receipt lost behind a held press; two cells missing; the forecast's cliff (listed, no
  fourth fit; `meter1` after the port, in the roadmap). Round 4
  (`closework1-codex-followup-3.txt`) is written and **not yet started**: it waits for a
  place (resume the Codex engineer in `.worktrees/fixhist`).
- **`seed1`:** review AT's second read sent at 02:42 (`review-at-seed1-second-read-message.md`),
  in `.worktrees/reviewA` at `cc3b7aab`.
- **Running (five):** review AQ's second read of `port1`, review AL's eighth read of
  `refgone2` (Codex); `smalls2` round 3, review AT's second read (Opus); the architect's run
  of `testtime1`.

## State at 02:59 by the clock: `testtime1` merged into `main` (N-274)

- **`testtime1`:** the architect's run on `c2ba64c4` (the app's tests outside the three
  status modules: 1,109 passed, none failed, 4 ignored; 891.54 / 4,311.54 / 196.45 s; the
  log is kept as `testtime1-app-run-by-the-architect.txt`). Merged into `main` as
  `8407e065`, with a changelog piece and a sentence in the architecture file. Its third
  stage (N-260's seven conditions, with review AU's additions in N-274) is **not yet
  briefed**: it waits for a place (the Codex engineer's session, `.worktrees/v018`).
- **`closework1`:** round 4 started at 02:58 (Codex, `.worktrees/fixhist`).
- **Running (five):** review AQ's second read of `port1`, review AL's eighth read of
  `refgone2`, `closework1` round 4 (Codex); `smalls2` round 3, review AT's second read of
  `seed1` (Opus).

## State at 03:45 by the clock: `seed1` merged; review AL's eighth read not clean, a fresh engineer on `refgone2`; `testtime1` stage 3 started (N-275)

- **`seed1`:** review AT's second read **clean** (`review-at-seed1-second-read.md`,
  `review-at-2-evidence/`). Merged into `main` as `8cc26bf1` after the architect's run on
  the trial merge (`seed1-merge-run-by-the-architect.txt`: 1,142 and 7 passed). N-242's
  order (after `smalls2`) dropped. `main`'s code is now `a8d0d7cd` + `testtime1` + `seed1`.
- **`refgone2`:** review AL's eighth read **not clean** (`review-al-refgone2-eighth-read.md`,
  `review-al-8-evidence/`): "Took away" leaves the edge rounded, "Put back" leaves it dark
  (both older than the branch), a sign lost from a stored description (round 8). Round 9 by
  a **fresh Opus engineer** (`refgone2-round9-brief.md`), started 03:45 in
  `.worktrees/refgone2`. Then review AL's ninth read (the same Codex session, `.worktrees/audit`
  moved to the new head). The ninth read is the last before v0.34.4 is put together.
- **`testtime1`:** stage 3 started 03:28 (Codex, `.worktrees/v018`,
  `testtime1-codex-followup-3.txt`).
- **Every branch still out merges `main` before its own merge** (it now holds `testtime1`'s
  wait and `seed1`): `smalls2` (conflicts: the changelog, `sketch_tools/relations.rs`),
  `closework1` (with `seed1`: `app/src/tests.rs`), `refgone2` and `port1` (the changelog).
- **Running (five):** review AQ's second read of `port1`, `closework1` round 4, `testtime1`
  stage 3 (Codex); `smalls2` round 3 (waiting on a run of its own), `refgone2` round 9 (Opus).

## State at 03:53 by the clock: `closework1` round 4 in, an addition sent before the read (N-276)

- **`closework1`:** round 4 in at `9d0111d8` (`closework1-handback-codex-4.md`,
  `closework1-windows-round4.txt`): 192 held cells, the receipt first through every held
  input. The architect's reading of `deferred_input.rs` corrects two sentences of N-273
  (what is dropped in silence; no answer cut into sentences) and asks for the merge of
  `main`: `closework1-codex-followup-4.txt`, started 03:53 (Codex, `.worktrees/fixhist`,
  outputs `last5.txt` / `codex5.log` in the session folder). **Review AV's third read is
  not yet sent**: it follows this addition (Opus, the same reviewer; `.worktrees/v017`,
  now detached at `9d0111d8`, is moved to the new head first; the message is to be written
  from N-273, N-276 and the two hand-backs).
- **Running (five):** review AQ's second read of `port1`, `closework1` round 4's addition,
  `testtime1` stage 3 (Codex); `smalls2` round 3 (waiting on a run of its own), `refgone2`
  round 9 (Opus).

## State at 04:07 by the clock: `smalls2` round 3 in, merging `main` before the read (N-277)

- **`smalls2`:** round 3 in at `d2ea8d1b` (`smalls2-handback-opus-5.md`,
  `smalls2-frame-three-lines.png`): the view does not move; 34 demos pass. The engineer
  now merges `main` and runs the app's whole crate with the status tables, the engine's and
  the model's tests and every demo (`smalls2-merge-main-message.md`, sent 04:06). It sends
  the merged head by message as soon as it builds. **Review AS's second read is not yet
  written or sent**: Codex, the same session, `.worktrees/v015` moved to the merged head;
  from `../2026-12-12/review-as-smalls2.md`, `../2026-12-12/smalls2-round2-message.md`,
  `smalls2-handback-opus-4.md`, `smalls2-round3-message.md`, `smalls2-handback-opus-5.md`.
- **Running (five):** review AQ's second read of `port1`, `closework1` round 4's addition,
  `testtime1` stage 3 (Codex); `smalls2` (merge and runs), `refgone2` round 9 (Opus).

## State at 04:44 by the clock: `closework1` holds `main`, review AV's third read started (N-278)

- **`closework1`:** the addition in (`c88afb02`) and `main` merged (`0d75aeff`):
  `closework1-handback-codex-5.md`. Review AV's third read started 04:45 (Opus, the same
  reviewer, `.worktrees/v017` at `0d75aeff`, `review-av-closework1-third-read-message.md`).
  Clean: the architect merges (the branch holds `main` at `eb2d8464`; `main` has only
  notes since).
- **`smalls2`:** merged head `f631ccb7`; its engineer's whole runs are going. **Review AS's
  second read takes the next free place**: the prompt is drafted in the session folder
  (`scratchpad/codex/review-smalls2/followup1.draft.txt`; fill in the head and the
  engineer's last message), Codex, the same session, `.worktrees/v015` to be moved to
  `f631ccb7`.
- **Running (five):** review AQ's second read of `port1`, `testtime1` stage 3 (Codex);
  `smalls2`'s runs, `refgone2` round 9, review AV's third read (Opus).

## State at 05:07 by the clock: `refgone2` round 9 in, review AL's ninth read started on a trial merge (N-279)

- **`refgone2`:** round 9 in at `9d2dfe41` (`refgone2-handback-opus-13.md`,
  `refgone2-r9-compare.txt`), by the fresh Opus engineer. Review AL's ninth read started
  05:08 (Codex, the same session; `review-al-refgone2-ninth-read-prompt.txt`) in
  `.worktrees/audit` at **`d4622248`, the architect's trial merge of `9d2dfe41` onto `main`
  (`9568af46`)**. Clean: `main` merges `refgone2` with the same changelog resolution
  (`git show d4622248:CHANGELOG.md`), and the tree outside `docs/` must equal the trial's.
  Not clean: the version is put together without the branch (N-275), unless what is found
  is a matter of the record.
- **Next free place:** review AS's second read of `smalls2` (the draft
  `review-as-smalls2-second-read-prompt.draft.txt`; head `f631ccb7`).
- **Running (five):** review AQ's second read of `port1`, `testtime1` stage 3, review AL's
  ninth read (Codex); `smalls2`'s runs, review AV's third read of `closework1` (Opus).

## State at 05:25 by the clock: review AQ's second read of the port not clean; v0.34.4 does not wait for it (N-280)

- **`port1`:** review AQ's second read **not clean** (`review-aq-port1-second-read.md`,
  `review-aq-2-evidence/`): two files the tag's window saves are refused as damaged; the
  comparison red in one test over the model's whole crate; the record. Round 3 is
  **written, not sent**: `port1-round3-message.md` → the port's Opus engineer, in
  `.worktrees/new/port1`, at the next free place. Then review AQ's third read (the same
  Codex session, `.worktrees/new/reviewP`).
- **v0.34.4 does not wait for the port.** It is put together on the old platform's copy
  from what is clean when reviews AS, AV and AL have reported: one integration branch, the
  whole suite, every demo and the volumes once on it, a by-hand session (N-231), a release
  check alone, the tag. The port merges after it.
- **`smalls2`:** review AS's second read started 05:24 by its log (written here first as 05:27) (Codex, `.worktrees/v015` at
  `f631ccb7`, `review-as-smalls2-second-read-prompt.txt`). The engineer's whole runs on
  that head are still going; its report is to be saved as `smalls2-handback-opus-6.md`
  (the reviewer looks for that name).
- **Running (five):** `testtime1` stage 3, review AL's ninth read of `refgone2`, review AS's
  second read of `smalls2` (Codex); `smalls2`'s runs, review AV's third read of
  `closework1` (Opus).

## State at 05:28 by the clock: review AV's third read of `closework1` not clean; round 5 started (N-281)

- **`closework1`:** review AV's third read **not clean** (`review-av-closework1-third-read.md`,
  `review-av-3-evidence/`): "The sketch key no longer applies" after a shortcut that was
  carried out; the idle sentence's repair without a cell. Round 5 to the same Codex engineer
  (`closework1-codex-followup-5.txt`), in `.worktrees/fixhist`. Then review AV's fourth read
  (the same Opus reviewer, `.worktrees/v017`).
- **`port1`:** round 3 still **written, not sent** (`port1-round3-message.md`): the next
  free place.
- **`smalls2`:** the engineer's whole runs on `f631ccb7` are still going (its script
  `merged.sh`); review AS's second read is running beside them.
- **Running (five):** `testtime1` stage 3, review AL's ninth read of `refgone2`, review AS's
  second read of `smalls2`, `closework1` round 5 (Codex); `smalls2`'s runs (Opus).

## State at 06:26 by the clock: `closework1` round 5 in; review AV's fourth read started (N-282)

- **`closework1`:** round 5 handed back at `8e157522` (`closework1-handback-codex-6.md`,
  `closework1-round5-*.txt`). Review AV's fourth read started (the same Opus reviewer,
  `.worktrees/v017` at `8e157522`, `review-av-closework1-fourth-read-message.md`). Clean →
  the branch merges `main` if it has moved in code, and I merge it.
- **`port1`:** round 3 still **written, not sent** (`port1-round3-message.md`).
- **`smalls2`:** the engineer's run of the app's whole crate on `f631ccb7` is past two hours
  and still going (1,214 tests passed in its log at 06:25, none failed).
- **Running (five):** `testtime1` stage 3, review AL's ninth read of `refgone2`, review AS's
  second read of `smalls2` (Codex); `smalls2`'s runs, review AV's fourth read (Opus).

## State at 06:39 by the clock: review AS's second read of `smalls2` not clean; `smalls2` leaves v0.34.4; the port's round 3 sent (N-283)

- **`smalls2`:** review AS's second read **not clean** (`review-as-smalls2-second-read.md`,
  `review-as-2-evidence/` with the frames). Round 4 is **written, not sent**:
  `smalls2-round4-message.md` → the same Opus engineer in `.worktrees/tester`, when its
  whole runs on `f631ccb7` have ended and it has handed them back (its app run: 1,215
  passed, 4 failed; engine, model and demos were still going at 06:39). **Not in v0.34.4.**
- **`port1`:** round 3 **sent 06:37** to its Opus engineer (`.worktrees/new/port1`).
- **v0.34.4** = `main` (`testtime1`, `seed1`) + `closework1` and `refgone2` if the reads now
  running are clean. To do when it is put together: the roadmap's v0.34.4 line (take
  `smalls2` out), the changelog's known problems (a long notice cut at the bar's edge).
- **Running (five):** `testtime1` stage 3, review AL's ninth read of `refgone2` (Codex);
  `smalls2`'s runs, review AV's fourth read of `closework1`, `port1` round 3 (Opus).

## State at 06:45 by the clock: `closework1` merged; `refgone2` round 10 (N-284)

- **`closework1`: MERGED into `main` as `f9593b5a`** on review AV's fourth read
  (`review-av-closework1-fourth-read.md`): one fault left, no work lost, listed under
  "Still open"; its repair is the piece `heldcue1` (a fresh engineer).
- **`refgone2`:** review AL's ninth read (`review-al-refgone2-ninth-read.md`,
  `review-al-9-evidence/`): no lost work or wrong number; a red seam test from round 9.
  Round 10 (`refgone2-round10-message.md`) to round 9's Opus engineer; then one narrow read
  by review AL; clean → merged; not → out of v0.34.4.
- **v0.34.4** = `main` + `refgone2` if clean. Then: the whole suite, every demo and the
  volumes once on `main`; a by-hand session; a release check alone; the tag. To do when it
  is put together: the roadmap's v0.34.4 line (take `smalls2` out, add `heldcue1` to what
  follows).
- **`smalls2`:** round 4 written, not sent (waits for its engineer's runs to end).
- **`port1`:** round 3 running since 06:37.

## State at 06:46 by the clock: `refgone2` round 10 sent; `heldcue1` started

- **`refgone2`:** round 10 sent 06:45 to round 9's Opus engineer (`.worktrees/refgone2`).
  When it hands back: review AL's tenth, narrow read (the same Codex session,
  `.worktrees/audit` moved to the branch's head, which then holds `main`).
- **`heldcue1`:** a fresh Codex engineer started 06:46 on the branch `heldcue1` (cut from
  `main` at `02539e3f`) in `.worktrees/fixhist`; brief `heldcue1-brief.txt`. For v0.34.5.
  Its review goes to the Opus reviewer who found the fault (review AV).
- **Running (five):** `testtime1` stage 3, `heldcue1` (Codex); `smalls2`'s runs, `port1`
  round 3, `refgone2` round 10 (Opus).

## State at 07:09 by the clock: `testtime1` stage 3 held and resumed (N-285)

- **`testtime1` stage 3:** the engineer stopped on the first difference of its comparing
  mode (`testtime1-handback-codex-4.md`): one request, two equal meshes, one `still_building`
  notice. Ruled (N-285): only answers built within the first allowance are remembered and
  nothing is replayed on the way; a count first; a bound on the process (12 GB) with
  forgetting; stop if under a third of the CPU is saved. Resumed 07:09
  (`testtime1-codex-followup-4.txt`), `.worktrees/v018`, head `7f320e3e`, not merged.
- **My early run** of the three status modules on `main`'s merged code (`.worktrees/v019`,
  started 06:50, four threads): output in the session folder `scratchpad/v0344/status-modules.txt`.
- **Running (five + my run):** `testtime1`, `heldcue1` (Codex); `smalls2`'s runs, `port1`
  round 3, `refgone2` round 10 (Opus).

## State at 07:42 by the clock: `refgone2` round 10 in; review AL's tenth read started (N-286)

- **`refgone2`:** round 10 at `264cec92` (`refgone2-handback-opus-14.md`); review AL's
  tenth, narrow read started 07:41 (`review-al-refgone2-tenth-read-prompt.txt`,
  `.worktrees/audit`). Clean → merge (`git merge refgone2` on `main`: no conflict
  expected, the branch holds `main`) → v0.34.4's whole runs. Not → out of v0.34.4.
- **`smalls2`:** its engineer's model run on `f631ccb7` has one red table (4 of 96 cells of
  `refgone`'s table); added to `smalls2-round4-message.md`, still not sent (its demos were
  running at 07:41).
- **Running (five + my run):** `testtime1` stage 3, `heldcue1`, review AL (Codex);
  `smalls2`'s runs, `port1` round 3 (Opus); my status-modules run on `main`.

## State at 07:44 by the clock: `heldcue1` in; review AV reads it (N-287)

- **`heldcue1`:** handed back at `74adcff5` (`heldcue1-handback-codex.md`,
  `heldcue1-cause.md`). Review AV's read started 07:44 (`review-av-heldcue1-message.md`,
  `.worktrees/v017`). Clean before review AL's tenth read reports → merged into v0.34.4
  (move its changelog piece from the v0.34.5 heading; take the line out of "Still open").
  Otherwise v0.34.5.
- **Running (five + my run):** `testtime1` stage 3, review AL's tenth read (Codex);
  `smalls2`'s runs, `port1` round 3, review AV (Opus); my status-modules run on `main`.

## State at 07:50 by the clock: `heldcue1` merged for v0.34.4 (N-288)

- **`heldcue1`: MERGED into `main` as `d7832fc1`** on review AV's read, clean by N-101
  (`review-av-heldcue1.md`). Its changelog piece is under v0.34.4; the "Still open" item
  is out.
- **v0.34.4** holds `testtime1`, `seed1`, `closework1`, `heldcue1`; `refgone2` if review
  AL's tenth read is clean. Then the whole runs in `.worktrees/v019` moved to `main`.
- **Running (four + my run):** `testtime1` stage 3, review AL's tenth read (Codex);
  `smalls2`'s runs, `port1` round 3 (Opus); my status-modules run on `main`'s earlier
  code (before `heldcue1`).

## State at 08:34 by the clock: `refgone2` merged; v0.34.4's content closed; by-hand session 15 running (N-289)

- **`refgone2`: MERGED into `main` as `d236c6bb`** on review AL's tenth read, clean by
  N-101 (`review-al-refgone2-tenth-read.md`). `main` is now `89eaa705` (two changelog
  lines corrected after the merge; code = `d236c6bb`).
- **v0.34.4 = `testtime1` (stages 1, 2), `seed1`, `arc1`, `closework1`, `heldcue1`,
  `refgone2`.** Built in `.worktrees/v019`; every test compiles. Fixed binaries for the
  by-hand session: `scratchpad/main-bin-d236c6bb/`.
- **By-hand session 15** (Opus) started 08:34: `by-hand-15-brief.md`; its folder is
  `scratchpad/tester15/`; it reads the changelog in `.worktrees/reviewA` (at `89eaa705`).
- **The version's runs, in `.worktrees/v019`:** the three status modules on `d236c6bb`
  since 08:31 (`scratchpad/v0344/status-modules-2.txt`); then the rest of the suite, every
  demo, the volumes. The earlier run (code before the two merges) was stopped at 42 of 70
  passed, none failed.
- **Then:** rule the by-hand report; ROADMAP (v0.34.4's line cut to what is in it; the rest
  to v0.34.5), the changelog's known problems and the grade, README's status line; tag.
- **Still owed:** `smalls2` round 4 (message written, not sent: its engineer's demo run has
  not handed back); AQ's third read after `port1` round 3; `testtime1` stage 3's review.

## State at 09:13 by the clock: by-hand session 15 in (nothing stops the tag; 24, 23, 16); four probes asked of review AV

- **By-hand session 15:** 08:34 to 09:09, all seven steps; about 35 volumes right; no work
  lost, no crash, no hang (`by-hand-15-report.md`, `by-hand-15-notes.md`, parts, pics).
  Findings: a Fillet's pick says "1 edge, 8 mm" and the tangent chain is rounded; a piece
  cut in two called "changed its ends", one sentence twice; Sketch on Face takes two
  presses; a fourth typed length not kept, unsaid; both pieces of a split edge named alike.
- **Its notes hold two more that the report leaves out:** Save with Edges open drops the
  pick in hand without a word; a size typed behind a held close may lose the close's
  receipt (not proven by the session).
- **Review AV** (Opus) probes four of these, head against tag, since 09:13
  (`review-av-byhand15-probes-message.md`). Then decision N-290 rules each: stops the tag,
  repaired now, or listed.
- **The version's runs:** the status modules on `d236c6bb` since 08:31, still running.

## State at 09:30 by the clock: the by-hand findings ruled (N-290); nothing stops the tag

- **Review AV's four probes** (`review-av-byhand15-probes.md`): each observation is the
  same as on the tag or better; every pair of saved files identical.
- **Ruled (N-290):** all listed in the changelog (v0.34.4, "Found by hand on this build, not
  repaired"); new pieces in the roadmap's v0.34.5 row: `facefirst1`, `chainsay1`,
  `savehand1`; the sentence said twice goes to `smalls2`'s round 4 (its message, still not
  sent, has a new section 6: merge `main` again, and that item).
- **Left for the tag:** the version's runs (status modules running; then the rest, demos,
  volumes, the comparison); the entry's head (release check, grade), README's status line,
  the roadmap's status paragraph; `git tag v0.34.4`.

## State at 09:32 by the clock: `testtime1` stage 3 closed unmerged; `facefirst1` started (N-291)

- **`testtime1` stage 3:** stopped under N-285 (19.4 per cent of the status tables' CPU at
  most, a third asked): `testtime1-handback-codex-5.md`. Not merged; branch `testtime1` at
  `7f320e3e` in `.worktrees/v018` stays as the record. No review needed.
- **`facefirst1`** (fresh Codex engineer) since 09:32: brief `facefirst1-brief.txt`;
  `.worktrees/fixhist` [facefirst1]; folder `scratchpad/codex/facefirst1/`. Then a
  review by a fresh Opus engineer.
- **Running (four):** `facefirst1` (Codex); `smalls2`'s runs, `port1` round 3 (Opus); the
  version's status-modules run.

## State at 09:38 by the clock: `smalls2` round 4 sent

- **`smalls2`:** its engineer handed back the merged runs (`smalls2-handback-opus-6.md`;
  head `40aa2f87`: the four `seed_off` cells and the four `refgone` cells repaired).
  Round 4 sent 09:38 (`smalls2-round4-message.md`, six items). Then review AS's third read.
- **Running (five):** `facefirst1` (Codex); `smalls2` round 4, `port1` round 3 (Opus);
  the version's two runs in `.worktrees/v019` (status modules; the rest, demos, volumes,
  comparison).

## State at 12:06 by the clock: the version's runs green so far; `facefirst1` and `port1` round 3 in (N-292)

- **v0.34.4's runs on `d236c6bb`:** status modules 72 passed; the rest 2,680 passed, 0
  failed, 8 ignored; demos 34 of 34; volumes 39 as recorded. The solver comparison (the
  model's crate with `SOLID_SKETCH_COMPARE=1`) is running; then the entry's head, the
  grade, README, roadmap, tag.
- **`facefirst1`:** in at `7222ff6b` (`facefirst1-handback-codex.md`); my law's point (e)
  corrected (a view command leaves the tool in hand): follow-up 1 sent 12:04
  (`facefirst1-codex-followup-1.txt`). Its review by a fresh Opus engineer after that.
- **`port1` round 3:** in at `e579e635` (`port1-handback-opus-3.md`). Review AQ's third
  read started 12:06 (`review-aq-port1-third-read-prompt.txt`).
- **`smalls2` round 4:** running.

## State at 12:09 by the clock: `refsay1` stage 1 started (N-293)

- **`refsay1` stage 1** (fresh Opus engineer) since 12:09: `refsay1-stage1-brief.md`;
  `.worktrees/audit` [refsay1]; folder `scratchpad/refsay1/`. An inventory and a
  proposal; I rule the interface on it. `cue1`, `selfclose1`, `weld1` wait for the port.
- **Running (five):** `facefirst1` follow-up 1, review AQ's third read (Codex); `smalls2`
  round 4, `refsay1` stage 1 (Opus); the version's comparison run.

## State at 12:41 by the clock: `refsay1` stage 1 in and ruled (N-294); stage 2 sent

- **`refsay1` stage 1:** `refsay1-stage1-handback-opus.md`, `refsay1-stage1-detail.txt`
  (head `b4802438`): seven kinds, 49 cells: said 36, silent same number 6, silent with a
  number moved 7. **Stage 2 sent 12:41** (`refsay1-stage2-message.md`): a free-plane sketch
  says an unheld end; a sketch's whole edge that has split says so; Hole and patterns stay
  silent; Mirror's copy wording. Its read → review AL (Codex). Stage 3 after: a piece cut
  again reads as split, pieces that read alike. `loftnames1` queued.
- **Running (five):** `facefirst1` follow-up 1, review AQ's third read (Codex); `smalls2`
  round 4, `refsay1` stage 2 (Opus); the version's comparison run.

## State at 12:52 by the clock: **v0.34.4 tagged** (N-295); the grade is 88

- **The checks on `d236c6bb`** (08:32 to 12:52, four threads, beside the other work):
  2,752 tests passed, 0 failed, 8 ignored; 34 demos; 39 volumes as recorded; the solver
  comparison 870 passed, 4 ignored. Logs: `scratchpad/v0344/` (`status-modules-2.txt`,
  `rest.txt`, `demos.txt`, `volumes.txt`, `compare.txt`), copied beside this file as
  `v0.34.4-check/` (the result lines only).
- **The record:** the changelog's entry (head, known problems of the release as a whole,
  the grade's table), README's status line, the roadmap's status paragraph and row.
- **Binaries of the tag:** `.worktrees/keep/main-bin-v0.34.4/`.
- **In work for v0.34.5:** `facefirst1` (correction), `smalls2` round 4, `refsay1` stage
  2, review AQ's third read of `port1`.

## State at 12:55 by the clock: `savehand1` stage 1 started (N-296)

- **`savehand1` stage 1** (a fresh Codex engineer, `.worktrees/v016`, branch
  `savehand1` from `main`): an inventory of what Save does with a tool in hand, a
  generated table, a page on two laws. No repair. Brief: `savehand1-stage1-brief.txt`.
- **Running (five):** `facefirst1` follow-up 1, review AQ's third read, `savehand1`
  stage 1 (Codex); `smalls2` round 4, `refsay1` stage 2 (Opus).

## State at 13:30 by the clock: `savehand1` stage 1 in and ruled (N-297); stage 2 sent

- **`savehand1` stage 1:** `savehand1-stage1-handback-codex.md`,
  `savehand1-stage1-detail.txt` (head `5219e373`): 262 states; Save writes what Return
  would in 26, what Escape would in 55 (it closes a form or a panel with its picks), 171
  all agree, 10 neither; the window and the file differ after Save in 85, said in 24.
  Cmd-S with the caret in a field does nothing.
- **The law of Save, N-297.** Stage 2 sent 13:30 to the same Codex engineer
  (`savehand1-stage2-message.txt`). Its read → an Opus engineer.
- **Running (five):** `facefirst1` follow-up 1, review AQ's third read, `savehand1`
  stage 2 (Codex); `smalls2` round 4, `refsay1` stage 2 (Opus).

## State at 13:40 by the clock: `facefirst1`'s correction in (N-298); review AW started

- **`facefirst1` follow-up 1:** `facefirst1-handback-codex-2.md` (head `f82651be`):
  the tool stays in hand through the views, Fit, Perspective and the display modes; 855
  cells; the app's whole crate 1,286 passed; 13 demos.
- **Review AW** (a fresh Opus engineer, `.worktrees/v017` detached at `f82651be`,
  started 13:40): `review-aw-facefirst1-brief.md`. Clean → I merge it for v0.34.5.
- **Running (five):** review AQ's third read, `savehand1` stage 2 (Codex); `smalls2`
  round 4, `refsay1` stage 2, review AW (Opus).

## State at 13:45 by the clock: `smalls2` round 4 in (N-299); review AS's third read started

- **`smalls2` round 4:** `smalls2-handback-opus-7.md` (head `b976d2ff`): the hint gives
  way to the receipt; three lines at most of everything; one line back on the tag's rows;
  the failure said once after Return in Edges. App whole 1,300 passed; model+engine 1,334;
  34 demos. Four frames: `smalls2-round4-frames/`.
- **Review AS, third read** (Codex, resumed, `.worktrees/v015` at `b976d2ff`, started
  13:45): `review-as-smalls2-third-read-prompt.txt`. Verdict on N-101's line.
- **Running (five):** review AQ's third read, `savehand1` stage 2, review AS's third
  read (Codex); `refsay1` stage 2, review AW (Opus).

## State at 14:12 by the clock: review AW clean (N-300); `facefirst1` follow-up 2 sent

- **Review AW:** `review-aw-facefirst1.md`: clean by N-101 at `f82651be`. Ruled: the
  cue becomes "Click a flat face or a plane to start a sketch on it."; a held click's
  wrong words behind a rebuild → `meter1` (listed); Save with the tool in hand →
  `savehand1`.
- **`facefirst1` follow-up 2** (Codex, resumed, sent 14:12):
  `facefirst1-codex-followup-2.txt`: merge `main`, the changelog's piece under v0.34.5,
  the cue. Then review AW checks the diff and I merge.
- **Running (five):** review AQ's third read, `savehand1` stage 2, review AS's third
  read, `facefirst1` follow-up 2 (Codex); `refsay1` stage 2 (Opus).

## State at 14:23 by the clock: review AS's third read clean (N-301); `smalls2` round 5 sent

- **Review AS, third read:** `review-as-smalls2-third-read.md`: clean by N-101 at
  `b976d2ff`. Ruled: `says_failure` keeps "Showing <row>" (repaired before the merge);
  the stale fit and the hover's leave at 640 → a fresh engineer, `barfit1`, after the
  merge; the rest listed.
- **`smalls2` round 5** (the same Opus engineer, sent 14:23): `smalls2-round5-message.md`.
  Then review AS reads the diff, then I merge.
- **Running (five):** review AQ's third read, `savehand1` stage 2, `facefirst1`
  follow-up 2 (Codex); `refsay1` stage 2, `smalls2` round 5 (Opus).

## State at 14:24 by the clock: `facefirst1` follow-up 2 in (`35327038`); review AW checks it

- `facefirst1-handback-codex-3.md`: `main` merged (`ceab27e8`), the cue is "Click a flat
  face or a plane to start a sketch on it." (two lines), 27 picking tests with the 855
  cells, 13 demos. I read the diff: the string and the table's constant.
- **Review AW** (resumed 14:24, `.worktrees/v017` at `35327038`): the two lines, the
  changelog's resolution, the table, one window. Clean → I merge.
- **Running (five):** review AQ's third read, `savehand1` stage 2 (Codex); `refsay1`
  stage 2, `smalls2` round 5, review AW (Opus).

## State at 14:29 by the clock: **`facefirst1` merged** (`cd9afcea`, N-302); `approx1` stage 1 started

- **Merged:** `facefirst1` on review AW's second look (`review-aw-facefirst1-second-look.md`).
  The first code on `main` since v0.34.4's tag. The changelog's v0.34.5 entry lists the
  two items its review found and did not repair.
- **`approx1` stage 1** (a fresh Opus engineer, `.worktrees/reviewA`, branch `approx1`,
  started 14:29): `approx1-stage1-brief.md`. The link at r5.5: approximate after the edit,
  failed after reopening. Cause, table of routes, proposal. No repair.
- **Running (five):** review AQ's third read, `savehand1` stage 2 (Codex); `refsay1`
  stage 2, `smalls2` round 5, `approx1` stage 1 (Opus).

## State at 15:40 by the clock: `approx1` stage 1 in and ruled (N-303); stage 2 sent

- **`approx1` stage 1** (`3498c6b4`, tests only): `approx1-stage1-handback-opus.md`,
  `approx1-stage1-detail.txt`, `approx1-stage1-probe-run.txt`. The engine agrees with
  itself; the window takes a preview after the final failure of the same recipe
  (`replies.rs:378`), and the next plan never asks again. 10 routes by 5 documents, 50
  cells: the link at 5.5 and at 6 disagree by three routes of ten.
- **Ruled (N-303):** the truth is the failure; the one-line repair now (the replacement
  path already holds the same rule); the table asserts "every route equals Open"; widened
  by routes (Recovered, Reload, Delete then Undo, Rebuild from the menu, a value typed
  while answers are held) and documents (just over the named width; fillet not last; the
  link nested). The roadmap's second update stays after the port, with this as evidence.
- **Stage 2** (the same Opus engineer, sent 15:40): `approx1-stage2-message.md`. Its
  review goes to a Codex engineer.
- **Running (five):** review AQ's third read, `savehand1` stage 2 (Codex); `refsay1`
  stage 2, `smalls2` round 5, `approx1` stage 2 (Opus).

## State at 17:06 by the clock: `smalls2` round 5 in (`f7f8bcae`); review AS's fourth look started

- `smalls2-handback-opus-8.md`: `says_failure` leaves out only the failure the receipt
  said ("Showing Mirror 1" stays; rule-out: both cells fail); the app's whole crate 1,301
  passed; 34 demos passed. A side effect it names: Edges refused on a Fillet whose Intersect
  did not build now ends "... Nothing of Part 1 is shown" (expectation changed). The rename
  ended by a click on another row says only "Selected ..." on the tag too: listed. Three
  lines for the next engineer on the bar's fit.
- I read the diff of `app/src/health.rs`: `Holds::said` beside `Holds::failure`,
  `part_sentence` leaves out the failure and its reason only.
- **Review AS, fourth look** (Codex, resumed, `.worktrees/v015` at `f7f8bcae`):
  `review-as-smalls2-fourth-look-prompt.txt`. Clean → I merge `smalls2`; then `barfit1`
  to a fresh Codex engineer (its brief is drafted in the session folder).
- **Running (five):** review AQ's third read, `savehand1` stage 2, review AS's fourth look
  (Codex); `refsay1` stage 2, `approx1` stage 2 (Opus).

## State at 17:58 by the clock: review AQ's third read of the port is **not clean** (N-304); round 4 sent

- `review-aq-port1-third-read.md`, `review-aq-3-evidence/`: everything asked is green
  (comparison 867, model 867, engine 466, 965 of 973 files identical, 2,064 bodies in the
  same state, volumes 39), and **a whole part the tag builds has no body on the head**: a
  plate with a shelf 5e-10 thick, made on the tag's window by eight typed sizes: "about 500
  mm3" on the tag, "Two sides of the outline overlap. Nothing of Part 1 is shown" on the
  head. Also 15,000 and 6,000. And an older fault on both: a neck of 8,000 mm3 lost at
  reopen.
- **Ruled (N-304), mine:** N-280 let the zero judge "a build". What is in a document builds
  by the tag's tests to the letter; the zero stands at the door (a gesture, a new feature's
  acceptance). The round ends at a measurement (the reviewer's body table on the changed
  head), and I rule on it before the whole runs.
- **`port1` round 4** (the same Opus engineer, sent 17:58): `port1-round4-message.md`.
- **Running (five):** `savehand1` stage 2, review AS's fourth look (Codex); `refsay1`
  stage 2, `approx1` stage 2, `port1` round 4 (Opus).

## State at 18:46 by the clock: `savehand1` stage 2 in (`1cd889f2`, N-305); review AX started

- `savehand1-stage2-handback-codex.md`: the seven rules built, 265 cells by both routes,
  187 changed; four window runs; the app's whole crate 1,291 passed; 33 of 34 demos. The red
  one (`demos/v0.33.sh`) relied on Save putting the Hole tool down: ruled, the demo follows
  the law (a second Escape), in the engineer's last round.
- **Review AX** (a fresh Opus engineer, `.worktrees/v017` at `1cd889f2`):
  `review-ax-savehand1-brief.md`.
- **Order:** `smalls2` merges first (it reworks the bar this branch touches); then the
  engineer's last round: the review's findings, the demo, the merge of `main`, the whole
  crate; then a look at the merged difference.
- **Running (five):** review AS's fourth look (Codex); `refsay1` stage 2, `approx1`
  stage 2, `port1` round 4, review AX (Opus).

## State at 18:49 by the clock: review AS's fourth look clean (N-306); `smalls2` round 6 (small) sent

- `review-as-smalls2-fourth-look.md`: clean by N-101 at `f7f8bcae`. One finding: the
  fifth round's changed expectation ("Nothing of Part 1 is shown") is the test's state and
  not the window's, which says "1 feature waits for Intersect 1"; the changelog repeats it.
- A trial merge of mine (`9f7e1826`, detached in `.worktrees/v019`, not on `main`) shows
  two conflicts with `main` since `facefirst1`: the changelog's heading and one condition
  in `commands.rs`.
- **`smalls2` round 6** (the same Opus engineer, sent 18:49): `smalls2-round6-message.md`:
  the test's state made the window's; `main` merged with the other side described; narrow
  runs and demos. Then review AS reads the difference (Codex), then I merge.
- **Running (five, all Opus):** `refsay1` stage 2, `approx1` stage 2, `port1` round 4,
  review AX, `smalls2` round 6. The Codex places come back with review AS's look,
  `barfit1` and the reads of `refsay1` and `approx1`.

## State at 19:36 by the clock: review AX of `savehand1` clean by N-101 (N-307); its last round waits for `smalls2`

- `review-ax-savehand1.md`: clean. Findings ruled: a step back (Save says nothing with a
  chain in hand and the pointer over the view) repaired before the merge; the branch's own
  three-line bar comes out for `smalls2`'s (mine: N-297's rule 6 on a branch without
  `smalls2`); a picker's cue back after Save; `demos/v0.33.sh`'s second Escape; "Release
  the mouse button to save"; the first Save of a new document listed as `savehand2`.
- `savehand1-last-round-message.txt`: written, **not sent**: it goes to the Codex engineer
  when `smalls2` is in `main` (its first step is that merge).
- **Running (four, all Opus):** `refsay1` stage 2, `approx1` stage 2, `port1` round 4,
  `smalls2` round 6. The fifth place is free: what is behind these touches the same files.

## State at 20:18 by the clock: `approx1` stage 2 in (`fb9e4389`, N-308); review AY started

- `approx1-stage2-handback-opus.md`, `approx1-stage2-detail.txt`: one named test
  (`BuildList::takes_preview`) at both doors; the table asserts every route equals Open:
  16 routes, 15 documents, 92 cells, 303 s; with the line out 10 cells fail; a hidden window
  says the same by the typed and the opened route. App 1,237 and 7; status modules 72; model
  871; demos 34.
- **Review AY** (a fresh Codex engineer, `.worktrees/gate` at `fb9e4389`):
  `review-ay-approx1-prompt.txt`.
- **Running (four):** review AY (Codex); `refsay1` stage 2, `port1` round 4, `smalls2`
  round 6 (Opus).

## State at 20:31 by the clock: `refsay1` stage 2 in, review AL reads it (N-309); `port1`'s measurement accepted, two cells first (N-310)

- `refsay1-stage2-handback-opus.md` (head `8a24ac29`): N-294's ruling built, every recorded
  figure the same; model and engine 1,330, app 1,284, demos 34, volumes 39.
  `review-al-refsay1-prompt.txt`: review AL's eleventh read (Codex, resumed). Its session
  kept its old working folder (`.worktrees/audit`, the branch's own worktree, at the same
  head) although it was started from `.worktrees/refgone2`: both are checked when it ends.
- `port1-handback-opus-4.md`, `port1-round4-evidence/` (head `3890547f`): no result of
  2,064 differs from the tag in state or words; seven tag-made parts in `builds_as_tag`.
  `port1-round4-part2-message.md`: sent. M1 (the tag's saved f1c with its failed Extrude,
  opened on the head) and M2 (how many corpus sketches the door refuses as they stand)
  first; then a row, two door cells, the record, the engine's and model's runs. The app's
  whole crate and the demos once, after the four other branches are in `main`.
- **Running (four):** reviews AY and AL (Codex); `smalls2` round 6 and `port1` (Opus).
  `savehand1`'s last round waits for `smalls2` in `main`.

## State at 20:34 by the clock: five at work (N-311)

- `port1-m1-m2-message.md`: both cells as expected (the tag saves a solved pose and the
  head fails that file in the tag's words; only f1c and the four ZeroLine cells stand
  refused at the door). The engineer goes on and sends its head before the long runs;
  review AQ's fourth read starts on that head.
- `smalls2-handback-opus-9.md` (head `cd84fccb`), `smalls2-round6-frames/`,
  `review-as-smalls2-fifth-look-prompt.txt`: review AS's fifth look running.
- `loftnames1-stage1-brief.md`: a fresh Opus engineer, `.worktrees/reviewB`, branch
  `loftnames1` cut from `refsay1`'s head; tests and probes only.
- **Running (five):** reviews AY (`approx1`), AL (`refsay1`), AS (`smalls2`), all Codex;
  `port1` round 4 part 2 and `loftnames1` stage 1, Opus.
- **Waiting:** `savehand1`'s last round (message written) and `barfit1` (brief drafted in
  the session's scratch folder), both for `smalls2` in `main`.

## State at 20:41 by the clock: `smalls2` merged (`56117cd4`, N-312); `savehand1`'s last round sent

- `review-as-smalls2-fifth-look.md`: clean by N-101 at `cd84fccb`. The merge had no
  conflict. Not run on the merged head: the app's whole crate (the next run that holds it
  is `savehand1`'s).
- `savehand1-last-round-message.txt`: sent to the Codex engineer (20:41).
- `review-aq-port1-fourth-read-prompt.txt`: written, the port's head `ee908578`; it
  starts at the next free place.
- **Order:** `barfit1` after `savehand1` is in `main` (both change the bar's code in
  `refresh.rs`). After review AL, `refsay1`'s engineer merges `main` and makes
  `refgone/cells.txt` again (changed by both sides).
- **Running (five):** reviews AY and AL and `savehand1`'s engineer (Codex); `port1` (its
  engine and model runs) and `loftnames1` stage 1 (Opus).

## State at 20:51 by the clock: review AY clean (N-313); review AQ's fourth read of the port running

- `review-ay-approx1.md`: clean by N-101 at `fb9e4389`; the side a guard can hurt pressed
  and found whole. `approx1-closing-round-message.md`: written, **not sent** (five at
  work): the engineer merges `main`, holds the table's routes to the code's list of
  commands, adds a nested part's panel to its cells, corrects the record. Then review AY's
  second look and the merge.
- Review AQ's fourth read of `port1` (head `ee908578`): running since about 20:50.
- **Running (five):** review AL (`refsay1`), `savehand1`'s last round, review AQ (Codex);
  `port1` (its engine and model runs), `loftnames1` stage 1 (Opus).
- **Waiting for a place:** `approx1`'s closing round (Opus). **Waiting for a merge:**
  `barfit1` (for `savehand1`).

## State at 21:23 by the clock: the port's fourth read not clean (N-314), round 5 with a fresh engineer; `loftnames1`'s inventory ruled (N-315)

- `review-aq-port1-fourth-read.md`, `review-aq-4-evidence/`: a sketch on a face holding a
  detail under the zero is shown at stored points after the Box under it is widened, and
  Release Reference moves the boss 5 mm. Cause traced to the engine's draw route, with a
  control. Everything else of round 4 confirmed.
- `port1-round5-brief.md`: a fresh Opus engineer, `.worktrees/new/reviewP`, branch
  `port1r5` from `ee908578`. The previous engineer finishes its engine and model runs on
  `ee908578` and hands them back; it changes no more code.
- `approx1-closing-round-message.md`: sent to its engineer.
- `loftnames1-stage1-handback-opus.md`, `loftnames1-stage1-detail.txt`,
  `loftnames1-stage1-probes.diff`; `loftnames1-stage2-message.md`: written, **not sent**
  (five at work).
- **Running (five):** review AL (`refsay1`), `savehand1`'s last round (Codex); the port's
  previous engineer (runs), the port's round 5, `approx1`'s closing round (Opus).
- **Waiting for a place:** `loftnames1` stage 2. **Waiting for a merge:** `barfit1`.
  **Queued by a finding:** `chamferend1` (a Chamfer ending at a conical wall builds short).

## State at 21:25 by the clock: review AL clean (N-316); `refsay1`'s closing round sent

- `review-al-refsay1.md`: clean by N-101 at `8a24ac29`; nothing built has moved (39
  volumes, 401 figures, 96 rows, 38,254 answers of the one rule over 1,271 parts).
- `refsay1-closing-round-message.md`: sent. The engineer merges `main` (the table
  `refgone/cells.txt` was changed by both sides), records a split that still says nothing
  (stage 3's), gives a mixed sketch both doors.
- `loftnames1-stage2-message.md` now begins with a merge of `main`; it is sent when
  `refsay1` is merged.
- **Running (five):** `savehand1`'s last round (Codex); the port's previous engineer
  (runs), the port's round 5, `approx1`'s closing round, `refsay1`'s closing round (Opus).
- **Next looks (Codex):** AY at `approx1`'s new head, AL at `refsay1`'s, AX at
  `savehand1`'s, AQ's fifth read of the port. **Waiting for a merge:** `loftnames1` stage
  2 (for `refsay1`), `barfit1` (for `savehand1`).

## State at 21:54 by the clock: `approx1`'s closing round in, review AY's second look running; the port's stage A ruled (N-317)

- `approx1-closing-handback-opus.md`: head `2c39d25f`; `main` merged (one conflict, a list
  of test modules); all 88 failed cells re-recorded for the words `smalls2` changed, no
  size or volume moved by the engineer's account; the guard sorts 58 variants into three
  lists. `review-ay-approx1-second-look-prompt.txt`: the look, running.
- `port1-round5-stage-a-handback-opus.md`, `port1-round5-stage-a-detail.txt`,
  `port1-round5-stage-a-evidence/`: 84 calls judge at the zero; 11 show or say a document's
  sketch with no gesture; 6 are solves with no gesture. 56 tag-made parts on both builds:
  30 differ when a sketch row is selected. `port1-round5-stage-b-message.md`: sent.
- `chamferend1-stage1-brief.md`: written, **not started** (five at work).
- **Running (five):** review AY's second look, `savehand1`'s last round (Codex); the
  port's previous engineer (runs), the port's round 5 stage B, `refsay1`'s closing round
  (Opus).
- **Waiting:** `chamferend1` (a place); `loftnames1` stage 2 (`refsay1`'s merge);
  `barfit1` (`savehand1`'s merge).

## State at 22:13 by the clock: `approx1` merged (N-318); `chamferend1`'s measurement started

- `review-ay-approx1-second-look.md`: clean by N-101 at `2c39d25f`. Merged as `46e4a361`.
  Listed: `approx2` (the routes the table does not hold, three of them wrongly called
  "not a route", the guard's reading of attributed variants).
- `chamferend1-stage1-brief.md`: started, a fresh Codex engineer in `.worktrees/tester`
  (branch `chamferend1` from `main`), tests and private probes only.
- **Running (five):** `savehand1`'s last round, `chamferend1` stage 1 (Codex); the port's
  previous engineer (runs), the port's round 5 stage B, `refsay1`'s closing round (Opus).
- **Waiting:** `loftnames1` stage 2 (`refsay1`'s merge); `barfit1` (`savehand1`'s merge).
- **Not run on `main` since two merges:** the app's whole crate (once, alone, at the end).

## State at 22:52 by the clock: `savehand1`'s last round in; review AX's second look running on a trial merge

- `savehand1-last-round-handback-codex.md`: head `1a612247`; `main` merged (four
  conflicts: the changelog, `fields.rs`, `layout.rs`, `refresh.rs`; its own bar is out
  and Save uses the shared one); 88 of 265 cells changed in words; the app's whole crate
  1,311 passed and 34 demos passed on that head.
- `review-ax-savehand1-second-look-message.md`: sent. The reviewer reads `2c090f21`, a
  trial merge of the head into `main` as it is now (with `approx1`), in `.worktrees/v017`
  on branch `trial/savehand1`. It is not `main`.
- **Running (five):** `chamferend1` stage 1 (Codex); review AX's second look, the port's
  previous engineer (runs), the port's round 5 stage B, `refsay1`'s closing round (Opus).
- **Waiting:** `barfit1` (for `savehand1`'s merge), `loftnames1` stage 2 (for `refsay1`'s).

## State at 23:11 by the clock: `refsay1`'s closing round in; review AL's twelfth look running on a trial merge

- `port1-handback-opus-5.md`: the port's baseline on `ee908578` (engine 466, model 877
  plain and compared, 39 volumes). That engineer has finished.
- `refsay1-closing-handback-opus.md`, `refsay1-closing-frames/`: head `b28cfefe`; `main`
  merged; three lines record the split that says nothing (2700 to 540, 1980 to 1260
  twice); a mixed sketch has both doors; the panel at 1320 wide is whole.
- `review-al-refsay1-twelfth-look-prompt.txt`: running. The reviewer reads `caf46061`, a
  trial merge of the head into `main` as it is now (with `approx1`), in `.worktrees/audit`
  on branch `trial/refsay1`. It is not `main`.
- **Running (five):** `chamferend1` stage 1, review AL's twelfth look (Codex); review AX's
  second look, the port's round 5 stage B (Opus). Four; the fifth place is kept for
  `barfit1` or `loftnames1` stage 2, whichever merge comes first.
- **To tell the port's engineer when `refsay1` merges:** it changes
  `crates/engine/src/bindings/sketch.rs` and `part_reference/solve.rs`, which round 5
  changes too.

## State at 23:15 by the clock: `chamferend1` measured and ruled (N-319); its stage 2 running

- `chamferend1-stage1-handback-codex.md`, `chamferend1-stage1-detail.txt`,
  `chamferend1-stage1-probes.diff`: the kernel's bevel is right; the facade's
  triangulation refuses it (two parameters of one corner 8e-8 apart on the bevel's plane,
  taken for a pole) and the program shows an approximate body with a flat end, saying so.
  114 cells against hand figures: 84 exact all right; 29 approximate off (23 on a body of
  triangles, 4 on the conical Loft, 2 on a revolved arc).
- `chamferend1-stage2-message.md`: sent. No pole on a plane, in the facade; the whole
  corpus compared with and without it first; the facade's commit is read by the architect.
- `loftnames1-stage2-message.md`: its line on this finding corrected.
- **Running (four):** review AL's twelfth look, `chamferend1` stage 2 (Codex); review AX's
  second look, the port's round 5 stage B (Opus).

## State at 23:25 by the clock: `savehand1` merged (N-320); `barfit1` started

- `review-ax-savehand1-second-look.md`: clean by N-101 on the trial merge; `main` now
  holds `savehand1` (the merge `5d63584c`, the same tree as the trial outside `docs/`).
- `barfit1-brief.md`: started, a fresh Codex engineer in `.worktrees/fixhist` (branch
  `barfit1` from `main`); six cases of the status bar's stale fit; one round.
- **Running (four):** review AL's twelfth look, `chamferend1` stage 2, `barfit1` (Codex);
  the port's round 5 stage B (Opus).
- **Waiting:** `loftnames1` stage 2 (for `refsay1`'s merge).
- **In `main` and not yet run whole together:** `smalls2`, `approx1`, `savehand1`.
