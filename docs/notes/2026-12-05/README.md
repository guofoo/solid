# Notes of 2026-12-05

The day continues the night of 2026-12-04 without a break; read
`../2026-12-04/README.md` first (its last sections are the state at midnight). The
briefs, reviews and hand-backs of work begun before midnight stay in that folder, and
what comes back after midnight is saved here.

Where things stand at the start of the day: the tag of `v0.34.1` is held by review N
(decision N-108). `main` holds every repair of v0.34.1 and the first stage of `picks`.

## State at 00:21: five of five places, two Codex and three Claude

- **`viewsplit` handed back at 00:20** (Codex; `../2026-12-04/viewsplit-handback.md`):
  "Yes"; `crates/viewport/src/view.rs` from 2,228 lines to 289, ten new files, none
  over 548 lines; its own proof matched 55 items and 85 methods; 34 of 34 demos, 136
  viewport tests, 880 app tests; three pictures the same to the pixel. **In review** by
  a Claude reviewer since 00:21 (`.worktrees/v016`, detached at `0d2f4f91`; scratch
  `reviewV`): a proof of its own that only visibility, `use` and `mod` lines differ.
- Running: `picks` stages 2 and 3 (Codex, resumed 23:38), `holes6` (Codex, since
  23:40), `measure` (Claude, since 22:24), `trim2` (Claude, since 23:26).
- The next free place goes to a Codex worker: the lever's fillet (the ninth session's
  finding 7), then Edges' total length.

## State at 00:30: `trim2` handed back and in review; five of five places, three Codex and two Claude

- **`trim2` handed back at 00:29** (`trim2-handback.md`): "Yes". A touch is a meeting;
  a trim keeps what is still true and ties the new end; the receipt names what went; a
  table of 127 cells (50 fail with "a touch is not a meeting" put back, 72 with "drops
  relations"); the lever 2514.4163 mm2, and 3474.9824 after the designer's change. It
  changed the sketch's solver (a Tangent whose point is tied to both curves) and ran
  the solver comparison on five files only.
- **Review T** (a Codex reviewer, `gpt-6.2-astra`, high; session `01a24553-b4d4-77d2-8dfc-437520c85e39`;
  `.worktrees/reviewB` detached at `84127167`; `review-t-brief.md`), since 00:30: the
  lever on the hidden window, the whole solver comparison, every saved sketch solved on
  `main` and on the branch, the faults put back, one step to the side of the table.
- Running: `picks` (Codex), `holes6` (Codex), `measure` (Claude), the review of
  `viewsplit` (Claude).
- Waiting for a place: `fillet2` (brief written; Codex), Edges' total length, Delete's
  "only" and the failed mark, the status's words.

## State at 01:22: `viewsplit` merged; `measure` handed back and sent on; the kernel is to be repaired (N-109)

- **`viewsplit` merged at 01:22** (`a8acf10d`). Its review
  (`review-v-viewsplit.md`, a Claude reviewer, 00:21 to 00:51): clean, with one note:
  `fn semantics` became the body of a macro so that the seam's guard still finds it in
  `view.rs`; after the merge the guard is to point at `events.rs` and the macro to go
  (waiting for a Codex place: the same session, ten minutes). The architect's check of
  the merged tree, 00:51 to 01:22: every target built, 1,016 tests of the viewport and
  the app passed and none failed, 34 of 34 demos, nothing left running.
- **`measure` handed back at 00:58** (`measure-handback.md`): "Yes"; 105 rows of
  closed forms held; 20 lines of the volumes table move, read by the architect. Sent on
  at 01:00 to the same engineer for three things in the same code (N3's digit, the
  designer's "about 55000", what the measure costs: 84.6 s of CPU on a table of 183).
  **Its review (`review-w-brief.md`, a Codex reviewer) waits for those commits**, so
  that one review reads the code as it will merge; `.worktrees/v018` is kept for it.
- **The owner at 01:17**, on the measure working round the kernel: "how much have you
  done so far? if less than 25% then stop and have the kernel itself fixed". It was
  well past a quarter, so it goes on; and the kernel's faults are to be repaired in the
  kernel (decision N-109; `kernel1-brief.md`), reviewed by the architect (N-085).
- Briefs written and waiting for a place: `delete4-brief.md` (Claude),
  `edges2-brief.md` and `fillet2-brief.md` (Codex).
- Running: `picks` (Codex, since 23:38), `holes6` (Codex, since 23:40), review T of
  `trim2` (Codex, since 00:30), `measure`'s three follow-ups (Claude, since 01:00).

## State at 01:23: `kernel1` started; five of five places, three Codex and two Claude

- **`kernel1`** (a Claude engineer; `.worktrees/v016`, branch `kernel1` cut from
  `main` at `bd1a1be5`; `kernel1-brief.md`; scratch `kernel1`), since 01:23: the
  kernel's four known faults, each first as a smallest case (live or latent; what a
  STEP file carries), then repaired at its cause in commits that touch the kernel
  alone. Its hand-back is read by the architect with the kernel's tests and the table
  of volumes before and after (N-085, not delegated).
- Running beside it: `picks` (Codex), `holes6` (Codex), review T of `trim2` (Codex),
  `measure`'s follow-ups (Claude).
- Next, as places free: review W of `measure` when its follow-ups are back (Codex);
  `delete4` (Claude); the viewport guard's ten minutes, `fillet2`, `edges2` (Codex).

## State at 01:31: review T holds `trim2`; its second round started; five of five places, two Codex and three Claude

- **Review T** (Codex, 00:30 to 01:27; `review-t-trim2.md`, probes in
  `review-t-probes/`, parts and logs in `review-t-work/`): "Hold trim2". Thirteen
  confirmed findings. Of the branch's own making: its change to the sketch's solver
  makes two valid saved parts open as "damaged", moves a volume on open (3141.593 to
  3141.599) and counts 11 freedoms for 10 coordinates; and a relation on a curve's
  extension is taken for a meeting, so a Trim deletes a whole line that meets nothing.
  There before the branch: a cut splits the cutter and drops its length; a later cut
  takes Parallel or a diameter from a surviving piece; a Row's editable definition goes
  unsaid; a Point on that is still true goes; false reasons. What stands: the lever from
  a blank sketch (2514.416, 3474.982 mm2, 34,749.824 mm3), 88 of 89 saved files solved
  the same, all 94 volumes the same, 723 model tests with the solver comparison, 880
  app tests, 34 of 34 demos. The solver comparison could not see the fault: it compares
  two paths of one build.
- **The rulings** (`trim2-round2-brief.md`): a file that `main` opens, the branch opens
  the same, and a saved relation means one thing, fixed by the relation as saved; a
  meeting is a place both curves pass through between their ends; Trim changes only
  the curve that was clicked; the receipt is true and names everything that went.
- **`trim2`'s second round** (the same Claude engineer, the same branch), since 01:31.
  The same reviewer's session (`01a24553-b4d4-77d2-8dfc-437520c85e39`) replays its
  probes on the new head.
- Running beside it: `picks` (Codex), `holes6` (Codex), `measure`'s follow-ups
  (Claude), `kernel1` (Claude). The next places go to Codex workers: review W of
  `measure`, the viewport guard, `fillet2`, `edges2`; then `delete4` (Claude).

## State at 01:45: `picks` stages 2 and 3 handed back and in review; five of five places, one Codex and four Claude

- **`picks` handed back at 01:42** (`picks-handback-2.md`, with
  `picks-expectations.md` and `picks-mutation-cells.md`): "Yes, pending independent
  review". Stages 2 and 3 as one commit (`22d6705a`; head `06ed6451` after merging
  `main`): 94 files, 2,472 lines in and 1,689 out; `visit.rs` from 245 lines to 153;
  the restoring helpers gone. A table of 3,244 cells; with each fault put back 73, 89,
  72 and 313 cells fail. On the hidden window N8 (every route names every removal and
  Cancel keeps all), N7 and the Escape case hold, with the reviews' earlier probes. 34
  of 34 demos, 890 app tests. **It changed the steps of six demos and 83 tests**: Use
  Pick is now pressed before the reference is clicked and again after; Up to Face is
  chosen and then its face clicked; Shift+Delete on a row asks before the whole part
  goes.
- **Review Q** (a Claude reviewer; `.worktrees/reviewA` detached at `06ed6451`;
  `review-q-brief.md`; scratch `reviewQ`), since 01:45: the losses replayed, the faults
  put back, forty cases to the side of the table, every changed expectation, the old
  steps of the six demos tried on the new build.
- Running beside it: `holes6` (Codex, since 23:40), `measure`'s follow-ups (Claude,
  since 01:00), `kernel1` (Claude, since 01:23), `trim2`'s second round (Claude, since
  01:31). **The places lean to Claude for now** because two Codex engineers' branches
  each need a Claude reviewer; every piece of work that waits is for a Codex worker
  (review W of `measure`, the viewport guard, `fillet2`, `edges2`) but `delete4`.

## State at 02:18: `measure`'s follow-ups back; review W started; five of five places, two Codex and three Claude

