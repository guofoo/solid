# Notes of 2026-12-03

From the architect's session, which ran on from 2026-12-02 without a break: read
`../2026-12-02/README.md` first; the directives, the rules for engineers (two Codex at a
time and Claude for the rest, N-084), the architect's own review of every change under
`vendor/` (N-085) and the Codex sessions' ids are there. Paths in these notes that point
into the session's scratch folder may no longer exist after a reboot.

Last brought up to date at 13:47 PST. Check `git tag`, `git branch -v`,
`git worktree list` and the top of `CHANGELOG.md` before acting on it.

## State at 00:25

- Tagged: `v0.32.2` (2026-12-02 23:44). On `main` after it: v0.33 "Command first"
  (`habits2`, Codex), whose release check is running on `6587126` (33 of 33 demo scripts
  passed, the tests in progress), and v0.33.1, the sketch findings of the fifth by-hand
  session (`sketch3`, Codex, merged at 00:16 as `197654d`; file version 35).
- Running: the sixth by-hand session (Claude; brief in `rulings/by-hand-6-brief.md`, work
  folder `tester6` in the session's scratch folder, the build in `.worktrees/tester` at
  `197654d`); `seam` (Codex, a new session in `.worktrees/fixhist`: modelling rules, the
  meaning of a picked face and typed replies moved behind the engine, with nothing a person
  can see changed; prompt in `../2026-12-02/rulings/seam-prompt.md`); `tourfix` (Claude,
  `.worktrees/v016`: what the README's reader found; brief in
  `../2026-12-02/rulings/tourfix-brief.md`; its first ruling, a Hole repeated when a
  feature follows it, waits for `seam` to land).
- The README was followed to the letter on v0.33 between 23:45 and 00:10
  (`../2026-12-02/readme-tour-on-v0.33.md`): 72 of 104 sentences as written, 3 differing,
  five product faults.
- The fourth grade, on v0.32, is 78 of 100. The fifth follows the sixth by-hand session.

## The sixth by-hand session and the fifth grade (01:20)

`by-hand-6-on-v0.33.1.md` (parts in `by-hand-6/`): "No, a SolidWorks user still needs a
guide"; the tester's marks 21 of 25, 21 of 25 and 15 of 20; 17 of the 20 earlier findings
repaired, 3 in part; all three parts (a flanged hub, a finned block, a clevis) finished,
every volume equal to the hand figure and every STEP round trip identical. The worst new
finding: Sketch on Face on a face that lost its lasting name after a cut or a Mirror lands
silently on the base plane. **The fifth grade: 85 of 100** (it does what it says 21, tells
the truth 21, needs no guide 15, the code can be kept 19, the record is honest 9); the
grades before it were 78, 72 and 66. Decision N-090 orders the next batch.

## State at 02:25

- Tagged today: `v0.33` (00:40), `v0.33.1` (01:21, on `a11f7af1`), `v0.33.2` (02:20; its
  release check ran on `54451ebb`, and the commits from there to the tag change documents
  only). 62 tags.
- On `main` after it: v0.33.3 (`words3`, Claude, merged at 02:24 as `3be2e767`): Up to Next
  from every side of a hub, and the window's words. Its release check is running in
  `.worktrees/gate`. The architect read its engine change itself
  (`reports/words3-handback.md`).