- **`measure`'s second hand-back at 02:18** (`measure-handback-2.md`), head
  `096ab411`. N3's wrong digit is the kernel's body, not the measure: two parallel
  bores closer than about 3e-5 mm are made one, and the bound now takes their whole
  possible sliver (the window writes 164292.0 and 82146020, both holding the truth).
  The measure's share of the volumes table from 84.6 s of CPU to 15.3 (the cap from
  30.5 s to 0.2: three faces were halved to the depth limit after noise). The
  designer's "about 55000" is not repaired: it is the facets' estimator (badly centred
  where two bores meet, the truth still inside its bound), a known problem for after
  the tag. **The cap's figure moved by 2.1e-4 between the two layers**, toward the
  kernel's: the reviewer's first question is whether the first layer's bound held it.
- **Review W** (a Codex reviewer, `gpt-6.2-astra`, high; session `01a245b6-adc5-7d73-a953-947b40e8e76c`;
  `.worktrees/v018` detached at `096ab411`; `review-w-brief.md`), since 02:18.
- **To `kernel1` at 02:18**, as its fifth fault: the near-coincident bores.
- Running beside it: `holes6` (Codex, since 23:40), `kernel1` (Claude, since 01:23),
  `trim2`'s second round (Claude, since 01:31), review Q of `picks` (Claude, since
  01:45).
- Waiting: the viewport guard, `fillet2`, `edges2` (Codex); `delete4` (Claude).

## State at 02:46: review Q back; `picks` returned to its engineer; five of five places, three Codex and two Claude

- **Review Q** (a Claude reviewer, 01:45 to 02:44; `review-q-picks.md`, scripts in
  `review-q-probes/`): **no loss of work and no wrong part or number** in 94 walks to
  Delete on the hidden window, the tagged losses, N8 by all its routes, N7 and the
  Escape case; the four faults put back fail 98, 90, 54 and 313 cells; 890 app tests,
  34 of 34 demos. Not merged: F1, Select Other from a face's menu ends an open tool
  without a word (on `main` it fed the tool, which is how a hidden edge is reached);
  F2, the order v0.34 taught for Use Pick fails safely with words about deleting. Four
  smaller (F3 to F6), and three routes that are the same on `main` where Delete
  removes what the status did not name (the survivor selected after a Delete; the
  inputs selected after Undo of a Union; a double click).
- **The rulings** (`picks-followup-4.md`): a menu's entries are ways of pointing or
  commands, by one function; a visit that ends other than by Apply says so; a pick
  that needs one thing is done at the click (Use Pick: the row, Use Pick, the face);
  a message is said only where it is true; after a Delete nothing is selected; after
  Undo the status names what is selected; the members private, so that the compiler is
  the guard. F1 came of the architect's own ruling for N7, which did not say what is
  not a command.
- **`picks`, fourth message** (the same Codex session, resumed), since 02:46. The same
  reviewer replays on the new head.
- Running beside it: `holes6` (Codex, since 23:40), review W of `measure` (Codex,
  since 02:18), `kernel1` (Claude, since 01:23), `trim2`'s second round (Claude,
  since 01:31).

## State at 02:55: `holes6` handed back and in review; five of five places, two Codex and three Claude

- **`holes6` handed back at 02:53** (`holes6-handback.md`, logs in `holes6-logs/`),
  head `1307bfba`: "No", for one case (three bores 0.000001 mm apart fail or go
  approximate), which is the kernel's resolution and has its ruling (such a copy is
  not built and is said). The six findings of review N are reported repaired with
  their figures; one function, `HoleRow::place_drill`; a table of 3,639 cells in 863 s
  of CPU; 51 files; six demos' expectations changed; demos 31 of 34 at first, then 34.
- **Review R** (a Claude reviewer; `.worktrees/tester` detached at `1307bfba`;
  `review-r-brief.md`; scratch `reviewR`), since 02:55. The engineer gets its findings
  and the ruling for the residual as one round; then the review N session
  (`01a244dc-d4bd-72d1-981d-ccad015a3349`) replays its own probes on the final head.
- Running beside it: `picks`' fourth message (Codex, since 02:46), review W of
  `measure` (Codex, since 02:18), `kernel1` (Claude, since 01:23), `trim2`'s second
  round (Claude, since 01:31).
- Waiting: the viewport guard, `fillet2`, `edges2` (Codex); `delete4` (Claude).

## Where the version stands at 02:55 (for whoever picks this up)

The tag of `v0.34.1` waits for five branches, each of which has been through its first
review or is in it, and none is merged yet (only `viewsplit` and `picks`' first stage
are on `main` since midnight):

| Branch | What it is | Where it stands |
| --- | --- | --- |
| `picks` | a tool owns its picks; N8, N7 | reviewed: no loss of work; back with its engineer for Select Other and Use Pick's words |
| `holes6` | repeated Holes: N6, N2, N9, N3, N1, N4 | handed back; in review R |
| `measure` | the engine's own measure of an exact body; N3's digit | handed back twice; in review W |
| `trim2` | Trim at a tangent and what it keeps | held by review T; second round with its engineer |
| `kernel1` | the kernel's own faults, in the kernel (N-109) | in work; the architect reads it |

After they merge: a release check alone on the merged tree, a review of the whole by a
Codex reviewer, the tenth by-hand session, the tag and the eighth grade.

## State at 03:20: `kernel1`'s first commit reviewed by the architect and accepted; the engineer on to fault 5

- **`kernel1` handed back at 03:16** (`kernel1-handback.md`): fault 1 (a body placed
  by a scale with a sign in it was made of fitted B-splines) repaired in the kernel,
  commit `54dde74b`, 50 lines; faults 2 to 5 diagnosed. **The architect's review of
  that commit (N-085)** is in the same file: read whole and right by hand; no body the
  app builds takes the new path; the kernel's 131 tests before and after and the 39
  bodies of the volumes table the same. Accepted. **Not merged yet**: it merges with the
  architect's check of the merged tree when a place is free for it (the branch is at
  `1a534f7c`, `main` merged).
- **The reading of the diagnosis**: fault 1 was the one plain bug, and latent; faults 2
  and 3 are the kernel at its stated tolerance of 1e-5 mm (my brief's 1e-6 for "a wrong
  part in a file" was too strict), and what they cost is the volume, which the
  engine's measure corrects; fault 5 is real and live (a cut within 1.5e-4 mm of an
  existing face is dropped without a word).
- **`kernel1`, second message** (the same Claude engineer, the same branch), since
  03:20: fault 5 to its line, repaired by the tolerance itself if every body still
  builds as recorded, and otherwise refused in words; an estimate for fault 3.
- Running beside it: `picks`' fourth message (Codex, since 02:46), review W of
  `measure` (Codex, since 02:18), `trim2`'s second round (Claude, since 01:31),
  review R of `holes6` (Claude, since 02:55). Five of five, two Codex and three Claude.

## State at 03:41: review W holds `measure`; decision N-110; `fillet2` started

- **Review W of `measure` (Codex, 02:18 to 03:33): Hold** (`review-w-measure.md`, with
  208 documents, references and logs in `review-w-work/`). A ball with a drill through
  it reads "volume 0 mm3, Mass 0 g" on the branch (the architect looked at the picture:
  `review-w-work/ball-trim-pole.png`) and 7147.2 on `main`; a frustum's centre 100 mm
  outside it; crossed bores 1e-5 off axis lose a hundredth `main` has right; 22 of 184
  raw bounds and 11 written ones miss. Nothing lost: five save and reopen checks the
  same. Its findings 5 to 7 are the kernel's fault 5 (on `main` too), 8 a sentence on
  `main`, 9 the facets' estimator.
- **Decision N-110** and `measure-round2-brief.md`: the new measure only refines the
  kernel's figure (checked by the divergence theorem, and inside the kernel's interval,
  or the window writes exactly what `main` writes); the review's documents become the
  table; one more round, then shelved if a digit is wrong that `main` has right; and
  neither `measure` nor `kernel1`'s second round holds the tag of v0.34.1.
  **Not yet sent**: the measure's engineer (Claude `a8c16ad8c87e119dc`, worktree
  `v019`) waits for a place.
- **`fillet2` started at 03:38** (Codex, gpt-6.2-astra, worktree `audit`, branch
  `fillet2` from `main`; the brief is `fillet2-brief.md`): the lever's fillet that
  fails after a change of size, a fault on `main`.
- **`trim2`'s second round is still running**: the "completed" of 03:3x was the
  engineer waiting on its own tests; the branch is at `2551aba9` or later.
- Five of five: Codex `picks` (fourth message, since 02:46) and `fillet2`; Claude
  review R of `holes6` (since 02:55), `kernel1` on fault 5 (since 03:20), `trim2`
  (since 01:31).
- **Waiting for a place, in this order**: what a hand-back needs next (review R's
  findings to the `holes6` engineer; the replays of `picks` and `trim2`); the
  architect's check of the merged tree for `kernel1` at `1a534f7c`; `measure`'s
  second round; then `edges2`, `delete4`, the viewport's guard.

## State at 03:51: review R holds `holes6` on one regression; its findings sent back

- **Review R of `holes6` (Claude, 02:55 to 03:48): not clean, held by R0**
  (`review-r-holes6.md`, probes and 119 parts in `review-r-work/`). A counterbore or
  countersink seeded on a ROUND face loses every copy on the branch, with false words
  ("over a lower face or an opening"), where `main` builds them all (a shaft with four
  counterbores: by hand 27698.200, `main` "about 27700", the branch one of four cut).
  Otherwise right against hand figures: the six replays of review N, 39 of 43 parts to
  the side, six STEP round trips, seven reopen-and-save checks, 34 of 34 demos, no
  loss of work. R1 to R5 are words and the test record (the table stops at its first
  failing sub-table; two demos check fewer words).
- **The rulings** (`holes6-followup-1.md`): a copy's seat is judged against the seed's
  own seat, not against a plane (built where the copy meets the part as the seed does;
  left out, in words that are true, where it does not); a copy closer to another drill
  of its row than the kernel keeps apart is left out and said, the rest built exact,
  one named constant; the table reports every failing cell and takes in the two faults
  that escaped it; the demos check the words that are said.
- **Sent to the same Codex engineer at 03:51** (session
  `01a24525-42ef-7441-9e49-3397d7c7863f`, gpt-6.2-astra, worktree `v017`). After it:
  the same reviewer replays (Claude `af6e217dc32e0a596`, worktree `tester`), then
  review N's probes on the final head.
- Five of five: Codex `picks` (since 02:46), `fillet2` (since 03:38), `holes6`
  (since 03:51); Claude `kernel1` on fault 5 (since 03:20), `trim2` (since 01:31).
  Waiting for a place: `kernel1`'s merged-tree check at `1a534f7c`; `measure`'s
  second round (brief written, not sent).

## State at 03:53: `trim2`'s second round handed back; `measure`'s second round started

- **`trim2` handed back "Yes" at 03:51**, head `2551aba9` (`trim2-handback-2.md`, with
  the architect's reading): the solver's equations are `main`'s again; what Trim needs
  is a new saved kind under file version 43; 537 real files and 288 authored sketches
  compared with a build of `main`. Its replay by reviewer T is briefed
  (`review-t-replay-brief.md`; the prompt is in the scratch folder at
  `codex/reviewT/replay.txt`; a frozen copy of `main`'s build is in `main-bin/`) and
  **waits for a place** (Codex session `01a24553-b4d4-77d2-8dfc-437520c85e39`,
  worktree `reviewB`).
- **`measure`'s second round started at 03:52** (the same Claude engineer,
  `a8c16ad8c87e119dc`, worktree `v019`, from `measure-round2-brief.md`). It took the
  free place before `trim2`'s replay so that the five stay about half and half
  (N-106): the tag's long pole is `holes6` (a round and two replays), and `trim2`'s
  replay and `picks`' fit inside it.
- Five of five: Codex `picks` (since 02:46), `fillet2` (03:38), `holes6` (03:50);
  Claude `kernel1` on fault 5 (03:20), `measure` (03:52).
- Waiting for a place, in order: `trim2`'s replay (Codex); `picks`' replay when it
  hands back (Claude reviewer `a0c86893042737f2e`, worktree `reviewA`); the
  architect's merged-tree check of `kernel1` at `1a534f7c`; `edges2`, `delete4`, the
  viewport's guard.

## State at 04:19: `picks` handed back; a test on `main` broken by the notes and repaired; `picks` in replay

- **`picks` handed back at 04:16** (`picks-handback-3.md`), head `440c47eb`: F1 to F6
  and the three routes repaired, 5,552 table cells, 34 of 34 demos, the app's 903
  tests. It said "No" for one failing model test, **which was the architect's doing**:
  nine of review R's files saved at 03:51 under `.solid` are not documents, and
  `every_tracked_part_round_trips` walks every tracked `.solid`. Renamed on `main`
  at 04:18, the test run there and passing. `main`'s model tests failed from 03:51
  to 04:18 for that only.
- **`picks`' replay started at 04:19**: reviewer Q (Claude `a0c86893042737f2e`, worktree
  `reviewA` at `440c47eb`), from `review-q-replay-brief.md`.
- Five of five: Codex `fillet2` (03:38), `holes6` (03:50); Claude `kernel1` on fault 5
  (03:20; waiting on its own tests at 04:10), `measure` (03:52), `picks`' replay (04:19).
- Waiting for a place, in order: `trim2`'s replay (Codex; prompt ready); the
  architect's merged-tree check of `kernel1`; `edges2`, `delete4`, the viewport's
  guard.

## State at 07:34: `picks` merged; `trim2` and `holes6` held by their replays and back with their engineers; `measure` shelved; `kernel1`'s second round accepted

- **`picks` merged at 07:34** (`bb7fa6e8`), after reviewer Q's replay came back Clean
  at 05:15 (`review-q-replay.md`; three low findings of words, R1 and R2 now in the
  changelog's known problems, all three for the words piece). The merged-tree check
  ran from 05:20 to 07:34 under a load of 35 to 50: every target built; 2,061 tests
  passed, 0 failed, 8 ignored (the app's, the model's, the engine's); 34 of 34
  demos; 39 of 39 volumes as recorded.
- **`kernel1`'s second round** handed back at 05:26, head `072e72d9`
  (`kernel1-handback-2.md`): the kernel's commit `ea8f9d83` read by the architect
  under N-085 and **accepted**; fault 5 closed at what it reached, no third round
  (**N-111**). Its merge and merged-tree check are the architect's next.
- **`fillet2`** handed back at 05:20, head `0c2cf9c6` (`fillet2-handback.md`): the
  words are true and the picks follow a change of size; the fillet itself still fails
  at boss radius 18, in the kernel (`calculate_corner_edges`). In review U since 05:29
  (Claude `a0890269eb4a6412d`, worktree `reviewA`, `review-u-brief.md`). The
  kernel's part becomes `kernel2` after it merges.
- **`trim2`'s replay: "Hold merge"** (the Codex reviewer, 05:26 to 06:52;
  `review-t-replay.md`, evidence in `review-t-replay-work/`). Ruling A is met (537
  files and 54 of the reviewer's own open as on `main`, to the byte). Three faults of
  the second round's own making: a Tangent at a point stays in name across a 4 mm gap
  after one of its Point on relations is deleted; a later Trim deletes a Tangent whose
  contact survives; a line that lies along a line that goes is given its Horizontal.
  **Third round started at 06:56** with the same Claude engineer
  (`a535df2f9f5780dd8`, `.worktrees/fixhist`) from `trim2-round3-brief.md` (rulings F
  to K; **N-112**). Its hand-back comes by a message to the main session. A replay that
  is not clean sends Trim to a fresh engineer (N-103).
- **`holes6`'s replay** (reviewer R, 05:35 to 07:05; `review-r-replay.md`, evidence in
  `review-r-replay-work/`): no loss of work, no part or number wrong that `main` has
  right; R0 gone; 52 of 52 close-bore cells right where `main` has six wrong and said
  as exact. Held by three sentences that are not true (F1 to F3), one sentence without
  its ending (F4) and a test that checks less (F5). **Back with its Codex engineer at
  07:07** (session `01a24525-42ef-7441-9e49-3397d7c7863f`, `.worktrees/v017`,
  `holes6-followup-2.md`), together with the merge of `main` now that it holds
  `picks`. Reviewer R (Claude `af6e217dc32e0a596`, worktree `tester`) then reads what
  changed.
- **`measure` is shelved** (**N-114**; `measure-shelved.md`, `review-w-replay.md`): the
  replay (05:53 to 07:28) says "Shelve" on N-110's condition (fewer digits where
  `main` is right; two masses at a rounding tie). The branch stays at `a3951c3a`,
  unmerged. What `main` has wrong on its own, and where each goes, is in the note.
- **Two faults of the tests themselves, from the replays**, both on `main`:
  `exact_profiles` takes a first answer that times out on a busy machine, and a demo
  fails when `quit` returns 2 after a clean exit. One brief, `finalexact-brief.md`
  (**N-113**), with the viewport guard's ten minutes; waiting for a place.