- Running:
  - `names2` (Codex, `gpt-6.2-astra`, session `01a232d7-a60e-7431-a5c3-856732af2d20` in
    `.worktrees/v015`, report folder `codex/v015` in the session's scratch folder): a face
    keeps a lasting name through a cut and a mirror. Its first hand-back said "Yes"
    (`reports/names2-report.md`); it went back for one change, because it had built what
    the architect ruled and the ruling was wrong: a face that cannot be named gets a sketch
    fixed at the face's own place that says so, not a refusal
    (`rulings/v015-followup-names2-fixed.md`). The engineer also showed that the designer
    and the architect had misread finding 1: the old sketch was at the face's place (x = 20)
    and only labelled "Right (YZ)".
  - `sketch4` (Codex, `gpt-6.2-sol`, session `01a238e5-b4cb-7bf2-b95e-802cf4cdbfbc` in
    `.worktrees/audit`, report folder `codex/sketchhabits`): a true count of degrees of
    freedom, a diameter across a centreline, Sketch Mirror of points, feature commands
    pressed in an open sketch (`rulings/sketchhabits-followup-sketch4.md`).
  - Review H (Claude, `.worktrees/reviewB` detached at `54451ebb`, work folder `reviewH`):
    v0.33 to v0.33.2 read and run by a reviewer who wrote none of it
    (`rulings/review-h-brief.md`).
- Changelog headings are numbered in landing order at the merge: `words3` asked for
  v0.33.5 and is v0.33.3; `names2` (asked v0.33.3) and `sketch4` (asked v0.33.4) take the
  next two as they land.
- Next: the release check of v0.33.3 and its tag; merge `names2` and `sketch4`; review H's
  findings assigned; then the seventh by-hand session for the sixth grade.

## State at 02:49

- `sketch4` (Codex) handed back at 02:42 and is merged as v0.33.4 (`917d8453`): the count
  of degrees of freedom with the free thing named, nothing redundant accepted, a diameter
  across a centreline (file version 36), Sketch Mirror of points, feature commands in an
  open sketch (`reports/sketch4-report.md`). Its release check follows v0.33.3's, which
  is running. `names2` takes file version 37.
- v0.34 "Straight on the part" is defined (decision N-091, the roadmap's entry and demo
  script) and started:
  - `v034hole` (Codex, `gpt-6.2-sol`, session `01a232d8-b29d-72f0-9919-f6ab05b24a21` in
    `.worktrees/v019`, report folder `codex/v019`): a Hole straight on a round face
    (`rulings/v019-followup-v034hole.md`).
  - `v034edit` (Claude, `.worktrees/v016`, work folder `v034edit`): Delete with what is
    built on it; a Fillet's or a Chamfer's edges changed (`rulings/v034edit-brief.md`).
  Whoever lands second joins the two halves of `demos/v0.34.sh` and of the changelog entry.
- Still running: `names2` (Codex, its one change), review H (Claude).

## State at 03:10

- Review H came back at 02:55 after 37 minutes (`review-h-v0.33-batch.md`, probes in
  `review-h-probes/`): "the batch stands after three repairs", seven confirmed faults,
  none that loses work. The worst: with a command-first feature tool holding a pick,
  another feature command builds on that pick at once. Both guard tests (the seam, the
  clocks) caught one in seven of the forms injected. Eight probes were not run (rotation
  by the handles, the STEP export against the window among them); not sent back.
- `names2` (Codex) handed back "Yes" a second time at 03:04 and is merged as v0.33.5
  (`2954a43b`, file version 37): `reports/names2-fixed-report.md`. v0.33.4 and v0.33.5
  will be checked together; v0.33.4 will have no tag of its own.
- A test failed once for that engineer with "File exists": about forty tests name a
  folder in the temporary directory by process id alone, and 2,431 `solid-*` entries lay
  there. Given to an engineer (`tmpnames`).
- Running:
  - `v034hole` (Codex, `.worktrees/v019`): a Hole straight on a round face.
  - `sketch5` (Codex, session `01a238e5-b4cb-7bf2-b95e-802cf4cdbfbc`, `.worktrees/audit`):
    review H's finding 6 (a file that is opened and saved is the same file) and a
    dimension to a round edge of the part (`rulings/sketchhabits-followup-sketch5.md`).
  - `v034edit` (Claude, `.worktrees/v016`): Delete with what is built on it; a Fillet's
    edges changed.
  - `fixh` (Claude, `.worktrees/v017`): review H's findings 1 to 5 and 7
    (`rulings/fixh-brief.md`).
  - `tmpnames` (Claude, `.worktrees/fixhist`): every test's temporary folder its own
    (`rulings/tmpnames-brief.md`).
  - The seventh by-hand session (Claude; the build in `.worktrees/tester` at `0cca92ed`,
    v0.33.5; work folder `tester7`; `rulings/by-hand-7-brief.md`): a stepped shaft, an
    angle bracket and a tray. The sixth grade follows it.
  - The release check of v0.33.3 in `.worktrees/gate` (started 02:25).

## The seventh by-hand session and the sixth grade (04:15)

`by-hand-7-on-v0.33.5.md` (parts in `by-hand-7/`): "No, a SolidWorks user still needs a
guide"; the tester's marks 22 of 25, 19 of 25 and 16 of 20; six of last night's eight
findings repaired and two in part; a stepped shaft, an angle bracket and a tray all
finished with every exact volume the hand figure. The worst new finding: a Revolve's
profile clicked onto a centreline is not tied to it, and a diameter edit moved the
centreline and left a bore (the architect read the two saved sketches: the centreline
went from y = 0 to y = -5 and no relation held the profile to it). **The sixth grade: 83
of 100** (22, 19, 16, 18, 8); 85, 78, 72 and 66 before. Decision N-093 orders the next
batch. Also N-092 (04:10): the tests' hang limit from 300 s to 900 s, after the table of
volumes failed once for an engineer at a load of 45; and `tmpnames` merged
(`reports/tmpnames-handback.md`).

## State at 05:00

- Tagged today so far: `v0.33`, `v0.33.1`, `v0.33.2`, `v0.33.3` (03:18), `v0.33.5`
  (04:53, on `808e7136`, with v0.33.4 inside it). 64 tags.
- On `main` after it: `tmpnames` (merged 04:10), the hang limit at 900 s (N-092), the
  first part of v0.34, a Hole straight on a round face (`v034hole`, Codex, merged at
  04:58 as `f6831a73`, file version 38; its facade commit `f5d7f02b` read by the
  architect, note in `reports/v034hole-report.md`; the facade's tests 23 passed on the
  merged tree). One facade test waits for the worker watchdog on purpose and so takes
  the whole hang limit, now fifteen minutes.
- N-094 (05:00): a stored sketch that meets what holds it is left as stored; the nine
  lines of the table of volumes that follow are accepted.
- Running:
  - Codex: `names3` (session `01a232d7-a60e-7431-a5c3-856732af2d20`, `.worktrees/v015`;
    `rulings/v015-followup-names3.md`); `sketch5`'s merge round (session
    `01a238e5-b4cb-7bf2-b95e-802cf4cdbfbc`, `.worktrees/audit`;
    `rulings/sketchhabits-followup-sketch5-merge.md`). After it the same engineer takes
    `rulings/sketchhabits-followup-sketch6.md` (written, not sent).
  - Claude: `v034edit` (`.worktrees/v016`), `fixh` (`.worktrees/v017`), `words4`
    (`.worktrees/reviewA`; `rulings/words4-followup.md`), all three in their last checks;
    `snaprel` (`.worktrees/fixhist`; `rulings/snaprel-brief.md`); `revcut`
    (`.worktrees/v019`; `rulings/revcut-brief.md`).
- Next: merge those as they hand back; the release check of v0.34 when its three parts
  are on `main`; then the eighth by-hand session and the seventh grade.

## State at 06:27

- On `main` since 05:00: v0.33.6 (`snaprel`, merged as `8f613bf9`:
  `reports/snaprel-handback.md`) and v0.33.7 (`sketch5`, merged as `a2fdd0e7`, file
  version 39, the table commit `dbc4733c` read line by line:
  `reports/sketch5-merge-report.md`). Their changelog entries sit below v0.34's heading;
  they will have no tags of their own if v0.34 is tagged next.
- `v034edit` handed back "Yes" (`reports/v034edit-handback.md`); the merge conflicted
  with substance in `demos/v0.34.sh` (both added), `app/src/refresh.rs` and the
  changelog, was taken back, and the engineer is in a merge round (message sent
  06:27).
- `demos/v0.11.sh` stalled once for two engineers; the sketch engineer found the cause, a
  race in the Hole's panel (a late refresh of the face's coordinates erased a typed
  offset), and repaired it in `sketch5` (`eac6c04e`). The same engineer saw
  `demos/v0.14.sh` miss a "checking" state once; asked about it in the next follow-up.
- Running: Codex `names3` and `sketch6` (the sketch engineer;
  `rulings/sketchhabits-followup-sketch6.md`, sent 06:27); Claude `fixh`, `words4`,
  `revcut` in their last checks, `v034edit` in its merge round.