- Places at 07:34, four of five: Codex `holes6`'s follow-up (07:07); Claude review U
  (05:29), `trim2`'s third round (06:56); the architect's merged-tree check (the next
  is `kernel1`'s).
- Waiting for a place, in order: `cpaxis` (Codex; `cpaxis-brief.md`), `edges2`
  (Codex), `finalexact` (Codex), `delete4` (Claude), `kernel2` (after `fillet2`
  merges), the words piece (brief not written), the engine's followers of `kernel1`.
- Free worktrees: `v015` (`picks`, merged), `v018`, `v019` (`measure`, shelved).
  `reviewB` is kept for the replay of `trim2`'s third round, `tester` for reviewer R.

## State at 08:58: `kernel1` merged; `holes6` back a third time; `fillet2` held by review U; `cpaxis` handed back and in review; `kernel2` started

- **`kernel1` merged at 08:59** (`bcf42d04`). The merged-tree check, 07:38 to 08:58:
  the kernel's own tests 2,589 passed (the same names as before the repair, run from a
  copy of the merged tree's `vendor/csg_brep`); every target built; the facade's, the
  engine's, the model's and the app's tests 2,088 passed, 0 failed, 12 ignored
  (`kernel_close_faces` 2 passed and 1 ignored, `kernel_faults` 2 passed and 3
  ignored); 34 of 34 demos; 39 of 39 volumes as recorded. The changelog conflicted
  with `picks`: both pieces kept, one list of known problems.
- **`holes6`**: handed back at 07:56 (`holes6-handback-3.md`, head `d809f865`: F1 to
  F5 answered, `main` with `picks` merged in). Reviewer R's read of what changed
  (`review-r-replay2.md`, 07:57 to 08:47): F1 to F5 repaired, every length the body's,
  the merge keeps both sides, no loss of work, no wrong part or number; **held by two
  older faults found on the window**: Circular Pattern pressed just after a failed
  Hole row is selected makes nothing 2 times of 3 (`main` 3 of 3 made) and does not
  say so; and the settled status says the row's left-out copy twice. **Back with its
  Codex engineer at 08:48** (`holes6-followup-3.md`): the cause first; a command's
  outcome does not depend on when it is pressed; a status says a thing once. This
  costs no wall time: the architect's one merged-tree check was busy until 08:58.
- **`fillet2`: review U says "Not clean"** (`review-u-fillet2.md`, evidence in
  `review-u-work/`; 05:29 to 07:38): no loss of work, no wrong volume; a refusal still
  gives a length measured on the display's triangles one step from the designer's
  case (the same on `main`), and a lever saved by the branch opens on `main`'s build
  with two picks "gone". The second round is briefed (`fillet2-round2-brief.md`: a
  figure in a refusal is the exact body's or is not given; a file this build saves is
  read by the last build as its own; a pick follows through every order of the edits)
  and **waits for a place** (Codex session `01a24600-d61c-78e2-8433-91aa5a1d7a6a`,
  `.worktrees/audit`).
- **`kernel2` started at 07:40** (the kernel engineer of `kernel1`, Claude
  `a4a3576ad5b68df63`, `.worktrees/v016`, branch `kernel2` cut from `072e72d9`;
  `kernel2-brief.md`): the lever's fillet, which fails in the kernel at a boss radius
  of 17.125 and above (17.09 builds; the reviewer's smallest case is in the scratch
  folder under `reviewU/kernel/`, copies in `review-u-work/kernel/`). Two commits by
  08:18 (the correction owed to `kernel_close_faces.rs`; the facade's sentence).
- **`cpaxis` handed back "Yes" at 08:55** (`cpaxis-handback.md`, head `e26b9aa9`): the
  bushing waits for its axis and builds 42229.916 against 42229.9156 by hand; 180
  cells, 112 fail with the default about Y put back. **An error of the brief's**: it
  refused a straight edge as an axis, which `main` takes; corrected in the second
  round. **In review X since 08:57** (reviewer Q, Claude `a0c86893042737f2e`,
  `.worktrees/reviewA`, `review-x-brief.md`).
- **`trim2`'s third round**: commits for F to K by 07:25, `main` merged in at 08:27,
  its final runs going. Its hand-back comes by a message to the main session; the
  Codex reviewer then replays (`.worktrees/reviewB`).
- Places at 08:58, four of five: Codex `holes6` (08:48); Claude `trim2` (06:56),
  `kernel2` (07:40), review X (08:57). The architect's merged-tree check is free:
  nothing is ready to merge.
- Waiting for a place, in order: `fillet2`'s second round (Codex), `edges2` (Codex),
  `finalexact` (Codex), `delete4` (Claude), the words piece (not briefed), the
  engine's followers of `kernel1` (not briefed: `holes6`'s constant and the steers in
  `crates/engine/src/exact/recipe.rs`, after `holes6` has merged).
- Put to the next by-hand session, not ruled: a Linear Pattern still chooses its
  direction without asking (three copies along Y on the designer's bushing).

## State at 10:39: review X of `cpaxis` Clean; `holes6` held a third time by its reviewer; both back with their engineers

- **`cpaxis`: review X says "Clean"** (reviewer Q, 08:57 to 10:36; `review-x-cpaxis.md`,
  probes in `review-x-probes/`): no loss of work, no wrong part or number, no pattern
  about an axis nobody gave; seven low findings. It does not merge yet: the brief's
  error on straight edges is corrected first, and `holes6` merges before it (both
  change `app/src/patterns.rs`). **Second round started at 10:39** with its Codex
  engineer (session `01a246d8-4cf7-7751-ac61-bb8794951ee3`, `.worktrees/v018`,
  `cpaxis-round2-brief.md`): a straight edge gives its own line as the axis, as on
  `main`; an axis through the seed itself is refused at the click; the waiting stage
  is in the tables by construction; then the merge of `main`.
- **`holes6`: the third read says "Not clean"** (reviewer R, 09:46 to 10:36;
  `review-r-replay3.md`; the hand-back it read is `holes6-handback-4.md`): the three
  repaired commands hold (60 of 60 presses, volumes on their hand figures), but
  Chamfer on the failed row's part is made 3 times of 6 when pressed at once (`main`
  5 of 5), and after a pattern of a pattern the status ends on its source's words
  (new with the last repair). **Back with its Codex engineer at 10:39**
  (`holes6-followup-4.md`): a part's body is one thing, whoever asks and whenever,
  decided in one place below the commands and held by a timing table over every tool
  the visit's tables walk; the settled status after a command is the receipt of the
  row it made. This is the second round on this class; a third goes to a fresh
  engineer (N-103).
- Still out: `trim2`'s third round (it merged `main` again at 09:56 and is on its
  runs; hand-back by a message); `kernel2` (two kernel commits by 09:24); `fillet2`'s
  second round (Codex, since 08:59).
- Places at 10:39, five of five: Codex `fillet2` (08:59), `holes6` (10:39), `cpaxis`
  (10:39); Claude `trim2` (06:56), `kernel2` (07:40). Nothing is ready to merge, so the
  architect's merged-tree check holds no place.
- Waiting for a place, in order: `trim2`'s replay (Codex, when it hands back),
  reviewer R's fourth read of `holes6`, reviewer Q's read of `cpaxis`' second round,
  review of `fillet2`'s second round (reviewer U), `edges2`, `finalexact` (Codex),
  `delete4` (Claude), the words piece and the engine's followers of `kernel1` (not
  briefed).

## State at 11:28: `trim2` handed back and in its second replay; `kernel2` read by the architect and back for one finding

- **`trim2`'s third round handed back "Yes" at 11:27** (`trim2-handback-3.md`, head
  `64ba9e22`): F (one place every sketch edit passes; 226 cells, all fail with it
  out), G (one function `fate` with no catch-all; 117 cells), H (a relation moves only
  if the solver already counts it true; 44 moves), I, J, K; ruling A's 537 files and
  288 cells the same as on `main`; model 740, engine 442, app 905, 39 volumes, 34
  demos. **In its second replay since 11:28** with Codex reviewer T (session
  `01a24553-b4d4-77d2-8dfc-437520c85e39`, `.worktrees/reviewB` at `64ba9e22`,
  `review-t-replay2-brief.md`; a frozen build of `main` at `bcf42d04` to compare
  with is in the scratchpad under `main-bin-bcf42d04/`). A fault of the class that
  held it twice sends the work to a fresh engineer.
- **`kernel2` handed back "Yes" at 10:57** (`kernel2-handback.md`, head `c01d64a7`).
  **The architect's review (N-085): repairs A and B accepted as they stand**; the
  merge is held for one finding in the facade (`narrowest_face_beside` measures a
  width against a polyline of the neighbouring edge and prints it to the micrometre:
  suspected by reading, not run). Back with its engineer at 10:58 for the facade's
  commit, with three facts asked: the designer's own files on the window; a sweep of
  the boss's offset by decades, along and across the web, against what the sketch
  solver can leave (0.000001 mm); and why the engine reads the lever at 16.5 0.0054
  low. The kernel's own tests and the volumes on the merged tree are the architect's,
  with the merge.
- Decisions N-115 (a Circular Pattern never guesses its axis; a straight edge gives
  its line) and N-116 (a part has one body whoever asks; a status is the receipt of
  the row its command made) are recorded.
- Places at 11:28, five of five: Codex `fillet2` (08:59), `holes6` (10:39), `cpaxis`
  (10:39), reviewer T on `trim2` (11:28); Claude `kernel2`'s facade commit (10:58).
  Four Codex to one Claude for now: the three branches in work are Codex engineers'
  and their re-reads go to Claude reviewers as they come back.
- Waiting for a place, in order: the architect's merged-tree check of `kernel2`;
  reviewer R's fourth read of `holes6`; reviewer Q's read of `cpaxis`' second round;
  reviewer U's read of `fillet2`'s second round; `delete4` (Claude); `edges2`,
  `finalexact` (Codex); the words piece (not briefed; it now also holds review X's
  F2 and F4 and the Fillet's two forms of a length from reviewer R's third read); the
  engine's followers of `kernel1` (not briefed).

## State at 12:15: Codex out at 12:09; `trim2` held a third time and with a fresh engineer; `kernel2`'s merge staged and in its check

- **Codex hit its usage limit at 12:09** ("try again at Dec 9th, 2026 11:27 PM"). The
  four Codex workers stopped together: the engineers of `fillet2` (head `1246fd28`),
  `holes6` (`8bcd35f9`) and `cpaxis` (`06c5402a`), each in its final runs, and
  reviewer T, whose report was written but for its runs. Every worktree clean, the
  work committed, no hand-back. Their sessions can be resumed when the limit lifts:
  `fillet2` `01a24600-d61c-78e2-8433-91aa5a1d7a6a`, `holes6`
  `01a24525-42ef-7441-9e49-3397d7c7863f`, `cpaxis`
  `01a246d8-4cf7-7751-ac61-bb8794951ee3`, reviewer T
  `01a24553-b4d4-77d2-8dfc-437520c85e39`. Until the owner says credits are there,
  every place is a Claude engineer (decision N-118, to be recorded with N-117 after
  the merge commit; drafts in the scratchpad under `drafts/`).