## State at 07:56

- On `main` since 06:27, each merged by the architect with every target compiled:
  v0.33.8 (`names3`, Codex, `681ac480`, file version 40: `reports/names3-report.md`);
  v0.33.9 (`words4`, Claude, `ee1a8b64`, after a merge round: `reports/words4-handback.md`);
  v0.33.10 (`sketch6`, Codex, `e8fa4e6c`, file version 41: `reports/sketch6-report.md`).
  With v0.33.6 and v0.33.7 these are the repairs of the seventh by-hand session; all sit
  below v0.34's heading in the changelog and will be inside its tag.
- `demos/v0.14.sh` waited to catch "checking exact geometry", which a fast build passes
  between two looks; the architect changed the wait (a small edit, run once: passed).
- Still out: `fixh` (Claude, review H's repairs, in its last checks since about 04:40);
  `v034edit` (Claude, in its merge round since 06:27); `revcut` (Claude, Revolve Cut, in
  its last checks). No Codex engineer is running; both slots are free.
- Next: merge those three; the release check and the tag of v0.34; a review of tonight's
  work by engineers of the other kind; the eighth by-hand session and the seventh grade.

## State at 11:30

- **Two reviews of the night's merges, by engineers of the other kind**: review J (Claude,
  on the Codex-written work; `review-j-solver-names-hole.md`, probes in
  `review-j-probes/`): nine confirmed faults; review I (Codex, session
  `01a23ca1-9714-7630-a5a8-9e2af96abc5c`, on the Claude-written work;
  `review-i-claude-written-work.md`, probes in `review-i-probes/`): sixteen, with the
  verdict "a release should be withdrawn". Decision N-095 holds the tag of v0.34 and the
  eighth by-hand session until a named list is repaired; `rulings/review-i-assignments.md`
  says who has what.
- **The owner capped the engineers at five at once** (about 11:20, decision N-096; in
  `AGENTS.md` and in memory). Six were running; nothing new starts until fewer than five
  are.
- On `main` since 07:56, each merged by the architect with every target compiled:
  v0.33.11 (`fixh`), the second part of v0.34 (`v034edit`, after two merge rounds; the
  app's suite run on the merged tree), v0.33.12 (`replaceref`), v0.33.13 (`sketch7`, the
  solver comparison run on the merged tree: 648 passed), v0.33.14 (`draft1`, the app's
  suite run on the merged tree: 807 passed), `tmpnames2` (a demo passes only by its last
  line; `tools/gate/demos.sh`). The architect's release check is now `run/gate4.sh` in the
  session's scratch folder.
- N-095's list: the typed size, the centreline and Replace Reference are repaired on
  `main`. Still out: the sketch's ties (`snaprel2`, Claude, `.worktrees/v015`).
- Also running: `revcut` (Claude, `.worktrees/v019`, the third part of v0.34, in its last
  checks since about 08:30); `words5` (Claude, `.worktrees/v018`); `digits2` (Claude,
  `.worktrees/fixhist`, sent back with a ruling: `reports/digits2-handback.md`); `hole2`
  (Codex `gpt-6.2-astra`, session `01a232d8-b29d-72f0-9919-f6ab05b24a21`, now in
  `.worktrees/v017`; `rulings/v019-followup-hole2.md`). Five in all: at the cap.
- **For the owner**: the vendored kernel's boundary for a cylinder cut by a cylinder is
  off by up to 2.9e-4 mm3, by the world axis of the drill (`reports/digits2-handback.md`).
- Next: merge `snaprel2` and `revcut`; the release check and the tag of v0.34; the eighth
  by-hand session and the seventh grade; a second pass of review I on `fixh`, `v034edit`
  and `revcut`.

## State at 13:47

- On `main` since 11:30, each merged by the architect with every target compiled, and the
  app's suite (and where the solver was touched, the solver comparison) run on the merged
  tree: v0.33.15 (`hole2`, Codex; facade commit `7c6f2e6c` read by the architect and the
  facade's 23 tests run on the merged tree), v0.33.16 (`snaprel2`), the third part of
  v0.34 (`revcut`, Revolve Cut), v0.33.17 (`digits2`), v0.33.18 (`words5`). File versions
  now run to 42.
- **The second pass of review I** (Codex, 12:21 to 13:24;
  `review-i2-delete-edges-and-repairs.md`, probes in `review-i2-probes/`): 22 confirmed
  faults, most in v0.34's Delete and Edges; five are loss of work. **Decision N-097: v0.34
  stays untagged and the eighth by-hand session waits.** Who has what:
  `rulings/review-i2-assignments.md`.
- The owner's cap of five engineers at once (N-096) is kept. Running at 13:47: the release
  check of v0.34 (started 13:13 on `0e5fbcf3`; its 34 demo scripts passed; its result is
  wanted although the tag waits), `delete2` (Claude, `.worktrees/v016`), `edges2` (Claude,
  `.worktrees/reviewA`; `rulings/edges2-brief.md`), `fixh2` (Claude, `.worktrees/v017`),
  `replaceref2` (Claude, `.worktrees/fixhist`). Waiting for a place: the release check's
  and `TempPlace`'s edge cases (findings 4, 5, 22; the `tmpnames` engineer).
- `tools/gate/demos.sh` needs exit status 0 and the last line (the architect's edit,
  after finding 19). The eighth by-hand session's brief is written
  (`rulings/by-hand-8-brief.md`; work folder `tester8`) and not started.
- For the owner: the kernel's fitted edge where two cylinders cross
  (`reports/digits2-handback.md`).
- Next: merge the four repairs; a release check on that tree; tag v0.34; the eighth
  by-hand session and the seventh grade.

## State at 17:55: v0.34 is tagged

- **Tag `v0.34`** on `ae3904c6` (decision N-098), with v0.33.6 to v0.33.19 inside it. The
  five repairs of the second pass are all on `main`: `replaceref2` (14:46), `tmpnames3`
  (15:14), `delete2` (15:57), `edges2` (16:04, after one round: a new test looked for a
  failure before the round had ended), `fixh2` (17:01; `reports/fixh2-handback.md`).
- **The release check** (`run/gate4.sh v0.34b v0.34 4` on `0ad822c3`, 17:01 to 17:51 at a
  load of 2 to 5, nothing else running): 34 demo scripts passed and 0 did not; 2,097 tests
  passed, 0 failed, 8 ignored; `demos/v0.34.sh` four more times, all passed; the solver
  comparison 690 passed; the table of volumes 38 bodies, all as recorded; no app left
  running. The tag's commit differs from the checked one only in documents. Fifty minutes
  with the machine to itself, where the same check took 67 at a load of 10 and 76 at 45.
- **Running since 17:55, three of the five places** (N-096), all on the tag:
  the eighth by-hand session (Claude, build in `.worktrees/tester`, work folder `tester8`;
  `rulings/by-hand-8-brief.md`); the third pass of review I (Codex `gpt-6.2-astra`, the
  same session `01a23ca1-9714-7630-a5a8-9e2af96abc5c`, `.worktrees/reviewB`;
  `rulings/review-i-pass3.md`; on the Claude-written repairs, Revolve Cut and v0.33.16 to
  v0.33.18); the second pass of review J (Claude, the same reviewer, `.worktrees/reviewA`;
  `rulings/review-j-pass2.md`; on the Codex-written v0.33.13 to v0.33.15).
- No engineer is building: the next batch is ordered by what these three find. A finding
  of loss of work is repaired first, as v0.34.1.
- The architect's slip at 17:52: a command meant to print the app's version started the
  tester's build with a real window (the app has no such flag and took it for a file
  name). Stopped after two minutes with TaskStop; nothing was written in the app's data
  folder; the owner's own running instance was not touched.