- **`trim2`: reviewer T's second replay says "Hold merge"** (`review-t-replay2.md`,
  11:28 to 12:08; probes, logs and twelve parts in `review-t-replay2-work/`; its
  section of runs is empty, the limit having come first): Replace Reference saves a
  Tangent across 2 mm of air; a Trim hands a directed 60 degree dimension to a line
  drawn the other way and an untouched extrusion goes from 125 to 1130.455 mm3; a
  click on a free point trims the line under it and a whole-line trim welds three
  untouched ends (both on `main` too); a Tangent loses its point though it is held; a
  distance of 0 is not known as a hold; Delete pressed while Trim is armed. The eight
  earlier findings are gone and 78 of 78 documents match the frozen `main`. **To a
  fresh Claude engineer at 12:15** (`a302d57f0d12bcbd3`, `.worktrees/fixhist`, the same
  branch; `trim2-round4-brief.md`): a Tangent at a point holds its own point, so the
  hook goes; Trim moves no relation onto a curve it did not cut and joins nothing it
  did not cut; the thing under the pointer is the thing clicked; Trim in the exit
  tables. Its last round for v0.34.1.
- **`kernel2`**: the facade's commit came back at 11:42 (`kernel2-handback-2.md`,
  head `93abbb51`; the architect's finding was real: 2.999 and 2.993 for a face 3 mm
  wide; now the exact curves' figure). Read and accepted. **The merge is staged in
  the main checkout** and its check runs since 11:44: the kernel's own tests 2,589
  passed, the same names as before; every target built; the suite, the demos and the
  volumes to come. Notes written meanwhile are uncommitted until the merge commit.
- **The engineer's sweep and what follows from it** (`kernel2-work/sweep.txt`): the
  lever's fillet is refused with the boss 1e-10 to 1e-6 mm off the web end's centre,
  and the sketch solver stops within 1e-6. **`exact1`, a read-only diagnosis, started
  at 12:13** (Claude `aab6fa6ab45807002`, `.worktrees/v015` at `93abbb51`,
  `exact1-brief.md`).
- **`holes6` and `cpaxis` are being read at their stopped heads** since 12:12 by the
  reviewers who know them: reviewer R (`review-r-replay4-brief.md`, `.worktrees/tester`
  at `8bcd35f9`) and reviewer Q (`review-x2-brief.md`, `.worktrees/reviewA` at
  `06c5402a`). Each first says what was done, there being no hand-back.
- **`fillet2`** waits at `1246fd28`: its last commit records a failure its final suite
  found. After `kernel2` is on `main` a Claude engineer who wrote none of it finishes
  the second round from `fillet2-round2-brief.md`: the radii the kernel now builds,
  and the facade's one measure of a face's width in place of its own.
- Places at 12:15, five of five, all Claude: the architect's check of `kernel2`;
  reviewer R on `holes6`; reviewer Q on `cpaxis`; `exact1`; the fresh engineer on
  `trim2`.
- Waiting for a place, in order: `fillet2`'s takeover; the repairs the two reviews
  ask for; the replay of `trim2`'s fourth round; `delete4`, `edges2`, `finalexact`;
  the words piece; the engine's followers of `kernel1`.

## State at 13:22: `kernel2` merged; `holes6` held by one wrong count and taken over; the sketch's exactness diagnosed and ruled (N-119); `fillet2` taken over

- **`kernel2` is on `main`: `b9f1f85e`**, after the merged-tree check (11:44 to
  13:21): the kernel's own tests 2,589 passed with the same names; every target
  built; 2,093 tests passed, 0 failed, 13 ignored; demos 34 passed, 0 did not, nothing
  left running; volumes 39 bodies compared, 0 not compared, all as recorded.
- **Decisions N-117, N-118 and N-119 are recorded** (`docs/DECISIONS.md`): `kernel2`
  accepted and what a sketch owes the kernel; Codex out and Trim's fourth round;
  the remedy for the sketch's exactness.
- **`holes6`, reviewer R's fourth read (`review-r-replay4.md`, probes and 85 parts in
  `review-r-replay4-work/`, the parts ending `.solid-holes6`): not clean, one wrong
  number.** The one place holds (Chamfer 18 of 18; the repeats on their hand figures;
  69 of 153 cells fail with it out). A Mirror of a Linear Pattern of the review part
  leaves out a drill that cuts 7.51 mm3 and says it removes nothing: 9 of 12 and about
  62690 where the hand figure is 10 of 12 and 62682.31; older than the round. Three
  small things with it (the receipt check skips saved documents; "Saved" overwritten
  by a notice; a full stop). **To a Claude engineer who wrote none of it at 13:04**
  (`a4704c2168d6ec189`, `.worktrees/v017`, `holes6-takeover-brief.md`): whether a copy
  removes material is asked once, of the stock as it stands, held by a table of real
  parts against hand figures.
- **`exact1` came back at 13:08** (`exact1-report.md`, `exact1-probes/`). The 8e-11 is
  two fixed holds 8.33e-11 mm apart, both said to be the boss's centre (the origin,
  and the web edge's centre as the kernel worked it from three points of an arc whose
  ends differ by 1.4e-10 in radius); the 5.4e-3 mm3 at radius 16.5 is that offset
  through the kernel's fillet. 285 sketches in 89 files: 189 exact, none 1e-6 off or
  more; 321 of 1,865 equalities stored as two numbers. **Ruled (N-119) and in work
  since 13:12** by the same engineer, now writing (`aab6fa6ab45807002`, branch
  `exact2` in `.worktrees/v015`, `exact2-brief.md`): one unknown for what relations
  make one; two fixed things within tolerance are one place and the sketch's own
  fixed point wins; a solve ends at the floor; one pose. It moves 42 tracked files
  (each number by less than 1e-6 mm), 7 of 39 volume lines in the sixth decimal and
  the pillows' sharp edges from 76 to 74. In v0.34.1 only if its review is clean by
  the time the other repairs have merged.
- **`fillet2` taken over at 13:22** by a Claude engineer who wrote none of it
  (`a5f1a3498ab2835c4`, `.worktrees/audit`, `fillet2-takeover-brief.md`): first what
  the second round did against rulings A to E; then `main` with `kernel2`, the radii
  that now build, the facade's one measure of a face's width, the lever's volumes to
  0.01 mm3 until `exact2`, and the failing round trip that the last commit wrote
  down as a known problem.
- `trim2`'s fresh engineer (`a302d57f0d12bcbd3`) and reviewer Q's second read of
  `cpaxis` (`a0c86893042737f2e`) are still at work.
- Places at 13:22, five of five, all Claude: reviewer Q on `cpaxis`; `trim2`; `holes6`;
  `exact2`; `fillet2`.
- Waiting for a place, in order: reviewer R's read of `holes6`'s repair; reviewer U's
  read of `fillet2`; the repairs of `cpaxis` after `holes6` merges; the replay of
  `trim2`'s fourth round by a reviewer who wrote none of it; the review of `exact2`;
  `delete4`, `edges2`, `finalexact`; the words piece; the engine's followers of
  `kernel1`.

## State at 15:14: `cpaxis` merged; `fillet2` handed back "Yes" and is in its replay; `holes6` takes `cpaxis` in

- **`cpaxis` is on `main`: `c84ea8e3`** (decision N-120: it merges first, having been
  reviewed Clean at its stopped head, `review-x2-cpaxis.md`). The merged-tree check
  (13:35 to 15:14): every target built; 2,101 tests passed, 0 failed, 13 ignored;
  demos 34 passed, 0 did not, nothing left running; volumes 39 bodies compared, 0 not
  compared, all as recorded. A frozen build of that tree for reviewers is in the
  scratchpad under `main-bin-c84ea8e3/` (and `main-bin-b9f1f85e/` is `main` with
  `kernel2` alone).