- For the owner, unchanged: the kernel's fitted edge where two cylinders cross
  (`reports/digits2-handback.md`).

## State at 18:50: the eighth by-hand session is in, and the next batch is repairs only

- **The eighth by-hand session** (17:54 to 18:39; `by-hand-8-on-v0.34.md`, files in
  `by-hand-8/`): "No, a SolidWorks user still needs a guide"; 21 of 25, 18 of 25, 15 of
  20, where the seventh gave 22, 19 and 16. Every item of the seventh session is repaired
  and the sheave and the plate were right to every digit, through hard changes and STEP.
  What it lost: Revolve Cut refusing its part and then cutting round a projected line
  without asking (a wrong part); "Delete ... only" leaving a part with no body, the
  bosses still drawn and no repair; a chamfer on a rim cut by a slit 0.013 off, and our
  STEP of it unreadable; a plain bore's third decimal; Edges calling "lost" what is
  built; a cylinder's outline that cannot be picked in a sketch.
- **The second pass of review J** (17:54 to 18:27, two rounds;
  `review-j2-codex-written-repairs.md`, probes in `review-j2-probes/`): the three
  Codex-written repairs stand as classes (the centreline: 31,138 typed edits, never
  moved unsaid; the typed size: every reachable case kept what was typed; Other end 10
  of 10). Four small findings, none losing work.
- **Decision N-099**: v0.34.1 is repairs only, no new command until the grade passes 90.
  Who has what: `rulings/by-hand-8-assignments.md`.
- **Running, five in all (the cap)**: the third pass of review I (Codex, since 17:55,
  `.worktrees/reviewB`); `revcut2` (Claude, `.worktrees/v019`); `delete3` (Claude,
  `.worktrees/v016`); `digits3` (Claude, `.worktrees/fixhist`); `sketch8` (Codex
  `gpt-6.2-astra`, session `01a238e5-b4cb-7bf2-b95e-802cf4cdbfbc`, `.worktrees/audit`;
  `rulings/sketchhabits-followup-sketch8.md`). Waiting for a place: Edges' false "lost"
  (the `edges2` engineer), the Hole's pattern copy on an existing hole (Codex), Plane's
  second reference and the smaller words (the status engineer), End going back to Blind
  (Codex, the input queue's engineer).
- The seventh grade waits for the third pass of review I (the mark for the code).

## State at 19:30: "withdraw v0.34", the seventh grade 76, v0.34.1 in repair

- **The third pass of review I** (Codex, 17:54 to 19:24;
  `review-i3-second-repairs-and-revolve-cut.md`, probes in `review-i3-probes/`): all 22
  of the second pass repaired; 18 new confirmed findings, three of loss of work (Plane
  cancelled then Delete; a Revolve's axis question left then Delete; a Loft deleted with
  its sketches unnamed). Verdict: withdraw v0.34.
- **Decision N-100**: the tag stays and the record says what v0.34 does (changelog,
  "Found after the tag"; README status). **The seventh grade is 76** (21, 18, 15, 16, 6;
  83 before). v0.34.1 is tagged after the repairs, a release check and one hour of the
  same reviewer on the acceptance tables only. A class is repaired at the one place every
  case passes, with a table generated from the lists that define it. The guards on the
  source are not taken further.
- **Running, five in all**: `revcut2`, `delete3`, `digits3` (each with a follow-up from
  the review), `fixh3` (Claude, `.worktrees/v017`, since 19:28: a tool's picks are not
  the selection), `sketch8` (Codex). Waiting for a place: `edges3`, the ties, the status
  and names, the Hole's pattern copy (Codex), Plane's second face, End back to Blind
  (Codex). All in `rulings/by-hand-8-assignments.md`.

## State at 21:18: three of v0.34.1's repairs are on `main`

- Merged by the architect, each with every target compiled and tests run on the merged
  tree: `digits3` (20:26; `reports/digits3-handback.md`; ten lines of the volumes table
  moved in the last digit, read line by line), `delete3` (21:11;
  `reports/delete3-handback.md`), `fixh3` (21:18; `reports/fixh3-handback.md`: one
  function ends a tool's visit; a table of 407 cells). The changelog has one entry,
  `v0.34.1: repairs only`, that each piece is added to.
- **Running, five in all**: `revcut2` (Claude, `.worktrees/v019`, in its last checks since
  19:53); `edges3` (Claude, `.worktrees/reviewA`, since 20:20); `ties3` (Claude,
  `.worktrees/v015`, since about 20:45: a click on a crossing saved on a grid point); `delete4`
  (Claude, `.worktrees/v016`, since about 21:13: Delete's table by every route); `sketch8`
  (Codex, `.worktrees/audit`, since 18:45).
- Waiting for a place: the status count and part headings with Plane's second face (the
  status engineer); the Hole's pattern copy on an existing hole (Codex); End back to
  Blind (Codex); the digits engineer's open questions (the bracket's three numbers,
  Mirror measured by a scale of -1, the engine's own integral for native bodies).
- For the owner: three faults in the vendored kernel's measure
  (`reports/digits3-handback.md`); whether the tag `v0.34` should be removed (kept, N-100).

## State at 21:42: two directions from the owner

- **Decision N-101** (owner, about 21:30): a repair is reviewed before it merges, and no
  new feature starts until one review comes back clean (no loss of work, no wrong part
  or number). The three repairs merged before it (`digits3`, `delete3`, `fixh3`) are
  reviewed on `main` first; every branch still out is reviewed on its branch before the
  merge. The cylinder's outline and Collinear in `sketch8` stay on their branch.
- **Decision N-102** (owner, about 21:40): no more Codex sessions until further notice;
  Opus 5.5 instead. The Codex session running then (`sketch8`, in its last checks) is
  left to finish and is not resumed. The review that the Codex reviewer would have done
  goes to the Claude reviewer who read the Codex-written work twice: review K,
  `rulings/review-k-brief.md`, in `.worktrees/reviewB`; it starts when a place is free.
- **Running, five in all, each in its last checks (load 34 at 21:39)**: `revcut2`,
  `edges3`, `ties3`, `delete4` (Claude), `sketch8` (Codex).
- Waiting for a place, now all for Claude engineers: review K; the status count and
  part headings with Plane's second face; the Hole's pattern copy on an existing hole;
  End going back to Blind; the digits' open questions.

## State at 22:58: the first evening under "reviewed before it merges"

- **Reviews before the merge, so far** (Claude reviewers who wrote none of the code; the
  Codex reviewer's probes and method as their brief): review K on `main`'s three merged
  repairs (clean but for K1, a document replaced while a tool is open: repaired as
  `fixh4`); `edges3` (not clean, then clean: `review-l-edges3-before-merge.md`,
  `review-l-edges3-second-round.md`); `revcut2` (one regression, R1, back to its
  engineer: `review-k-repairs-before-merge.md`); `ties3` (a wrong part new on the branch,
  back to its engineer: `review-l-ties3-before-merge.md`); `fixh4` (clean); `delete4` (the
  repair right, the table hollow, back to its engineer:
  `review-l-delete4-before-merge.md`). Five branches reviewed, four sent back at least
  once, each for a fault that would otherwise be on `main`.
- **On `main` now** (v0.34.1, not tagged): `digits3`, `delete3`, `fixh3`, `fixh4` (22:39),
  `edges3` (22:57).
- **Running, five in all**: `revcut2` (R1: a cut cuts the part its profile meets), `ties3`
  (the part's edges as candidates of the one function; nearer wins unless more specific
  on the same curve), `delete4` (the table made of real documents and tested by putting
  faults back), review K on `sketch8a` (the sketch's repairs, split from the held
  capability), `words6` (Claude, `.worktrees/fixhist`: the status count, part headings,
  Measure).
- Waiting for a place: a follow-up for Edges (a test that holds the kept names; a click
  on a body no longer current); the Hole's pattern copy on an existing hole and End going
  back to Blind (new Claude engineers: their authors were Codex sessions); the digits'
  open questions.
- From this evening an engineer runs the tests and demos of what it touched; the whole
  suite and every demo are run on the merged tree by the architect (five engineers each
  running everything put the machine at a load of 34 and timed out two tests).

## State at 02:50 on 2026-12-04: fourteen pieces of v0.34.1 on `main`, three out

- **The owner asked for a review of all the work** (23:40): `architect-review-of-the-work-so-far.md`,
  decision N-103 (a repair is done when its test fails with the repair taken out; one new
  command at a time; three updates to the architecture ahead of any new command; a fresh
  engineer after the third round on one class).
- **On `main`, each reviewed on its branch before its merge** (after the three merged
  before the rule, which were reviewed on `main`): `digits3`, `delete3`, `fixh3`; `fixh4`
  (22:39), `edges3` (22:57), `sketch8a` (23:31), `ties3` (00:03), `revcut2` and `edges4`
  (00:04), `words6` (00:39), `draft2` (02:27), `digits4a` (02:38: the Right plane's frame
  as a half turn), `delete4` (02:50: the table that holds Delete's class). The whole suite
  on the tree with the first eleven: 2,140 passed, 0 failed (00:39).
- **Reviews so far under N-101**: twenty-three, by two Claude reviewers who wrote none of
  the code (`review-k-repairs-before-merge.md`; `review-l-*.md`); twelve sent the work
  back. What they stopped: a loss of work in Edges; a regression in Revolve Cut that came
  from the architect's ruling; a wrong part in the ties; a hollow table for Delete; a
  regression in Edges' follow-up; a table of 24 minutes and a draft dropped by an
  unrelated control; a repair of the Right plane at one kind of solid only; an estimate
  that wrote "about 25000" for 23,702 and then "about 380" for 366; a pattern that left out
  a copy that would cut.
- **Out, three**: `hole3` (a new Claude engineer; third round, in review L); the estimate
  for bodies built from triangles (`digits4`, a fresh engineer from `rulings/facets-brief.md`;
  second round: the inside of a Shell); `delete6` (the fresh engineer who finished the
  table: the blind spot of a Hole moved inside its part).
- **Fresh engineers (N-103)** took over Delete's table after five rounds and the digits
  after four: each finished in about an hour what had stalled.
- **Then**: a release check run alone on the gate worktree; one hour of a reviewer on the
  merged whole; the tag `v0.34.1`; the ninth by-hand session; the eighth grade.
- For the owner: four known faults in the vendored kernel's measure (a mirrored round
  face; faces integrated over fitted trims; the integral's dependence on the drill's
  direction; faces built through any scale, even one that is a rotation, measured and
  exported wrong): `reports/digits2-handback.md`, `reports/digits3-handback.md`. Whether
  Codex may be used for the review before a tag. Whether the tag `v0.34` stays.

## What is in this folder

- `reports/`: engineers' reports and hand-backs of this date.
- `rulings/`: briefs and follow-ups of this date.

## The release check of v0.34's tree before the second-pass repairs (14:20)

`run/gate4.sh v0.34 v0.34 4` on `0e5fbcf3`, 13:13 to 14:20 at a load of about 10: the demo
scripts 34 passed and 0 did not; 2,062 tests passed, 0 failed, 8 ignored; `demos/v0.34.sh`
four more times, all passed; the solver comparison 674 passed; the table of volumes 38
bodies, all as recorded; no app left running. **Not tagged**: decision N-097 holds the tag
for the repairs of Delete, Edges and a tool's picks, and the check will be run again on
the tree that has them. It shows that the tree those repairs start from is sound by every
check we have, which is what the reviews found not to be enough.