- **`holes6`'s engineer was told at 13:40** that the six files where `cpaxis` meets
  `holes6` are its to resolve at its `git merge main` (the engine's `bindings`,
  `display`, `repeat`; the app's `patterns` and its tests; the changelog), with both
  sides' tables kept, and an hour added. Still at work.
- **`fillet2`'s takeover handed back at 14:41: "Can this be merged: Yes"**, head
  `19eaec7f` (`fillet2-handback-2.md`, with its notes on what the stopped round had
  done). Rulings A and B done and each fails its table when taken out; the kernel's
  repair in (eleven levers build); the engine's figure is the facade's measure; the
  lever's volumes held to 0.01 mm3 (worst 6.7e-3 at radius 17.03) until `exact2`; the
  failure the stopped round wrote down as a known problem was a watcher of old picks
  riding in the plain recipe, repaired. **Reviewer U replays it since 14:42**
  (`a0890269eb4a6412d`, `.worktrees/reviewA` at `19eaec7f`, `review-u-replay-brief.md`).
- File versions, for whoever merges second: `fillet2` writes version 44 only for a
  file holding a split-junction name and does not read 43; `trim2` writes 43 for a
  Tangent at a point. After both, the writer gives the least version whose reader
  understands everything in the file, and the reader takes both.
- `trim2`'s fresh engineer (`a302d57f0d12bcbd3`) and `exact2` (`aab6fa6ab45807002`)
  are still at work.
- Places at 15:14, four of five, all Claude: `trim2`; `holes6`; `exact2`; reviewer U on
  `fillet2`. The fifth is kept for the next merged-tree check or review to come due.
- **`delete4` started at 15:15** in the fifth place (Claude `a158272749f52f249`,
  `.worktrees/v018` on a new branch `delete4` from `main`; `delete4-brief.md`, its
  worktree set and its note on neighbouring work brought up to date). It does not hold
  the tag of v0.34.1: what is not reviewed clean when `holes6` and `fillet2` have
  merged goes to the next point release.

## State at 15:20: `trim2`'s fourth round handed back "Yes" and is with a reviewer who wrote none of it

- **`trim2`, the fresh engineer's hand-back at 15:18: "Can this be merged: Yes"**, head
  `2511f9cd` (`trim2-handback-4.md`, with the architect's reading). A Tangent at a
  point gives its own point-on equations (30 pairings regular; 447 cells, 420 saved
  true and 27 refused with the old bytes); the hook, the conversion and the reader's
  repair pass are gone; Trim hands nothing on and welds nothing (the invariant over
  611 trims); the point under the pointer is the thing clicked; Trim and Tangent in a
  generated exit table of 240 cells; the last review's seven findings each answered;
  537 files and 288 cells as `main` opens them; the lever's four figures asserted.
  Left: 86 exit cells of other tools, not repaired, to be confirmed as `main`'s own.
- **Review Y started at 15:20** (a new Claude reviewer, `a1200f5a02a499d6f`,
  `.worktrees/reviewB` at `2511f9cd`, `review-y-brief.md`, scratch `reviewY`): the
  seven findings, files against `main`, every route to a Tangent across a gap, whether
  each refusal is honest, the relations before and after a trim by id. Its verdict
  decides whether Trim's repair is in v0.34.1 (N-118).
- `trim2` merges into `main` without conflict today; it meets `exact2` in
  `crates/engine/src/sketch/solver.rs`, which is `exact2`'s to resolve.
- Places at 15:20, five of five, all Claude: `holes6`; `exact2`; reviewer U on
  `fillet2`; `delete4`; reviewer Y on `trim2`.

## State at 16:38: `fillet2` reviewed Clean and in its merge check; Trim's repair leaves v0.34.1 (N-121); the STEP read-back in diagnosis

- **`fillet2`: reviewer U's replay is Clean** at `19eaec7f` (`review-u-replay.md`,
  probes and parts in `review-u-replay-work/`). Every figure in a refusal is the
  body's; R1 to R4 at boss 18 on their hand figures; the repairs taken out fail (A 56
  of 168 cells, B 32 of 48, C 10 of 96, the recipe 34 of 34 cells). **The merge is
  staged in the main checkout and its check runs since 16:00** (the scratchpad's
  `merge-check-fillet2.out`; commit only if every target built, no test failed, 34
  demos and 39 volumes). One new fault that does not hold it: a refusal ends with the
  kernel's raw status ("(Fillet Corner Error: Corner Edge Computation Failure)"):
  `fillet2-followup-brief.md`, for its engineer (`a5f1a3498ab2835c4`) when a place is
  free, to merge with the next batch. Two that `main` has too: the small boss drops
  out when the large boss is resized to 17.125 ("Extrude 1 edge (Arc 2 / top) is
  gone", not traced); and the next item.
- **A STEP file that may not read back** (review U's finding 7, suspected): the
  enclosure's export read back at 77,973.774 mm3 against 78,875.077. The changelog
  says each exported solid is read back first. **Diagnosis `stepback` started at
  16:40** (Claude `a93caaf24de44c56e`, read-only, `.worktrees/v016` detached at
  `main`, `stepback-brief.md`). To be known before the tag.
- **`trim2`: review Y holds it** (`review-y-trim2.md`, `review-y-work/`; 15:20 to
  16:37). The seven old findings gone; 517 of 517 documents as `main` opens them. Two
  of the class, both the branch's own: a Trim of an unrelated line rewrites a Tangent
  at a point the person made elsewhere as a plain Tangent and says every relation
  stays; a Trim where three lines cross ties the new end to all three (16 freedoms to
  13). **Decision N-121: Trim's repair is not in v0.34.1**, as N-118 said before the
  round; the branch waits at `2511f9cd` for the next batch (the same engineer,
  `a302d57f0d12bcbd3`; file version 45; it takes `exact2`'s side in then).
- Still at work: `holes6`'s takeover (`a4704c2168d6ec189`, with `cpaxis` to take in),
  `exact2` (`aab6fa6ab45807002`), `delete4` (`a158272749f52f249`).
- Places at 16:38, five of five, all Claude: the architect's check of `fillet2`;
  `holes6`; `exact2`; `delete4`; `stepback`.
- The tag of v0.34.1 now waits for: `fillet2`'s merge and its follow-up; `holes6`
  (hand-back, reviewer R's read, merge); what `stepback` finds; then the release
  check alone, a whole-tree review and the tenth by-hand session. `exact2` and
  `delete4` are in it only if reviewed clean by then.
- **`stepback` came back at 16:59: the 901 mm3 is the reviewer's probe**, not the
  writer or the reader (`stepback-report.md`, `stepback-probes/`): the probe built the
  last row of the tree, a Cut put in mid-history, where the enclosure's body is its
  Chamfer; an independent reading of the file gives 77,973.774293, 73 faces, every
  area equal. All 22 files (23 solids) of the gate, the samples and the exchange
  samples read back at the digits the window writes (the largest gap 0.000129 mm3).
  **It does not hold the tag.** For the next batch: no test sends every gate part
  through export and read-back, and the export's read-back check compares no volume
  (`StepFile::add`, `crates/engine/src/exact/step.rs`); a lever whose Fillet had
  failed exports nothing and the message blames the Fillet where the read-back of the
  part without it failed; and the reader cannot triangulate a flat ring face whose
  coordinates carry about 1e-9 mm of noise (a kernel or importer fault, N-109).
- **`fillet2`'s follow-up sent at 16:59** to its engineer (`fillet2-followup-brief.md`).
- Places at 16:59, five of five: the architect's check of `fillet2`; `holes6`;
  `exact2`; `delete4`; `fillet2`'s follow-up.

## State at 17:25: `fillet2` merged; `exact2` handed back "Yes" and is with review Z; the notes are not rewritten (N-122)

- **`fillet2` is on `main`: `5cf94c13`**, after the merged-tree check (15:59 to 17:25):
  every target built; 2,119 tests passed, 0 failed, 13 ignored; demos 34 passed, 0
  did not, nothing left running; volumes 39 bodies compared, 0 not compared, all as
  recorded. A frozen build of that tree is in the scratchpad under `main-bin-5cf94c13/`.
  Its follow-up (the kernel's raw status at the end of a refusal) is with its
  engineer since 17:00.
- **`exact2` handed back at 17:17: "Can this be merged: Yes"**, head `5d48141f`
  (`exact2-handback.md`, with the architect's reading): 88 of 88 lever cells, the
  worst 4.8e-4 mm3 off; coincident points, equal circles and typed circles stored as
  one number everywhere; 201 of 285 sketches exact; four sentences changed; ruling 6
  not done. **Review Z started at 17:19** (a new Claude reviewer, `ac89de48a37c80db8`,
  `.worktrees/reviewB` at `5d48141f`, `review-z-brief.md`, scratch `reviewZ`).
- **Decision N-122**: the branch had rewritten 126 parts, 99 of them under
  `docs/notes/`; the notes are a record and go back as they were, and an old file is
  held to the old-file rule (numbers move by less than 1e-6 mm, nothing else).
  `exact2-followup-brief.md`, with the merge of `main` and `fillet2`'s lever cells
  taken to 0.001: sent to its engineer at 17:25.
- Decisions N-121 (Trim's repair leaves v0.34.1) and N-122 are recorded.
- Places at 17:25, five of five, all Claude: `holes6`; `delete4`; `fillet2`'s
  follow-up; review Z; `exact2`'s follow-up.

## State at 17:27: `delete4` handed back "Yes" and waits for `holes6`; `trim2`'s fifth round started for the next batch

- **`delete4` handed back at 17:25: "Can this be merged: Yes"**, head `1fbebf02`
  (`delete4-handback.md`, with the architect's reading). The bushing's Fillet goes
  without a question (48974.71); the plate's "only" and its lost curves (35280,
  34940.708); the Loft's receipt names its part; 319 cells, "only" withheld in 76.
  **It does not merge as it stands**: `crates/engine/src/exact.rs` conflicts with
  `fillet2` on `main`, and it meets `holes6` in `app/src/combine/tree.rs`,
  `refresh.rs` and `replies.rs`. Its review waits until `holes6` is on `main` and
  its engineer (`a158272749f52f249`, `.worktrees/v018`) has taken `main` in. It does
  not hold the tag.
- **`trim2`, fifth round, started at 17:27** with the fourth round's engineer
  (`a302d57f0d12bcbd3`, `.worktrees/fixhist`, `trim2-round5-brief.md`): a Trim writes
  and rewrites only what its cut made; one new end, one tie; the invariant gains the
  field-for-field comparison and the freedoms; file version 45. The next batch's, not
  v0.34.1's (N-121).
- `holes6` is at `2986d65f` with `cpaxis` and `main` merged in, not yet handed back.
- Places at 17:27, five of five, all Claude: `holes6`; `fillet2`'s follow-up; review Z
  of `exact2`; `exact2`'s follow-up; `trim2`'s fifth round.
- Waiting for a place, in order: reviewer R's read of `holes6` (the tag's path:
  `trim2`'s round gives way if need be); reviewer U's re-read of `fillet2`'s
  follow-up; `delete4`'s merge of `main` and its review; `edges2`, `finalexact`; the
  words piece; the STEP read-back test; the engine's followers of `kernel1`.
- **`fillet2`'s follow-up handed back at 17:33: "Yes"**, head `6f0e1412`
  (`fillet2-followup-handback.md`): one function cuts the kernel's status from a
  refusal and keeps the facade's own parenthesis; 304 cells, 286 fail with it out;
  five real refusals. **With reviewer U for a short re-read since 17:32**
  (`a0890269eb4a6412d`, `.worktrees/reviewA` at `6f0e1412`). Places: `holes6`;
  review Z of `exact2`; `exact2`'s follow-up; `trim2`'s fifth round; reviewer U.

## State at 17:54: `fillet2`'s follow-up re-read Clean and in its merge check; `holes6`'s engineer found idle and resumed

- **`holes6`: its engineer had run nothing since 15:20** and had not handed back (the
  notices said it was waiting on its own runs; none was running). From its branch and
  logs: the repairs committed by 13:33 (`a50cb05a`, `efab90f9`, `eb11b567`), `cpaxis`
  merged with one repair after it (`3f4ee3b1`), `main` merged at 15:20 (`2986d65f`),
  the app's crate passed on its second run (919, 0 failed), 44 Circular Pattern files
  swept; its one run of the demos, before `3f4ee3b1`, ended 31 passed, 3 did not.
  **Resumed at 17:50** with what is left: `main` once more (it now conflicts with
  `fillet2` in `CHANGELOG.md`, `app/src/combine.rs`, `crates/engine/src/finish.rs`),
  the three demos, the runs in the foreground, the hand-back. Lesson: an agent's
  "waiting on its own background work" is checked against its worktree's processes
  and its scratch folder after half an hour, not taken as said.
- **`fillet2`'s follow-up: reviewer U's re-read is Clean** at `6f0e1412` (the section
  at the end of `review-u-replay.md`): no refusal on the window shows "Error:", a
  status number or a kernel type name; 286 of 304 cells and 5 of 5 part refusals fail
  with the repair out. Low, for the words piece: two notes the cut does not know
  ("(Corner case not implemented)", "((null))"), two kernel errors it does not know,
  the readable "Fillet Error: ..." notes cut to the log; and the changelog's known
  problem still says the window can show "1007", which is now false (to be corrected
  in the tag's entry). **Its merge is staged and its check runs since 17:54.**
- Places at 17:54, five of five, all Claude: the architect's check of `fillet2`'s
  follow-up; `holes6`; review Z of `exact2`; `exact2`'s follow-up; `trim2`'s fifth
  round.

## State at 19:35: `fillet2`'s follow-up merged (`16040fe4`); `holes6` handed back and is in its fifth read; `trim2`'s fifth round handed back and is in its replay

- **`fillet2`'s follow-up is on `main`** (`16040fe4`, the merge of `6f0e1412`): the
  merged-tree check, 17:54 to 19:35: 2,121 tests, 0 failed; demos 34 of 34; volumes 39
  as recorded (`merge-check-fillet2b.txt`).
- **`holes6` handed back "Yes" at 18:50** (`holes6-takeover-handback.md`, with the
  architect's reading): finding 1 repaired by a new measure
  (`crates/engine/src/hole_copies/section.rs`: what a copy removes, against all the
  earlier cuts near it together), the two status repairs, `cpaxis` and `fillet2`
  merged in with both sides' tables kept. At 18:55 it was asked not to wait for
  `main` and to take in `fillet2`'s follow-up from the branch: head **`ff15c1f4`**
  (19:32), the app's crate 920 passed, 0 failed. **Reviewer R reads it**
  (`review-r-replay5-brief.md`, since 18:53, `.worktrees/tester`), asked in
  particular: the hand figure (its 62682.31 against the cell's 62682.333); whether
  the measure is exact or bounded and whether "no answer" can still become "removes
  nothing"; and the hand-back's line that the stated error of a body that is not
  exact runs up to 4% short when two drills touch.
- **`trim2`'s fifth round handed back "Yes" at 18:55**, head `3fc56c09`
  (`trim2-handback-5.md`): a Trim rewrites only what its cut made; a new end gets
  one tie, to the lowest-id curve through the place; the refused drag goes by a
  retry in the engine; file version 45. Not in v0.34.1 (N-121). **Reviewer Y
  replays it** (`review-y-replay-brief.md`, since 19:33, in `.worktrees/v016`).
  It conflicts with `exact2` in one file: whichever merges second resolves it.
- Still out: review Z of `exact2` (since 17:20) and `exact2`'s follow-up (its head
  is `b0095576`, its runs going).
- **Next on the tag's path**: reviewer R's verdict on `ff15c1f4`; if Clean, the
  merge of `holes6` and its merged-tree check; then `delete4`'s engineer merges
  `main` (four files) and is reviewed; then the release check.
- Places at 19:35, four of five, all Claude: reviewer R; reviewer Y; review Z;
  `exact2`'s follow-up; one free until the next merged-tree check (`delete4` cannot
  use it before `holes6` is on `main`).
- **19:36, the free place goes to `delete4`** (a change to the reading in
  `delete4-handback.md`, which had it wait for `holes6` on `main`): its engineer
  merges the branch `holes6` (`ff15c1f4`) now and resolves the four files
  (`app/src/combine/tree.rs`, `app/src/refresh.rs`, `app/src/replies.rs`,
  `crates/engine/src/exact.rs`), as `holes6`'s engineer did with `fillet2`'s
  follow-up, so that its review can start an hour or two sooner. The risk taken: if
  reviewer R asks `holes6` for changes, `delete4` merges it once more. Five of five.
- **19:58, `exact2`'s follow-up handed back "Yes"** at `91681569`
  (`exact2-followup-handback.md`, with the architect's reading): 108 notes files put
  back; the round-trip test holds 636 old files to a record of `main`'s saves
  (largest move 1.98e-7 mm); the lever's eleven cells hold at 0.001 (worst -4.8e-4).
  **One thing went back at once**: a notes file with no line in the record failed the
  test, so every part added to the notes would have broken the suite; it is to be
  held against its own text instead. **For reviewer Z** (told at 19:59, to read the
  delta after its review at `5d48141f`): 16 files whose stored edge pick moved
  1.4e-6 mm, which the last release's reader has not been run on; 21 sketches that
  keep their first pose.
- **A test on the clock, on `main` since 2026-12-03**:
  `the_designers_bracket_chamfer_too_large_names_only_the_chamfer`
  (`app/src/refresh/tests.rs`) asserts that some sample of a round showed "Hole 1
  (checking)". It failed once in `exact2`'s runs and passed 3 of 3 after. Counted on
  `main`'s build since 19:58 (30 runs, `flake/main.out` in the scratchpad). To be
  repaired whatever the count (N-078); it is not this batch's until it fails a
  check.
- **20:03, `step2` started in the place `exact2`'s engineer freed** (a fresh Claude
  engineer, `.worktrees/reviewA`, branch `step2` from `main`, `step2-brief.md`): the
  one kernel-side fault that `stepback-report.md` left open. Solid's reader cannot
  tessellate a plane annulus whose coordinates carry 1e-9 mm of noise
  (`vendor/csg_brep_model/src/tess.rs:585`), so an export of a right file is refused
  outright. Cause first, written down; the repair where the cause is (N-109), a
  `vendor/` change in commits of its own for the architect's reading (N-085); then
  the read-back check compares volume and area, every release-check part goes
  through export and read-back, and the export's words blame what failed. It was
  chosen for the free place because it meets nothing in flight (`holes6`, `delete4`,
  `exact2` and `trim2` touch neither `vendor/` nor the export). Next batch, not
  v0.34.1. Waiting for a place after it: `finalexact` (with the test on the clock
  found today added to it), then `edges2`.
- `exact2`'s follow-up is complete at `8899bf6a` (a notes file with no record line
  is held against its own text); reviewer Z has the head.
- Places at 20:03, five of five, all Claude: reviewer R (`holes6`); reviewer Z
  (`exact2`); reviewer Y (`trim2`); `delete4`'s merge of `holes6`; `step2`.

## State at 20:08: review Z holds `exact2`; its second round is sent

- **Review Z of `exact2`: not clean** (`review-z-exact2.md`, tools and pictures in
  `review-z-work/`, parts under `.solid-exact2`). It confirms most of the work: 676
  of 676 old files change in nothing but numbers (largest 1.98e-7 mm), `main` reads
  every file the branch saves, the lever holds in 20 of 20 cells within 6.8e-4 mm3,
  the knob and the flange now match their hand figures, +4.6% CPU. **And it shows a
  fault of `main` that the branch cures**: on `main` the designer's lever loses
  Sketch 3 and Hole 2 at web radius 17.03 and 17.125 (8 of 20 cells; 29472.409 where
  the part is 29786.568). Without `exact2` that is a known problem of the tag.
- **What holds it**: (1) a file older than version 8 whose sketch is inside the
  tolerance opens marked changed, with "Profile was adjusted ... moved by at most
  0.000001 mm" (this branch only; no tracked file is that old); (2) the channel's
  12- refusal names Length 7, which takes no part in the conflict (the cause is
  `main`'s: the list is what a least-squares compromise leaves unsatisfied and so
  depends on the seed; the branch cures the 12+ row and breaks the 12- row). Not
  held by a test: ruling 2 (0 tests fail with it out) and ruling 1 in the corpus.
  Not run by the reviewer: the follow-up's delta (the 16 moved picks with the older
  readers above all), the window's drags, two hand figures, the pillows' edge
  lists, reviewer U's hair files.
- **The second round is sent** (`exact2-round2-brief.md`): A, opening never marks a
  file changed or says "adjusted" inside the tolerance, held over every sketch
  version the reader takes; B, a refusal names relations that cannot all hold and
  none that can be left out: first the count on `main` and on the branch, then a
  deletion filter over the unsatisfied rows; C and D, tables that fail with rulings
  2 and 1 out; E, the pillows' two edges.
- **For the tag**: N-119's condition stands (`exact2` is in v0.34.1 only if it is
  reviewed clean when the other repairs have merged). After this round the reviewer
  re-reads and runs what it did not; that is unlikely before `holes6`'s merged-tree
  check ends, and then `exact2` leads the next point release with `delete4`,
  `trim2` and `step2`.
- Places at 20:08, five of five, all Claude: reviewer R (`holes6`); `exact2`'s second
  round; reviewer Y (`trim2`); `delete4`'s merge of `holes6`; `step2`.
- **20:21, the refusals counted** (`exact2`'s engineer, the same audit on a build of
  `main` and on the branch, over `fully-fixed-edits.tsv`): of 162 "the constraints
  cannot all hold" refusals every named list is a conflict on its own, and **157
  are not minimal on `main` and 157 on the branch** (the channel's 12+ and 12- rows
  trade places). So review Z's finding 2 does not hold `exact2` by itself, and the
  fault is `main`'s and wide: 97 of 100 such refusals name a relation that could be
  left out. The round's order changed: A, C, D, E and the runs give one head; the
  deletion filter goes on top in commits of its own (the named set depends only on
  the document, the edited relation is named first, the added solves are counted),
  to be reviewed, held or split off by itself. Rulings A and C are done
  (`6a29c233`, `fef27c18`).

## State at 20:39: reviewer R's fifth read of `holes6` is Clean; its merge is staged and its check runs

- **`holes6`: Clean** at `66fa1411`, the delta to `ff15c1f4` read and not run
  (`review-r-replay5.md`; 35 parts under `.solid-holes6` and the probes in
  `review-r-replay5-work/`). Finding 1 gone (10 of 12, exact 62682.333; the
  reviewer's own 62682.31 was an error of its numerical integration); findings 2
  and 3 gone; finding 4 was the probe's cut. The new measure is exact in method; ten
  parts of the reviewer's own match hand figures in count, holes named and volume
  to 0.001; with the repair out 17 of 121 cells fail. "4% short when two drills
  touch" is a looseness of `main`'s facet bound, not a figure the window writes. All
  44 Circular Pattern files save to the same bytes on both builds; reviewer X2's
  probes hold; the fillet's files are identical on both builds. Runs on
  `66fa1411`: engine 444, model 753, app 926, 0 failed; volumes 39; demos 34.
  Small, for later: a row pressed while an opened file is still building loses the
  reason it failed (`main` has it, 4 of 4); outside the new measure's reach (a
  recess, a stock that is not exact, a slanted or round wall, copies that are not
  parallel) the old Boolean fallback still decides (no failing case found); the
  timing table checks no width figure.
- **A breach of the rules by the reviewer, reported by it**: at 20:12 it typed
  `patch -R` for a put-back. In this shell `patch` is an alias (the owner's
  profile) for `npx patch-package`: npx fetched `patch-package@8.0.1` from the npm
  registry into `~/.npm/_npx/1a782c0cdc01f9d4/` (4.9 MB) and ran it; it failed ("no
  package.json found") and changed nothing. A network request and an install, both
  against rules 8 and 10's spirit; nothing of the project went into the request
  beyond npm's own client headers. Verified by the architect (the alias, the folder,
  its time). The cached package is left where it is: it is in the owner's home and
  theirs to remove. Every running agent was told at 20:40 not to type `patch`
  (`git apply`, or `/usr/bin/patch` by its path); briefs say so from now on.
- **The merge of `holes6` (`ff15c1f4`) is staged and its merged-tree check runs
  since 20:39.** Nothing under `vendor/` differs from `main`.
- Places at 20:39, five of five, all Claude: the architect's check of `holes6`;
  `exact2`'s second round; reviewer Y (`trim2`); `delete4`'s merge of `holes6`;
  `step2`.

## State at 21:24: `trim2` reviewed Clean and in the cut; `exact2` to the next release; `delete4` in review; one integration

- **Decision N-123** (to be recorded when the staged merge is committed; the draft is
  `drafts/n123.txt` in the scratchpad): v0.34.1 is cut at 23:30 tonight; what is
  reviewed Clean by then is in it; the release check runs alone on a candidate made
  of those merges in the release-check worktree, and `main` is fast-forwarded to it
  only if the check passes.
- **`trim2`: Clean** (review Y's replay, `review-y-replay.md`, parts under
  `.solid-trim2` and probes in `review-y-replay-work/`), at `3fc56c09`, received
  21:20. Both faults of the class are gone in the window and in the model; 968 of
  973 tracked parts open as on `main` (the other five are its version-45
  fixtures); the lever at its hand figures; model 768, engine 444, app 915, 0
  failed; 34 demos; 39 volumes. Small, for the changelog: a drag of a Tangent at a
  point of two circles can end on the other side of contact (552 of 8,582 one-step
  drags; `main` refuses the drag); the drag's retry runs for any drag in such a
  sketch, on the UI thread where interactive solves are (N-025), at most 17 moves,
  and its end pose depends on the path; the invariant `trim_check` misses four of
  six attacks (each caught elsewhere) and nothing forces a test through it; the
  lowest-id tie depends on the order of drawing and deleting the cutter frees the
  end silently. **So Trim's repair is in v0.34.1** (N-123 replaces N-121).
- **`exact2` is out of v0.34.1**: not clean, and it meets `trim2` in the solver's
  adapter. Its engineer was told at 21:25: no clock; finish the round; it merges
  second, after the tag.
- **`holes6`'s test on the clock is repaired** (`770d6065`, one test file; the
  section added to `holes6-takeover-handback.md`). The merged-tree check of
  `ff15c1f4` goes on; when it ends clean the merge is made again at `770d6065`
  (the delta is that one file) and committed.
- **`delete4`** took that commit in (`ac7ef2f7`) and **review AA started at 21:24**
  (a fresh Claude reviewer, `.worktrees/tester`, `review-aa-brief.md`), due 23:15.
- **One integration** (N-069): `trim2`'s engineer adds the replay's three known
  problems to the changelog, merges `delete4` (which holds `holes6`) into `trim2`
  and runs everything there, due 23:00. If review AA holds `delete4`, the same
  with `holes6` alone.
- Places at 21:24, five of five, all Claude: the architect's check of `holes6`;
  `exact2`'s second round; `step2`; review AA; `trim2`'s integration.

## State at 22:33: `holes6` is on `main`; N-123 and N-124 recorded; the owner's word on Codex

- **`holes6` merged**: `2ba0afec` (the checked tree: every target built, 2,158
  tests passed, 0 failed, 13 ignored; 34 demos; 39 volumes as recorded; 20:39 to
  22:29, `merge-check-holes6.txt`) and `26754ccd` (its one-test repair,
  `770d6065`, read by the architect, the hand figure worked again: 591.0864962
  mm2 of holes; the test run alone three times).
- **The owner, 21:32**: "looks like codex has reached its limite. convert all codex
  subagents and processes to opus 5.5 and don't use codex again until further
  notice". Recorded as **N-124** and in `AGENTS.md`; nothing was on Codex at
  that moment. **N-123** (the 23:30 cut; Trim in; `exact2` to the next point
  release; the release check on a candidate) is recorded too.
- **`exact2`'s second round, first head `be062280`** (`exact2-handback-2.md`,
  the pillows' edge lists beside it): rulings A, C, D and E done, the filter next.
  Not in v0.34.1.
- In work at 22:33: review AA of `delete4` (due 23:15); `trim2`'s integration of
  `delete4` and `holes6` (head `3d864f9f`, its runs going, due 23:00);
  `exact2`'s filter; `step2`. Four of five places; the fifth is kept for the
  release check, which runs alone.
