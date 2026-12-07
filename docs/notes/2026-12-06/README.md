# Notes of 2026-12-06

The day before: `../2026-12-05/README.md` (its last state is 22:33; the briefs of review AB
and by-hand 10, the integration and the release check's output are in that folder).

## State at 01:07: the candidate passed its release check and is `main`; the tag waits for two reads; the next point release has started

- **The release check** of `bc746045` (N-123) ran alone 23:26 to 01:01: fail=0 (34 demos,
  2311 tests, 4 extra runs, 794 with the solver comparison, 39 volumes):
  `../2026-12-05/release-check-v0.34.1-cut.txt`. `main` was fast-forwarded to it, then:
  `92ac5f55` (notes), `fbd91829` (the changelog in the order of the cut), `e8ed997d`
  (the two briefs filled in). The checked build is frozen at
  `/private/tmp/claude-501/s/283008210176/scratchpad/main-bin-bc746045/`.
- **Between `main` and the tag `v0.34.1`:** review AB of the whole (a fresh Claude
  reviewer, worktree `.worktrees/v016` at `fbd91829`, due 02:45, report
  `S/reviewAB/review-ab-final-tree.md`; it also answers N-125: does v0.34 have the
  suppressed Hole under a Mirror of a Mirror) and by-hand session 10 (a fresh Claude
  designer, the frozen build, `S/tester10`, reading `.worktrees/v017` detached at
  `fbd91829`, due 03:00). Then: the changelog's results paragraph and the eighth grade,
  the README's status line, the ROADMAP's rows, the annotated tag.
- **The next point release (N-126), five places in use with the two reads:**
  - `seedoff` (fresh Claude engineer, `.worktrees/tester`, branch `seedoff` at
    `e8ed997d`): `seedoff-brief.md`.
  - `exact2a` (the engineer of `exact2`, `.worktrees/v015`): the first head `be062280`
    merged with `main`, then its runs; `exact2-filter-answers.md` has why the filter is
    held. Reviewer Z (`.worktrees/reviewB`) reads it when it is handed back and a place
    is free.
  - `step2` (`.worktrees/reviewA`): second round per `../2026-12-05/step2-round2-brief.md`,
    then a merge of `main` and its runs; then the architect's N-085 reading.
- **Waiting for a place:** the cause of the load-sensitive tests in
  `app/src/refresh/tests.rs` (N-125); `solid --help` prints the usage and exits; the
  words piece; `finalexact`; `edges2`; the import closure check (step2's ruling E).
- **Open with the owner, none blocking:** the npm cache folder left by the `patch` slip;
  whether a release check may share the machine; the architect's readings N-107 and
  N-109 to N-126; `measure` shelved; whether `docs/notes/` should be ignored by git;
  whether the tag `v0.34` stays.

## State at 01:52: review AB holds the tag (N-127); `seedoff` is the one thing in the way

- **Review AB, first hour (01:03 to 01:49): HELD.** `review-ab-final-tree.md`, with its 51
  parts of part 3b and its probes in `review-ab-work/`. The suppressed-seed wrong part is
  new since v0.34 (built from the tag: right in 13 of 13), brought by `cpaxis`
  (`c84ea8e3`, the `Solid::Placed` arm of `Repeat::feature`). Everything else it ran held:
  review N's five parts and review R's chain at their hand figures, 21 files round-tripped,
  Trim's receipts, Delete on counted Hole rows, four exits of Circular Pattern.
- **Its three rule breaks, told to the owner:** three runs on a stale build (re-run on the
  candidate; only the re-runs are reported); one Save pressed on an Untitled document
  ("Save cancelled", nothing written that it can find); twice a stuck probe ended with
  TaskStop, which ended the hidden app it had started without `quit`. The rules were
  restated to it with a check for each.
- **AB's second hour** (resumed at about 01:55, due 03:00): the parts it did not run (most
  of part 2, part 4, the rest of part 1), appended to its report under "Second hour".
- **`seedoff`** (`seedoff-brief.md`, `seedoff-cause-and-ruling.md`): told at about 01:53
  that it holds the tag, with AB's bisect, cases and files, and the ruling that both sides
  of the seam say it (N-127).
- **Unchanged:** by-hand 10 (due 03:00), `exact2a` (merging `main`, then its runs),
  `step2` (second round). Waiting for a place: `refreshflake-brief.md`; reviewer Z for
  `exact2a`.
- **The changelog** says "in work, not tagged" again, names the holder in true words, and
  has the Right-plane bullet once.

## State at 01:55: by-hand 10 is in (19, 20, 13); its two wrong numbers are being checked against v0.34

- **By-hand session 10** (01:03 to 01:51, on the candidate's frozen build):
  `by-hand-10/by-hand-10.md` with 22 parts and 50 pictures. Three parts finished, about
  40 volumes at their hand figures, every unedited save the same bytes, Undo and Redo
  always whole, crash recovery works, every Delete bar counted right. No loss of work.
  Marks 19/25, 20/25, 13/20 (session 9: 21, 21, 14). Its worst: a redrawn sketch line, or
  "Delete Union 1 only", fails later sketches with "... edge is gone" while the edge is
  on screen; a 2 mm boss fillet refused on a part drawn wholly in the app (the changelog's
  "every size" was narrowed and the case added to the known problem); Circular Pattern
  refuses a round face that a later feature split; a Tangent refused as redundant that is
  not; the Edges panel's length (60.829 for 121.66); Through All writes 23119.999 for 23120.
  It could not write `report.md` and its STEP export from the command line was refused by
  the session's permission check twice; it did not work round either, so no STEP figures.
- **Triage** (`triage-10-brief.md`, a fresh Claude engineer, read-only, `.worktrees/v017`,
  due about 75 minutes after 01:55): for the Through All digit, the Edges length and the
  false "redundant", whether v0.34 (built from the tag) has each, the first build that
  does, and the cause. N-125 then says whether either number holds the tag beside
  `seedoff`.
- **Five places:** AB's second hour, `seedoff`, `exact2a`, `step2`, the triage.
  `exact2a`'s engineer was asked to try the session's `link-r2-fails.solid` on its head.

## State at 02:02: AB's second hour found nothing more that holds; `refreshflake` started

- **Review AB, second hour (01:51 to 02:01):** appended to `review-ab-final-tree.md`;
  parts, probes and logs in `review-ab-work/`. The loss-of-work replays held (a tool
  body's face then Delete; Plane with a face picked, left two ways; Revolve and Revolve
  Cut left three ways each; Edges open with another row pressed; "Delete Union 1 only" at
  its hand figure 56640; a size typed during a rebuild). Two new parts at their hand
  figures (72026.542, 75523.887, 55995.752), each out to STEP and back at the same volume.
  Small: a Trim receipt that says a pair of lines twice; one left-out copy given two true
  reasons on two rebuilds; Undo of a sketch edit gives back the sketch but not the file's
  id counters (v0.34 the same). Not run: the lever as a new part; a recent file while a
  tool waits; Use Pick; the plate's repair after "only"; one file with everything new.
- **So the tag waits for `seedoff`**, and for the triage's answer on by-hand 10's two
  numbers. AB replays its 37 cases on `seedoff` when it is handed back.
- **`refreshflake`** (fresh Claude engineer, `.worktrees/v018`, branch `refreshflake` at
  `41359b2f`): `refreshflake-brief.md`.
- **Five places:** `seedoff`, `exact2a`, `step2`, the triage, `refreshflake`.

## State at 02:21: two repairs hold the tag (`seedoff`, `through1`); the red test's cause is the program's (N-128)

- **Triage of by-hand 10's numbers** (`triage-10.md`, probes in `triage-10-work/`):
  Through All's wrong body is this release's own (`digits3`): it holds the tag. The Edges
  length and the false "redundant" Tangent are in v0.34: listed in the changelog.
- **`through1`** (`through1-brief.md`): the triage's engineer, resumed as the repair's
  engineer, `.worktrees/v017`, branch `through1` at `bb8a5145`.
- **`seedoff`**: the engine could not tell its own seed's feature; ruled that the model
  hands the chain's seed id down beside the owner and the engine repeats under a placement
  only that seed's feature, with a test of each side holding the fault alone.
- **`refreshflake`** (`refreshflake-cause.md`): the first test fails by the order of two
  answers, and the line is `delete4`'s. Repair ruled under an all-orders invariant; joins
  v0.34.1 if Clean in time.
- **Five places:** `seedoff`, `through1`, `refreshflake`, `exact2a`, `step2`. Reviewer AB
  replays `seedoff` when it is handed back; a reviewer for `through1` and `refreshflake`
  is to be named then; reviewer Z waits for `exact2a`.

## State at 03:52: `through1`, `refreshflake` and `step2` handed back; two reviews running

- **`through1`** handed back "Yes" at `5cae727f` (`through1-handback.md`; the engine
  change and the kept kernel case read by me): in review AC (`review-ac-brief.md`, a
  fresh Claude reviewer, `.worktrees/fixhist` detached at the head, report
  `S/reviewAC/review-ac-through1.md`).
- **`refreshflake`** handed back "Yes, after review" at `1163069b`
  (`refreshflake-handback.md`; the product side read by me): in review AD
  (`review-ad-brief.md`, a fresh Claude reviewer, `.worktrees/audit` detached at the
  head, report `S/reviewAD/review-ad-refreshflake.md`).
- **`step2`**, second round, handed back at `c0f91bf0` (`step2-handback-2.md`): the
  kernel change read by me, the departure from ruling A accepted, the kernel's own tests
  2589 passed with the same names as `main`'s. Waits for a reviewer's place (v0.34.2)
  and the volumes table on the merged tree.
- **Still at work:** `seedoff` (head `d87e5bde` at 03:21, on its closing runs),
  `exact2a` (head `798c311f`, on its runs). Reviewer AB replays `seedoff` when it is
  handed back.
- **Places:** `seedoff`, `exact2a`, review AC, review AD: four; the fifth is kept for
  `seedoff`'s review.

## State at 04:00: all four branches handed back; four reviews running; N-129

- **`seedoff`** handed back "Yes" at `d87e5bde` (`seedoff-handback.md`, with my reading
  of its product side): reviewer AB (who found the fault, wrote none of the repair)
  replays its 37 cases on it in `.worktrees/v016`; report
  `S/reviewAB/review-ab-seedoff.md`. Also asked: the middle case at v0.34, the candidate
  and the branch (a change of what an old file builds, for the changelog), and the route
  of a seed that fails.
- **`step2`** in review AE (`review-ae-brief.md`, a fresh Claude reviewer,
  `.worktrees/v019` detached at `c0f91bf0`, report `S/reviewAE/review-ae-step2.md`).
- **`through1`** in review AC, **`refreshflake`** in review AD (as above).
- **`exact2a`**: its engineer is still on its runs (head `798c311f`).
- **N-129** recorded: the STEP seam's rule for an edge used once (my ruling A corrected);
  one repeat rule with no exception by depth or route; v0.34.1 unchanged.
- **Trial merges in memory:** one conflict among all the waiting branches, two `mod`
  lines in `app/src/refresh/tests.rs` (`seedoff` with `refreshflake`): both kept.
- **Places:** five in use (reviews AB, AC, AD, AE; `exact2a`). Nothing new starts.
- **Next, in order:** AC and AB clean → merge `through1` and `seedoff` (and
  `refreshflake` if AD is clean by then) → the merged-tree check (`S/run/merge-check.sh`:
  the whole suite, every demo; `tools/gate/volumes.sh`, 41 lines) → the release check
  alone (`S/run/gate5.sh`, the other workers paused) → changelog, README, ROADMAP, the
  eighth grade, the tag `v0.34.1`.

## State at 04:09: `exact2a` handed back; five reviews running

- **`exact2a`** handed back "Yes" at `798c311f` (`exact2a-handback.md`, with my reading:
  a program change after the merge that settles an edit twice, a loosened expectation of
  one of `trim2`'s tests, the link's R2 fillet 0.007 mm3 from its hand figure): reviewer
  Z's second part (`review-z2-brief.md`, `.worktrees/reviewB` detached at the head,
  report `S/reviewZ/review-z2-exact2a.md`). For v0.34.2.
- **Places:** five, all reviews: AB (`seedoff`), AC (`through1`), AD (`refreshflake`),
  AE (`step2`), Z (`exact2a`). No engineer is at work; nothing new starts (N-101).

## State at 04:49: two reviews back (AC, AD); N-130

- **`through1`**: review AC clean (`review-ac-through1.md`), but `opens_as_main` is red
  on `5cae727f` (found by me: two fixtures under a folder `trim2`'s record covers). Back
  with its engineer since 04:44 for one short round; then reviewer AC reads the delta.
- **`refreshflake`**: review AD (`review-ad-refreshflake.md`): the repairs hold; a
  two-part fault that `main` has. Merges as it is with the tag (N-130). Its follow-up
  `refreshflake2` (`refreshflake2-brief.md`, `.worktrees/v018`, the same engineer) is
  for v0.34.2.
- **Still out:** review AB (`seedoff`), review AE (`step2`), review Z2 (`exact2a`).
- **Places:** five (AB, AE, Z; the engineers of `through1` and `refreshflake2`).
- **AGENTS.md** says now what "the tests of what it touched" means (N-130).
- **Plan for the merge:** when AB is clean and `through1`'s delta is read: merge
  `refreshflake`, `seedoff`, `through1` (the one conflict: two `mod` lines, both kept),
  the changelog's entries for the two that have none, one merged-tree check. If
  `through1` is not back by about 06:15, the check starts on the other two.

## State at 05:05: all five reviews back; five engineers on short rounds; N-131, N-132

- **For the tag:**
  - `through1`: with its engineer since 04:44 (fixtures out of a recorded folder, the
    whole model crate, the listed cells, words; told at 05:00 to merge `main` first);
    then reviewer AC reads the delta.
  - `seedoff`: review AB (`review-ab-seedoff.md`): the repair is right everywhere
    looked; four damaged fixtures hold it; with its engineer since 04:57 (merge `main`,
    delete the four, the whole model crate); then reviewer AB does the counts with each
    side out and the rest it had no time for.
  - `refreshflake` (`1163069b`): merges as it is (N-130).
- **For v0.34.2:** `step2` reviewed clean (AE), its engineer on a small round of words;
  `exact2a` not clean (Z2): its engineer on the settle's place and cost
  (`exact2a-round2-brief.md`, N-132); `refreshflake2` with its engineer.
- **My mistake, put right:** four damaged files of review AB were tracked as `.solid`
  in the notes from 02:02 to 04:56 and made `every_tracked_part_round_trips` red on
  `main`'s tree (N-131); renamed at `4a448afd`; green with a current build; the check
  is now a step in AGENTS.md.
- **Places:** five engineers (`through1`, `seedoff`, `refreshflake2`, `step2`,
  `exact2a`). Reviewers AC and AB take the places of the first two as they hand back.

## State at 05:56: `refreshflake` merged; the two holders in their last reads

- **`main` is at the merge of `refreshflake`** (`e4eb3361`, with its changelog entry and
  the two-part case under known problems). Not yet run whole on the merged tree: its
  program is the branch's (no program change on `main` since the branch's base).
- **`through1`** handed back at `f272e0cd` (fixtures out of the recorded folder; the
  listed cells assert; the pocket part put back; `volumes.txt` is 39 lines again):
  reviewer AC reads the delta (25 minutes from about 05:57).
- **`seedoff`** handed back at `ba400d1d` (four damaged fixtures deleted; model 807,
  engine 447): reviewer AB does its own counts with each side out and the rest (50
  minutes from about 05:49).
- **Standing still for the tag's runs** (told 05:50: single tests only): the engineers
  of `refreshflake2` and `step2` (words); `exact2a`'s engineer has handed back
  "standing still at `8ba5e650`" with its whole runs owed (`exact2a-handback-2.md`).
- **The merge, when both reads are clean:** `seedoff` (conflict: two `mod` lines in
  `app/src/refresh/tests.rs`, both kept), `through1` (conflict: CHANGELOG.md, two
  sections before "Known problems", both kept in the order they land), the changelog's
  entry for `seedoff` (`S/drafts/changelog-seedoff.md`), the two "Holds the tag"
  bullets out. Then a short check of the tests that integration can break, and **the
  release check alone on that tree** (`S/run/gate5.sh`: every demo, the whole suite,
  the solver comparison, the volumes: it is the merged-tree check too), every other
  worker told to stand still first.

## State at 06:23: `through1` merged; a short check of the merged tree passed

- **`main` holds the candidate, `refreshflake` (`e4eb3361`) and `through1`
  (`6aac8fbc`; reviewer AC's delta read clean, appended to `review-ac-through1.md`).**
- **A short check on `fd6117cc`** (the main checkout, 06:13 to 06:23, by
  `S/precheck-6aac8fbc.out`): every target built, no warnings; `opens_as_main` 3,
  `sketch_file_roundtrip` 6, `worker_snapshots` 2, `through_ends` 2 (271 s),
  `up_to_next` 15, the app's `refresh::` tests 43; none failed. It is not the whole
  suite: the release check runs that.
- **Waiting for:** reviewer AB's last read of `seedoff` (`ba400d1d`), then its merge
  and the release check alone.
- **Standing still with runs owed:** `exact2a` (`8ba5e650`), `step2`'s words
  (`b2344071`, `step2-handback-3.md`); `refreshflake2`'s engineer on single tests.

## State at 06:35: all three merged; the release check of v0.34.1 is running alone

- **`main` holds the candidate and the three repairs**: `refreshflake` (`e4eb3361`),
  `through1` (`6aac8fbc`), `seedoff` (`416a3408`; reviewer AB's second read clean,
  appended to `review-ab-seedoff.md`). Then `0e5072fc` (one unused import out of
  `crates/model/tests/seed_off.rs`: the only warning of the merged tree) and
  `081a57b0` (the changelog's known problem on two failing parts, widened).
- **A short check on `416a3408`** (06:26 to 06:34, `S/precheck-416a3408.out`): every
  target built; `opens_as_main` 3, `sketch_file_roundtrip` 6, `worker_snapshots` 2,
  `seed_off` 13, the app's `refresh::` 44 and `circular_axis` 9; none failed.
- **The release check** (`S/run/gate5.sh v0.34.1-tag v0.34 4`, in `.worktrees/gate` at
  `081a57b0`) started at 06:35 with nothing else building or running; about 100 minutes.
  Its output: `S/gate/v0.34.1-tag.out`. It is the whole suite and every demo on the
  merged tree as well (N-103).
- **Standing still until it ends** (each has handed back with its runs owed):
  `exact2a` at `8ba5e650`, `step2` at `b2344071` (`step2-handback-3.md`),
  `refreshflake2` at `d5f4a9bd` (`refreshflake2-handback.md`). After it: "go on" to
  the three, one whole run at a time each.
- **After a pass:** the changelog's paragraph on the hold and the check
  (`S/drafts/changelog-tag-0341.md`), the eighth grade, the header, the README's status
  line, the roadmap's row, the decision's row, the tag `v0.34.1`.

## State at 06:51: the release check is running; what is ready for after it

- **The release check** (`S/gate/v0.34.1-tag.out`, on `081a57b0`) started at 06:35,
  alone; due about 08:10. Nothing else builds or runs.
- **Ready to apply on a pass:** `S/run/tag-0341-words.py` (the changelog's header, the
  paragraph on the hold from `S/drafts/changelog-tag-0341.md`, the eighth grade from
  `S/drafts/changelog-grade-0341.md`: 75 of 100 as drafted (19, 20, 13, 16, 7), the
  README's status, the roadmap's rows, decision N-133 from `S/drafts/n133.txt`), each
  replacement checked to match once. Then `opens_as_main` and `sketch_file_roundtrip`
  once more, the tag, a frozen copy of the tag's binaries, "go on" to the three
  engineers.
- **Briefs drafted, with places still to fill (`@...@`), saved here as drafts:**
  `by-hand-11-brief.md` (a designer on the tag: the three repairs on the window, two
  new parts; its folder `S/tester11` is set up), `refgone-triage-brief.md` (why a
  sketch calls an edge "gone" that is on the screen: by-hand 10's worst finding,
  diagnosis only), `step3-brief.md` (the kernel's fitted edges; waits for a place).
- **Two read-only surveys back** (they ran nothing): `merge-result-survey.md` (how
  Extrude chooses between a new part and joining one: for v0.35) and
  `step3-kernel-survey.md` (a fillet's side cut is fitted to 4e-5 mm, a boolean's to
  5e-6, the STEP file states 1e-5).
- **My reading of `refreshflake2`'s program change** (`git diff 1163069b d5f4a9bd`):
  the direction is right (the failing parts' sentences are made from the state, by
  part, in the tree's order); still done on strings: `part_sentences` splits each
  sentence on ". " and drops or joins one that another part has said,
  `refresh_part_sentences` replaces text inside the status label, the rows are put in
  order by their addresses, and a hash of the state decides whether to make the
  sentences again. Each is a probe for its reviewer (a name or a message that holds
  ". "; two parts with the same sentence and nothing before it; the old text twice in
  the label; a state the hash leaves out).

## State at 08:30: `v0.34.1` is tagged; five places on v0.34.2

**The release check** of the merged tree `081a57b0` ran alone from 06:35 to 08:27 and
passed: 34 of 34 demos, 2335 tests and none failed (8 ignored), 4 of 4 extra runs of
v0.34's demo, the solver comparison 809, 39 volumes as recorded, nothing left running
(`release-check-v0.34.1-tag.txt`). `opens_as_main` (3) and `sketch_file_roundtrip` (6)
passed once more on the final tree. **The tag `v0.34.1`** is on `a756a38f` (words only
after the checked tree: the changelog's paragraph on the hold, the eighth grade, the
README's status, the roadmap's rows, decision N-133). **The eighth grade: 75 of 100**
(19, 20, 13, 16, 7). A frozen build of the tag is in the scratchpad under
`main-bin-v0.34.1/`. `main` is at `46549ded`: the tag plus the changelog's heading for
v0.34.2.

**Running since 08:30, five places** (N-096):

| What | Who | Where | Owed |
| --- | --- | --- | --- |
| `exact2a` (the settle of a sketch, N-132) | engineer `aab6fa6ab45807002` | `.worktrees/v015`, from `8ba5e650` | merge `main`; engine, model plain and with the comparison, app, volumes, sketch demos; my five questions. Then reviewer Z (`ac89de48a37c80db8`) reads the round |
| `step2` (the STEP seam; the export's words) | engineer `a9c9ed3f97b0655ce` | `.worktrees/reviewA`, from `b2344071` | merge `main` with `vendor/` unchanged; engine, app, volumes, the exporting demos; the list of changed sentences. Then reviewer AE (`a666287dcf801bb80`) reads the words round, and I read the volumes |
| `refreshflake2` (two failing parts) | engineer `abcfc2addadec10bd` | `.worktrees/v018`, from `d5f4a9bd` | merge `main`; my four questions on the handling of text (a full stop in a name, the same sentence in two parts, the old text twice in the label, what the stamp leaves out); the order tables, app, 11 demos. Then reviewer AD (`ac68215f28af8ef2b`). Third round on this class: a "No" sends the whole to a fresh engineer (N-103) |
| By-hand session 11, on the tag | tester `a56daf917a21d493a` | scratch `tester11/`, reads `.worktrees/v016` (at the tag) | `by-hand-11-brief.md`; report in `tester11/report.md` |
| `refgone`, diagnosis only | engineer `a22e52ff0dbc17ed4` | scratch `refgone/`, `.worktrees/fixhist` (at the tag) | `refgone-triage-brief.md`; report in `refgone/refgone-triage.md`; then my ruling, then the repair on a branch of its own |

**Waiting for a place:** `step3` (`step3-brief.md`; the kernel's fitted edge where a
fillet meets a side face); the filter of a refusal's list on `exact2`; a Circular
Pattern's axis on a split face; the false "redundant" Tangent; the Edges panel's length.
**Mine while they run:** the interface of v0.35's one new command (an Extrude that joins
the part it stands on), from `merge-result-survey.md`; it starts when v0.34.2's reviews
are clean.

## State at 09:06: the diagnosis of the edge called gone is back (N-135); `step2` in its second read; N-134

- **`refgone`**: the read-only diagnosis came back at 09:00 (`refgone-triage.md`): one
  rule behind the designer's three cases (the faces at an edge's ends are a condition of
  finding it again), case 1 older than v0.34, cases 2 and 3 this batch's since
  `fillet2`'s split-junction names; over 71 everyday edits 811 references survive, 75
  are rightly gone and 31 are called gone while exactly one edge between the same faces
  is there. **Decision N-135** is my rule for the repair (the ends are evidence, and
  only where the end's face is one its feature still makes); the same engineer
  (`a22e52ff0dbc17ed4`) builds it on the branch `refgone` in `.worktrees/fixhist`
  (`refgone-brief.md`).
- **`step2`** handed back on its merged head `d66ba971` (`step2-handback-4.md`, with my
  reading: the kernel diff is the one I read, the volumes table on the merged head is 39
  as recorded; my sentence that no repair of the tag touches `vendor/` was wrong).
  Reviewer AE (`a666287dcf801bb80`, `.worktrees/v019` at `d66ba971`) reads the words
  round; report `S/reviewAE/review-ae-step2-second.md`. On "Clean" it merges.
- **Decision N-134**: the rule of v0.35's one new command (a boss joins the part it
  meets, by the one rule a cut uses); brief drafted, `join1-brief.md`. Not started.
- **Still out:** `exact2a` and `refreshflake2` (engineers on their runs), by-hand
  session 11.
- **Places:** five (`exact2a`, `refreshflake2`, `refgone`, review AE, by-hand 11).

## State at 09:24: `step2` merged; by-hand 11 back (22, 21, 13); `step3` and `sketch9` started; N-136

- **`step2` is merged** (`5309ecaf`) after review AE's second read came back Clean
  (`review-ae-step2-second.md`). The merged program is the reviewed head's (no diff
  outside `docs/`). A frozen build of that tree: `main-bin-5309ecaf/` in the scratchpad.
- **By-hand session 11** on the tag came back at 09:19 (`by-hand-11/`): 22, 21, 13; the
  three repairs hold; a hinge leaf and a stepped shaft finished. Its parts open on
  `main` (`every_tracked_part_round_trips` run before the commit). The changelog's entry
  for v0.34.1 has a block "Used by hand after the tag". **Decision N-136** sorts what it
  found: the grade of record stays 75 (79 on these marks); `sketch9` started;
  "Showing X" to `refreshflake2`; Reverse Direction into `join1` (N-134, point 8);
  `smalls1` waits; the candidates for the next new command.
- **Running, five places:**

| What | Who | Where |
| --- | --- | --- |
| `exact2a` (runs owed, five questions) | engineer `aab6fa6ab45807002` | `.worktrees/v015` |
| `refreshflake2` (five questions, runs owed) | engineer `abcfc2addadec10bd` | `.worktrees/v018` |
| `refgone`, the repair (N-135; `refgone-brief.md`) | engineer `a22e52ff0dbc17ed4` | `.worktrees/fixhist`, branch `refgone` |
| `step3`, the kernel's fitted edge (`step3-brief.md`) | engineer `a16659858ed7c886b` | `.worktrees/v019`, branch `step3` |
| `sketch9`, typed chains and silent clicks (`sketch9-brief.md`) | engineer `a6154529684dc7a35` | `.worktrees/tester`, branch `sketch9` |

- **Reviewers when the hand-backs come:** Z (`ac89de48a37c80db8`, `.worktrees/reviewB`)
  for `exact2a`; AD (`ac68215f28af8ef2b`, `.worktrees/audit`) for `refreshflake2`; a
  fresh reviewer each for `refgone`, `sketch9` and `step3` (its kernel commits are read
  by me, N-085). A reviewer takes the place its engineer leaves.
- **Not started:** `join1` (v0.35; when v0.34.2's reviews are clean), `smalls1`.

## State at 11:34: `refreshflake2` merged with its claim said exactly (N-137); `status1` started; `step3` back with a ruling (N-138)

- **`sketch9`**, round 1: handed back, read by reviewer AF: Clean with two findings
  (`sketch9-handback.md`, `review-af-sketch9.md`). Round 2 was sent at about 11:05
  (`sketch9-round2.md`): a typed segment is square within the Line tool's pixel reach or
  2 degrees, whichever is wider, with a cue; a direction is added only where the sketch
  loses a freedom by it; two tests repaired. AF reads the delta when it comes.
- **`refreshflake2`**: its round on text was handed back (`refreshflake2-handback-2.md`)
  and read by reviewer AD: **Not clean, and nothing worse than `main`**
  (`review-ad-refreshflake2.md`). The reported cases are repaired; across edits the
  status is not a function of the state (a part that was already failing and is not
  rebuilt goes unsaid; "every other feature is built" beside a suppressed row), on
  `main` too. **Merged** (`5fd43c5a`) with its changelog piece renamed to what it holds
  and five things listed as still open. On the merged tree, run by me in the `gate`
  worktree: the app's whole test crate 945 passed, 0 failed, 2 ignored; the model's
  `opens_as_main` 3 and `sketch_file_roundtrip` 6 (`precheck-5fd43c5a.out` in the
  scratchpad).
- **Decision N-137**: the status is the receipt, then the health, then the notices; the
  health is made anew at every take from the state of every part by the function that
  marks the tree. Third round on one class, so it goes to a fresh engineer:
  **`status1`** (`status1-brief.md`), started at 11:33.
- **`step3`** handed back **No** (`step3-handback.md`): the cause is shown (the fillet's
  cut by the extended side face, fitted to 4e-5 mm); the change repairs the link and
  the lever but one kernel test changes its answer and 1400 cells of the table of
  tangent ends get a tighter curve. I read both kernel commits (N-085). **Decision
  N-138**: the trace keeps upstream's tolerance; the step that measures after the fit
  holds each span to the kernel's approximation tolerance. Sent back to the same
  engineer at 11:33 (round 2 on this branch; about two and a half hours).
- **Running, five places:**

| What | Who | Where |
| --- | --- | --- |
| `exact2a` (runs owed, five questions; since 08:30) | engineer `aab6fa6ab45807002` | `.worktrees/v015` |
| `refgone`, the repair (N-135; since 09:06) | engineer `a22e52ff0dbc17ed4` | `.worktrees/fixhist`, branch `refgone` |
| `step3`, round 2 (N-138) | engineer `a16659858ed7c886b` | `.worktrees/v019`, branch `step3` |
| `sketch9`, round 2 | engineer `a6154529684dc7a35` | `.worktrees/tester`, branch `sketch9` |
| `status1` (N-137; `status1-brief.md`) | engineer `a349875a26b274747` | `.worktrees/v018`, branch `status1` |

- **Reviewers when the hand-backs come:** Z (`ac89de48a37c80db8`, `.worktrees/reviewB`)
  for `exact2a`; AF (`a5d80eb556306b0e9`, `.worktrees/v017`) for `sketch9`'s delta; a
  fresh reviewer each for `refgone`, `status1` and the rest of `step3` (its kernel
  commits are read by me). A reviewer takes the place its engineer leaves.
- **Worktrees free:** `audit` (AD's, done), `reviewA` (`step2`, merged), `v016` (at the
  tag). `gate` is at `5fd43c5a`.
- **Not started:** `join1` (v0.35; when v0.34.2's reviews are clean), `smalls1`.

## State at 12:39: `sketch9` in its second read; `step3` in its third round (N-141); N-139, N-140; briefs drafted

- **`sketch9`**: round 2 came back Yes with one thing left that could not merge (a cue
  that said "horizontal" before a click that landed off the axis). **Decision N-140**
  (the cue says what the next act would make); round 3 came back Yes at `e6ddb809`
  (`sketch9-handback-2.md`, `sketch9-round3.md`, `sketch9-handback-3.md`): 952 app tests
  and the 25 sketch demos, by the engineer. **Reviewer AF reads rounds 2 and 3 together**
  (`review-af-brief-2.md`), in the place the engineer left.
- **`step3`**: round 2 came back No on one kernel test (`step3-handback-2.md`): with only
  the fit refined, the gate that says "no room" cannot solve on the corner's seam and
  the refusal changes its kind. I read both kernel commits (N-085). **Decision N-141**:
  every caller is held to the kernel's tolerance but that one seam; the gate's weakness
  is kept as fault 7; a stray `vendor/csg_brep/Cargo.lock` comes out; three lines of the
  volumes table are recorded again in a commit of their own. Round 3 with the same
  engineer (a fourth would go to a fresh one), about two and a half hours.
- **`status1`** got an addition (**decision N-139**: a notice is said when the edit
  changed what it says), kept at the end of `status1-brief.md`.
- **Drafted for what comes next:** `smalls1-brief.md` (six small ones of by-hand 11; no
  place yet), `review-ag-brief.md` (for `refgone`'s hand-back; `@HEAD@` and `@CLAIMS@` to
  fill; worktree `audit`, scratch `reviewAG`).
- **Running, five places:**

| What | Who | Where |
| --- | --- | --- |
| `exact2a` (runs owed, five questions; since 08:30) | engineer `aab6fa6ab45807002` | `.worktrees/v015` |
| `refgone`, the repair (N-135; since 09:06) | engineer `a22e52ff0dbc17ed4` | `.worktrees/fixhist`, branch `refgone` |
| `step3`, round 3 (N-141) | engineer `a16659858ed7c886b` | `.worktrees/v019`, branch `step3` |
| `status1` (N-137, N-139; since 11:33) | engineer `a349875a26b274747` | `.worktrees/v018`, branch `status1` |
| review AF, second read of `sketch9` | reviewer `a5d80eb556306b0e9` | `.worktrees/v017` at `e6ddb809` |

- `sketch9`'s engineer (`a6154529684dc7a35`, `.worktrees/tester`) is idle until AF
  reports. Decisions run to N-141.

## State at 12:51: `refgone` in its round 2 (N-142); `exact2a` back Yes and in review Z's third read

- **`refgone`** handed back No with one ruling asked (`refgone-handback.md`): N-135 as
  written refused the designer's third case (a boss's rim that became a whole circle),
  and Fillet 1's two halves still said "has split". I read `edge_match.rs` on the
  branch. **Decision N-142**: a closed rim between a plane and a cylinder, cone or
  sphere is the whole curve; a row's references are resolved together; Delete's bar
  follows the rule. Round 2 with the same engineer (`refgone-round2.md`), about two and
  a half hours. `review-ag-brief.md` gets the two additions' hazards when the head
  comes.
- **`exact2a`** handed back Yes at `3fbb9351` (`exact2a-handback-3.md`): engine 449,
  model 817 plain and with the comparison, app 941, volumes 39, 30 demos, on a head
  that holds `main` as of `46549ded`. **Reviewer Z's third read** (`review-z3-brief.md`)
  includes the model's two file tests on the tree trial-merged with today's `main`
  (N-130).
- **Running, five places:**

| What | Who | Where |
| --- | --- | --- |
| `refgone`, round 2 (N-142) | engineer `a22e52ff0dbc17ed4` | `.worktrees/fixhist`, branch `refgone` |
| `step3`, round 3 (N-141) | engineer `a16659858ed7c886b` | `.worktrees/v019`, branch `step3` |
| `status1` (N-137, N-139; since 11:33) | engineer `a349875a26b274747` | `.worktrees/v018`, branch `status1` |
| review AF, second read of `sketch9` | reviewer `a5d80eb556306b0e9` | `.worktrees/v017` at `e6ddb809` |
| review Z, third read of `exact2a` | reviewer `ac89de48a37c80db8` | `.worktrees/reviewB` at `3fbb9351` |

- Idle until their reviews report: `exact2a`'s engineer (`aab6fa6ab45807002`,
  `.worktrees/v015`), `sketch9`'s (`a6154529684dc7a35`, `.worktrees/tester`).
- **When two or more branches are clean at once** they are integrated on one branch by
  one engineer with every side's tests run on it (N-069), then the release check runs
  alone. Decisions run to N-142.

## State at 13:01: `sketch9` not clean after its second read (N-144), to a fresh engineer; N-143 on `refgone`

- **`sketch9`**: review AF's second read is **Not clean** (`review-af-sketch9-2.md`, its
  five parts in `review-af-2-parts/`, each checked to open on `main` before the
  commit). Its first two findings are repaired and hold. New: with "20 45" typed the cue
  says "horizontal" and a line at 45 degrees is made; with "50" typed the status says
  the pointer's 30 mm; and a typed chain of 20 closed in the channel's large sketch
  takes 150 s against 8 s on `main` (k + 1 inspections for k directions). **Decision
  N-144**: one function makes the segment the next act would make and the preview and
  status are drawn from it; a direction is tried only where the segment's far end is
  tied to something already there. Past the third round, so a **fresh engineer,
  `sketch9b`** (`sketch9b-brief.md`), on the same branch in `.worktrees/tester`, about
  three hours.
- **`refgone`**: its engineer probed the body before building N-142's second point and
  showed it answers a case that does not exist (Fillet 1 has one pick with two
  candidates). **Decision N-143**: that point is withdrawn; among candidates the ends
  leave standing, the one on which the pick's stored click lies is the edge. The
  addition is at the end of `refgone-round2.md`.
- Seen by AF on the way, not `sketch9`'s: an outline that touches itself at its own
  corners is accepted (on `main` too) and features after it fail with words: to the
  solver's engineer after `exact2a`, and into the changelog's known problems.
- **Running, five places:**

| What | Who | Where |
| --- | --- | --- |
| `refgone`, round 2 (N-142, N-143) | engineer `a22e52ff0dbc17ed4` | `.worktrees/fixhist`, branch `refgone` |
| `step3`, round 3 (N-141) | engineer `a16659858ed7c886b` | `.worktrees/v019`, branch `step3` |
| `status1` (N-137, N-139; since 11:33) | engineer `a349875a26b274747` | `.worktrees/v018`, branch `status1` |
| `sketch9b` (N-144; since 13:01) | engineer `af9029c57537ab25d` | `.worktrees/tester`, branch `sketch9` |
| review Z, third read of `exact2a` | reviewer `ac89de48a37c80db8` | `.worktrees/reviewB` at `3fbb9351` |

- Done and idle: `sketch9`'s first engineer (`a6154529684dc7a35`), reviewer AF
  (`a5d80eb556306b0e9`, `.worktrees/v017`; it reads `sketch9b`'s delta when it comes),
  `exact2a`'s engineer (`aab6fa6ab45807002`). Decisions run to N-144.

## State at 13:36: `exact2a` clean at its head, red on the trial merge by one fixture; N-145, N-146

- **`exact2a`**: review Z's third read (`review-z3-exact2a.md`): the head `3fbb9351` is
  clean. The tree trial-merged with today's `main` fails `every_tracked_part_round_trips`
  on `step2`'s fixture `crates/model/tests/step_seams/lever-firstround.solid` (saved by a
  build without the settle; its save moves 14 numbers by at most 7.50e-11 mm). Back to
  its engineer at 13:36: merge `main`, hold that file like the 12 moving cells, the
  model's, engine's and app's whole crates, volumes and the 30 sketch demos on the
  merged head. I read the delta (a merge and one entry) myself; then it merges.
- **`sketch9b`**: its engineer made the case against N-144's second rule before building
  (a line leaving a held arc tangent has a redundant direction though its far end is
  free). **Decision N-145**: untried only where the segment brings nothing but its
  join, its length and its direction. In work since 13:01.
- **`refgone`**: its engineer measured the stored clicks before fixing a tolerance: 393
  of 717 are stale (the part was resized after the pick). **Decision N-146**: N-143's
  click rule is withdrawn; case 1's Fillet 1 stays "has split" (one row, true, one
  re-pick); `redraw1` (a redrawn curve keeps its name) is listed in the roadmap as
  waiting for its design. N-142's points 1 and 3 go on.
- **Running, five places:**

| What | Who | Where |
| --- | --- | --- |
| `refgone`, round 2 (N-142 points 1 and 3, N-146) | engineer `a22e52ff0dbc17ed4` | `.worktrees/fixhist`, branch `refgone` |
| `step3`, round 3 (N-141) | engineer `a16659858ed7c886b` | `.worktrees/v019`, branch `step3` |
| `status1` (N-137, N-139; since 11:33) | engineer `a349875a26b274747` | `.worktrees/v018`, branch `status1` |
| `sketch9b` (N-144, N-145; since 13:01) | engineer `af9029c57537ab25d` | `.worktrees/tester`, branch `sketch9` |
| `exact2a`, the merge of `main` and its runs | engineer `aab6fa6ab45807002` | `.worktrees/v015`, branch `exact2a` |

- Idle: reviewers Z (`ac89de48a37c80db8`, `.worktrees/reviewB`) and AF
  (`a5d80eb556306b0e9`, `.worktrees/v017`); AF reads `sketch9b`'s delta. Decisions run
  to N-146.
- **For the integration (N-069):** once `exact2a` is in, a `.solid` fixture saved by a
  build without the settle and added under a folder the model's corpus tests read fails
  the bytes check. `step3`, `refgone` and `status1` each add fixtures.

## State at 14:36: `sketch9` back for a second round with its fresh engineer (N-147); four branches in their final runs

- **`sketch9`**: `sketch9b` came back Yes at `16472f76` (14:18; `sketch9b-handback.md`).
  Review AF's third read (`review-af-sketch9-3.md`, parts in `review-af-3-parts/`): the
  branch's repairs hold; three places left where the screen and the line differ. F3 is
  my ruling's and is worse than `main` for a designer who types a length and then
  clicks. **Decision N-147**: a size in the field is the size whichever act follows (a
  click makes what Return makes and empties the field); the tail and the snap marker
  come from the act's value (F1); the same for the other tools that read the field
  (F2), cut to a piece of its own if the box runs out. Round 2 sent at 14:36
  (`sketch9b-round2.md`), about two hours; then reviewer AF's delta read.
- **`refgone`**: code done at `737e129f` (`main` merged in); final runs to about 16:20
  (`refgone-round2.md`, the progress word). Then review AG from `review-ag-brief.md`.
- **`exact2a`**: its engineer merges `main`, holds `step2`'s fixture like the 12 moving
  cells and reruns; I read the delta and merge.
- **`step3`** round 3 (N-141) and **`status1`** (N-137, N-139): in their test runs.
- **Running, five places:**

| What | Who | Where |
| --- | --- | --- |
| `sketch9b`, round 2 (N-147; since 14:36) | engineer `af9029c57537ab25d` | `.worktrees/tester`, branch `sketch9` |
| `refgone`, round 2, final runs | engineer `a22e52ff0dbc17ed4` | `.worktrees/fixhist`, branch `refgone` |
| `step3`, round 3 | engineer `a16659858ed7c886b` | `.worktrees/v019`, branch `step3` |
| `status1` (since 11:33) | engineer `a349875a26b274747` | `.worktrees/v018`, branch `status1` |
| `exact2a`, the merge of `main` and its runs | engineer `aab6fa6ab45807002` | `.worktrees/v015`, branch `exact2a` |

- Idle: reviewers AF (`a5d80eb556306b0e9`, `.worktrees/v017` at `16472f76`) and Z
  (`ac89de48a37c80db8`, `.worktrees/reviewB`). Decisions run to N-147.
- This session's shell now starts in `.worktrees/tester` (a `cd` of mine carried): every
  command of mine uses absolute paths and `git -C` on the shared checkout, and cargo is
  run with `--manifest-path` and the runner given by its absolute path.

## State at 15:45: `sketch9` in a third short round (N-148); `step3` repairing one app test; three more in their runs

- **`sketch9`**: round 2 came back Yes at `bcbab7e7` (15:34, `sketch9b-handback-2.md`).
  Review AF's fourth read (`review-af-sketch9-4.md`, part in `review-af-4-parts/`): F1,
  F2, F3 repaired; one new fault of the branch's, D1 (a double click with a size typed
  folds a second segment back over the first; `main` ends the chain). **Decision N-148**:
  the second click of a double click ends the chain and makes nothing; Escape takes back
  the field's text before it ends the chain (D3); the status says where a typed size sets
  aside what a click would tie to (D2 stays). Round 3 sent at 15:45
  (`sketch9b-round3.md`), about an hour; then the reviewer's read of that delta.
- **`step3`**: round 3 back (`step3-handback-3.md`). My own read of its kernel commits
  (N-085) is done and in that note: the switch as ruled, 2589 kernel tests by the same
  names, three volume lines in their last digit. The app's crate was red on one test
  (the export test's cells used the changed lever as "a part that does not read back";
  the lever is now written): its engineer changes those cells (the lever exported whole;
  a part with a corner cut still over 1e-5 mm as the one left out) and then runs the
  app's crate, every demo and the volumes. Review AH's brief is drafted
  (`review-ah-brief.md`: fill `@HEAD@`, `@CLAIMS@`; worktree `reviewA`).
- **`refgone`** final runs (to about 16:20), **`status1`**, **`exact2a`** (merge of `main`
  and reruns): running.
- **Running, five places:**

| What | Who | Where |
| --- | --- | --- |
| `sketch9b`, round 3 (N-148) | engineer `af9029c57537ab25d` | `.worktrees/tester`, branch `sketch9` |
| `step3`, the export test and the last runs | engineer `a16659858ed7c886b` | `.worktrees/v019`, branch `step3` |
| `refgone`, round 2, final runs | engineer `a22e52ff0dbc17ed4` | `.worktrees/fixhist`, branch `refgone` |
| `status1` (since 11:33) | engineer `a349875a26b274747` | `.worktrees/v018`, branch `status1` |
| `exact2a`, the merge of `main` and its runs | engineer `aab6fa6ab45807002` | `.worktrees/v015`, branch `exact2a` |

- Idle: reviewers AF (`a5d80eb556306b0e9`, `.worktrees/v017` at `bcbab7e7`) and Z
  (`ac89de48a37c80db8`). Waiting for a place: review AG (`refgone`), review AH (`step3`),
  a reviewer for `status1`. Decisions run to N-148.

## State at 16:34: three reviews running (`sketch9`, `step3`, `refgone`); `status1` and `exact2a` in their runs

- **`sketch9`**: round 3 back Yes at `d491db9b` (16:28, `sketch9b-handback-3.md`): the
  double click by the event's own count, Escape, the typed size's sentence. Reviewer AF's
  fifth read is running (`review-af-brief-5.md`, about forty minutes). The trial merge
  with `main` is clean.
- **`step3`**: Yes at `594bfe5a` (`step3-handback-3.md`, last section): the app's export
  test repaired (the lever exported whole; a boss against a slanted wall as the part
  left out, its words asserted); app 952 and 0, 34 demos, 39 volumes as recorded. My
  N-085 read is in that note. **Review AH** started at 16:34 (`review-ah-brief.md`),
  about ninety minutes. The trial merge with `main` is clean.
- **`refgone`**: Yes at `334ce732` (`refgone-handback-2.md`): counts 803 found, 3 lost
  while there, 21 rightly gone; the designer's first case ends with one row asking for
  its pick. Owed, to go back with the review's findings in one round: the app's whole
  crate was not run (the reviewer runs it first); the Edges panel's status says "is
  gone" of an edge whose row says "has split". **Review AG** started at 16:34
  (`review-ag-brief.md`), about ninety minutes. The trial merge with `main` is clean.
- **Running, five places:**

| What | Who | Where |
| --- | --- | --- |
| Review AF, fifth read of `sketch9` | reviewer `a5d80eb556306b0e9` | `.worktrees/v017` at `d491db9b` |
| Review AH of `step3` | reviewer `ab5cc1f4b8aa42516` | `.worktrees/reviewA` at `594bfe5a` |
| Review AG of `refgone` | reviewer `addda5ce6282f97bb` | `.worktrees/audit` at `334ce732` |
| `status1` (since 11:33) | engineer `a349875a26b274747` | `.worktrees/v018`, branch `status1` |
| `exact2a`, the merge of `main` and its runs | engineer `aab6fa6ab45807002` | `.worktrees/v015`, branch `exact2a` |

- Idle engineers, each with its context: `sketch9b` (`af9029c57537ab25d`,
  `.worktrees/tester`), `step3` (`a16659858ed7c886b`, `.worktrees/v019`), `refgone`
  (`a22e52ff0dbc17ed4`, `.worktrees/fixhist`). Waiting for a place: a reviewer for
  `status1` when it comes back; `smalls1`. Decisions run to N-148.
- **At integration (N-069):** `sketch9`, `step3` and `refgone` each merge cleanly with
  `main` on their own; `exact2a` holds `step2`'s fixture by name; a `.solid` fixture
  saved by a build without the settle fails the bytes check once `exact2a` is in
  (`refgone` adds `crates/model/tests/refgone/`; `step3` makes its new part by commands).

## State at 16:40: `sketch9` to a fresh engineer (`sketch9c`, N-149); reviews AH and AG running

- **`sketch9`**: review AF's fifth read (`review-af-sketch9-5.md`, part in
  `review-af-5-parts/`): D1 and D3 hold; three narrow faults with one root (E1 a false
  sentence on the last corner; E2 a tie the cue does not say after a typed click; E3 two
  slow clicks fold a segment back, which `main` refuses). **Decision N-149** says the
  state whole (a blank click that has not left the reach of the last click makes
  nothing; the cue's tie is made anew by the click's own placement). To a **fresh
  engineer, `sketch9c`** (N-103: three rounds by `sketch9b`'s), started 16:40 from
  `sketch9c-brief.md`, about two hours, with a first word at thirty minutes on whether
  the rule holds against the code. Then reviewer AF's read of that delta.
- **Running, five places:**

| What | Who | Where |
| --- | --- | --- |
| `sketch9c` (N-149) | engineer `aecaea091ffab9bcf` | `.worktrees/tester`, branch `sketch9` at `d491db9b` |
| Review AH of `step3` (since 16:34) | reviewer `ab5cc1f4b8aa42516` | `.worktrees/reviewA` at `594bfe5a` |
| Review AG of `refgone` (since 16:34) | reviewer `addda5ce6282f97bb` | `.worktrees/audit` at `334ce732` |
| `status1` (since 11:33) | engineer `a349875a26b274747` | `.worktrees/v018`, branch `status1` |
| `exact2a`, the merge of `main` and its runs | engineer `aab6fa6ab45807002` | `.worktrees/v015`, branch `exact2a` |

- Idle, each with its context: reviewer AF (`a5d80eb556306b0e9`, `.worktrees/v017`);
  engineers `sketch9b` (`af9029c57537ab25d`), `step3` (`a16659858ed7c886b`), `refgone`
  (`a22e52ff0dbc17ed4`). Decisions run to N-149.

## State at 17:48: `exact2a` is in `main`; every branch still out merges `main` before its own merge

- **`exact2a` merged** (`1a6a9598`; `exact2a-handback-4.md`): review Z's third read was
  clean at its head; the engineer merged `main`, held `step2`'s
  `lever-firstround.solid` by name with its measured move (7.5e-11 mm, N-119's reason),
  and ran everything on that head (model 820 twice, engine 451, app 952, volumes 39,
  demos 30). The delta was a merge and one test list: read by me, no reviewer's round.
  On the merged tree the model's file tests gave 3 and 7 before the merge was committed.
- **What that does to the four still out** (trial merges against the new `main`):
  - `sketch9`: clean in git; its engineer merges `main` before its final runs (the solver
    under its ties and typed sizes changed) and gives the profile's volume and the
    channel's closing cost again.
  - `status1`: `CHANGELOG.md` only; its engineer merges `main` and makes its owed
    evidence on the merged head.
  - `refgone`: **a conflict with substance** in
    `crates/engine/src/part_reference/solve.rs` (both changed how a referring sketch is
    solved). To its engineer with the other side described: merge, say how the two
    compose (is the nearest piece chosen before or after the settle), the fixtures under
    the corpus, every run, the app's crate (owed). Review AG reads the head before the
    merge; its findings and the Edges status go back in one round after.
  - `step3`: `tools/gate/volumes.txt` (`exact2a` re-recorded seven lines, `step3`
    three, side by side). **Waits for a place**: its engineer merges `main`, keeps both
    sides' lines and runs `volumes.sh` on the merged tree; I compare the table (N-085).
- **`sketch9c`'s first word and N-150** (in `sketch9c-brief.md`): the rule of N-149 holds
  with four cells said; one function decides what a pointer snaps to (a read-only way to
  ask the view may be added in `crates/viewport`); my untested reading in N-149 was
  false on both builds and is recorded so.
- **`status1` handed back "No, not yet"** at `e104835c` (`status1-handback.md`): built as
  ruled, evidence owed (the app's crate and the demos on the final head, the table with
  each piece out, three window rows) and three changed expectations to be shown whole
  (the bushing's delete, Rebuild and a timed-out failure, v0.10's line). Then review AI
  (`review-ai-brief.md`, drafted; `.worktrees/v016` is free for it).
- **Running, five places:**

| What | Who | Where |
| --- | --- | --- |
| `sketch9c` (N-149, N-150; since 16:40) | engineer `aecaea091ffab9bcf` | `.worktrees/tester`, branch `sketch9` |
| Review AH of `step3` (since 16:34) | reviewer `ab5cc1f4b8aa42516` | `.worktrees/reviewA` at `594bfe5a` |
| Review AG of `refgone` (since 16:34) | reviewer `addda5ce6282f97bb` | `.worktrees/audit` at `334ce732` |
| `status1`, its evidence and the merge of `main` | engineer `a349875a26b274747` | `.worktrees/v018`, branch `status1` |
| `refgone`, the merge of `main` | engineer `a22e52ff0dbc17ed4` | `.worktrees/fixhist`, branch `refgone` |

- Idle, each with its context: reviewers AF (`a5d80eb556306b0e9`, `.worktrees/v017`) and
  Z (`ac89de48a37c80db8`); engineers `step3` (`a16659858ed7c886b`), `exact2a`
  (`aab6fa6ab45807002`, the solver's engineer for what waits: the exact2 filter, the
  false "redundant" Tangent, the self-touching outline, the channel's inspection cost,
  and the six evaluations of the lever's sketches in one build). Decisions run to N-150.
  `.worktrees/v015` (`exact2a`) is free once nothing more is asked of that branch.

## State at 18:02: review AH clean (`step3` to its merge of `main`); review AG not clean (`refgone`, N-151)

- **`step3`: review AH Clean** at `594bfe5a` (`review-ah-step3.md`, three parts in
  `review-ah-parts/`): each repair out gives the engineer's figures exactly; the two STEP
  files measured with the reviewer's own parser (4.266e-6 and 4.515e-6 mm). Three small
  items (two sentences of the known list; a corner round over a chamfer and a round left
  out of STEP on both builds, to be listed; the table's 4e-5 allowance keyed to the
  corner cut). Its engineer merges `main` (the volumes table: both sides' lines kept, not
  re-recorded, `volumes.sh` on the merged tree; I compare), does the three items and runs
  everything on the merged head. Then I read the delta and merge.
- **`refgone`: review AG Not clean** at `334ce732` (`review-ag-refgone.md`, ten parts in
  `review-ag-parts/`). **F1: a Fillet moves to the other piece of its edge without a
  word** when its far end's face was drawn again and its own piece is gone; `main`
  refuses. The fault is in my rule (N-135's silent end). **Decision N-151**: a silent end
  is excused only where the name's other end is found at a face where the edge's own face
  stops; otherwise "has changed its ends"; Delete's bar by the same reading (F2). To be
  checked before it is built: the engineer finishes the merge of `main`, then sends a
  first word with counts for three rules side by side (the head's, N-151's, no excuse at
  all). `refgone-round3.md` has the round. If N-151 gives back most of what N-135 won,
  the plain rule with `redraw1` brought forward is the better piece.
- **Running, four places** (one free; review AI of `status1` takes it when `status1`
  hands back):

| What | Who | Where |
| --- | --- | --- |
| `sketch9c` (N-149, N-150; since 16:40; merges `main` before its final runs) | engineer `aecaea091ffab9bcf` | `.worktrees/tester`, branch `sketch9` |
| `status1`, its evidence on a head that holds `main` | engineer `a349875a26b274747` | `.worktrees/v018`, branch `status1` |
| `refgone`, the merge of `main`, then the first word on N-151 | engineer `a22e52ff0dbc17ed4` | `.worktrees/fixhist`, branch `refgone` |
| `step3`, the merge of `main` and review AH's three items | engineer `a16659858ed7c886b` | `.worktrees/v019`, branch `step3` |

- Idle, each with its context: reviewers AG (`addda5ce6282f97bb`, `.worktrees/audit`,
  for the delta of `refgone`), AH (`ab5cc1f4b8aa42516`, `.worktrees/reviewA`), AF
  (`a5d80eb556306b0e9`, `.worktrees/v017`, for the delta of `sketch9`), Z. Decisions run
  to N-151.

## State at 18:45: `sketch9` in its sixth read; `step3` on its items under N-152

- **`sketch9`**: `sketch9c` handed back Yes at `9c843b31`, which holds `main`
  (`sketch9c-handback.md`): app 1006/0, 34 demos, the model's file tests 3 and 7, the
  designer's profile 49008.845 unchanged; the one function that decides a snap is the
  view's. Open: closing the channel sketch costs 24.4 s of CPU there and the new `main`
  was not measured. **Reviewer AF's sixth read** (`review-af-brief-6.md`) since 18:45.
- **`step3`**: merged `main` (`8db2deb3`; volumes as recorded with both sides' lines),
  then stopped on a finding of its own: **the kernel's answer to one fillet changes with
  where the body stands** (the same on `main`'s kernel). **Decision N-152**: fault 8, an
  ignored test as a commit of its own, listed in the changelog, not repaired in this
  batch (`step3-handback-4.md`). The engineer goes on with review AH's three items and
  the runs.
- **Running, four places** (the fifth is for review AI of `status1`):

| What | Who | Where |
| --- | --- | --- |
| Review AF, sixth read of `sketch9` | reviewer `a5d80eb556306b0e9` | `.worktrees/v017` at `9c843b31` |
| `status1`, its evidence on a head that holds `main` | engineer `a349875a26b274747` | `.worktrees/v018`, branch `status1` |
| `refgone`, the merge of `main`, then the first word on N-151 | engineer `a22e52ff0dbc17ed4` | `.worktrees/fixhist`, branch `refgone` |
| `step3`, review AH's items, fault 8, the runs | engineer `a16659858ed7c886b` | `.worktrees/v019`, branch `step3` at `8db2deb3` |

- Idle with context: engineer `sketch9c` (`aecaea091ffab9bcf`, `.worktrees/tester`);
  reviewers AG, AH, Z. Decisions run to N-152.

## State at 19:05: `sketch9` is in `main`; two small pieces from its sixth read; five places

- **`sketch9` merged** (`d3063f02`) after reviewer AF's sixth read, Clean at `9c843b31`
  (`review-af-sketch9-6.md`, four parts in `review-af-6-parts/`): the merged tree is the
  tested head outside `docs/` (app 1006/0, 34 demos); the model's file tests 3 and 7 on
  it. **Decision N-153**: what the read left is two pieces, each reviewed before its
  merge:
  - `sketch9d` (`sketch9d-brief.md`; engineer `sketch9c`'s): the cue made again when the
    view moves under a still pointer (C1: after a window resize the status says a click
    places nothing and the click makes a segment; `main` before was false there too),
    and the window's "has left" held by a test (T1).
  - `solver1` (`solver1-brief.md`; the solver's engineer): closing a 20-segment chain in
    the channel's Sketch 2 costs 42.9 s of CPU and 20.1 s on the clock, against 24.2 s
    and 7.3 s before the merge; on workers, the window answers. Measured in counts first
    (a first word), then: a solve that stores nothing is not settled; one edit does not
    solve one system twice. Until it lands: a known problem with these figures.
- **For the changelog's known list of v0.34.2** (added to the list kept in these notes):
  the close's cost above; the kernel's fault 8 (N-152); what N-151 refuses again.
- **Running, five places:**

| What | Who | Where |
| --- | --- | --- |
| `sketch9d` (C1, T1) | engineer `aecaea091ffab9bcf` | `.worktrees/tester`, branch `sketch9d` from `main` |
| `solver1` (the close's cost; a first word owed) | engineer `aab6fa6ab45807002` | `.worktrees/v015`, branch `solver1` from `main` |
| `status1`, its evidence on a head that holds `main` | engineer `a349875a26b274747` | `.worktrees/v018`, branch `status1` |
| `refgone`, the merge of `main`, then the first word on N-151 | engineer `a22e52ff0dbc17ed4` | `.worktrees/fixhist`, branch `refgone` |
| `step3`, review AH's items, fault 8, the runs | engineer `a16659858ed7c886b` | `.worktrees/v019`, branch `step3` |

- **Waiting for a place:** review AI of `status1` (`review-ai-brief.md`, `.worktrees/v016`)
  when `status1` hands back. Idle with context: reviewers AF (delta of `sketch9d`), AG
  (delta of `refgone`), AH, Z (for `solver1`). Decisions run to N-153.

## State at 19:55: N-151 being built; `redraw1` designed; `solver1` under N-156; `sketch9d` in review

- **`refgone`**: the first word's counts (`refgone-round3.md`): the head's rule 807 found,
  N-151 798, no excuse 763; the wrong piece refused under N-151; the designer's first
  case at four rows. **N-154**: N-151 as written is built (the engineer is on it, with
  F2's bar, F3, F4 and one more merge of `main`). **N-155**: `redraw1` designed (a curve
  drawn in the place of one removed takes its name: joints, not places; the memory in
  the open document only; no file change), `redraw1-brief.md`, to the same engineer on a
  branch from `refgone`'s head when that is handed back.
- **`solver1`**: the first word in counts (`solver1-brief.md`): a close since `sketch9` is
  three whole edits (two trials and the insert, 6 to 7.5 s each) where there was one;
  the settle is 0.35 s of each; 5.4 s of each is a first attempt that holds every old
  point and fails (older than `sketch9`). **N-156**: the insert takes the trial's result;
  one solved copy answers the trial if every table holds; the failed attempt is
  diagnosed, not repaired here.
- **`sketch9d`** handed back Yes at `d81ef4f2` (`sketch9d-handback.md`): the view tells
  what is under a still pointer again when its rectangle, camera or the place changed;
  a test of the window's reach that fails at 16 px for 8. Reviewer AF's seventh read
  (`review-af-brief-7.md`) since 19:55.
- **Running, five places:**

| What | Who | Where |
| --- | --- | --- |
| Review AF, seventh read (`sketch9d`) | reviewer `a5d80eb556306b0e9` | `.worktrees/v017` at `d81ef4f2` |
| `refgone`, N-151 built, F2 to F4, the runs | engineer `a22e52ff0dbc17ed4` | `.worktrees/fixhist`, branch `refgone` |
| `solver1` (N-156) | engineer `aab6fa6ab45807002` | `.worktrees/v015`, branch `solver1` |
| `status1`, its evidence on a head that holds `main` (since 17:20) | engineer `a349875a26b274747` | `.worktrees/v018`, branch `status1` |
| `step3`, review AH's items, fault 8, the runs (since 18:08) | engineer `a16659858ed7c886b` | `.worktrees/v019`, branch `step3` |

- **Waiting for a place:** review AI of `status1`; `redraw1`; a reviewer for `solver1`
  (Z); reviewer AG's delta of `refgone`. Idle with context: engineer `sketch9c`
  (`aecaea091ffab9bcf`). Decisions run to N-156.

## State at 20:22: `sketch9d` is in `main`; a by-hand session on sketching started; five places

- **`sketch9d` merged** (`0a7ac851`): reviewer AF's seventh read Clean at `d81ef4f2`
  (`review-af-sketch9-7.md`); the two tests it asked for (the leave at a second zoom and
  in a turned view; step 10 of `demos/v0.3.sh`, which holds the draw's hover) read by me
  (`sketch9d-handback.md`). `main` now holds `exact2a`, `sketch9`, `sketch9d`.
- **The twelfth by-hand session** (`by-hand-12-brief.md`): a designer draws on a frozen
  build of `main` (`main-bin-9e8ca03a/` in the scratchpad, built in `.worktrees/gate`;
  work folder `tester12/`): four profiles with typed sizes and clicks, hard changes, the
  morning's parts opened on this build, the heavy sketch's close, the claims of the
  sketching section. Started 20:22, about ninety minutes. Why now and not after the tag:
  the sketch's drawing changed more today than in any version, it is merged, a place was
  free, and nothing else ready could take it (`smalls1` touches the status and the
  advice texts that `status1` and `refgone` are changing, so it waits for them).
- **Running, five places:**

| What | Who | Where |
| --- | --- | --- |
| By-hand 12, sketching (since 20:22) | tester `a093c4b09f5c8f566` | `tester12/` in the scratchpad; the frozen build |
| `refgone`, N-151 built, F2 to F4, the runs | engineer `a22e52ff0dbc17ed4` | `.worktrees/fixhist`, branch `refgone` |
| `solver1` (N-156) | engineer `aab6fa6ab45807002` | `.worktrees/v015`, branch `solver1` |
| `status1`, its evidence on a head that holds `main` (since 17:20) | engineer `a349875a26b274747` | `.worktrees/v018`, branch `status1` |
| `step3`, review AH's items, fault 8, the runs (since 18:08) | engineer `a16659858ed7c886b` | `.worktrees/v019`, branch `step3` |

- **Waiting for a place:** review AI of `status1`; `redraw1`; a reviewer for `solver1`
  (Z); reviewer AG's delta of `refgone`; `smalls1` (after `status1`). Idle with context:
  engineer `sketch9c` (`aecaea091ffab9bcf`), reviewer AF. Decisions run to N-156.

## State at 20:58: `step3` is in `main`; `status1` has its evidence and is in review

- **`step3` merged** (`93f43db3`): review AH Clean at `594bfe5a`; the three items and
  fault 8 since (`step3-handback-4.md`, with my read of the kernel's part, N-085: nothing
  under `vendor/csg_brep` changed after the review; the two facade test commits read by
  me; the table of volumes three lines in the sixth decimal). The changelog's conflict
  with `sketch9` resolved by me, both sections kept. On the merged tree: the model's
  `designer_steps` 1, `opens_as_main` 3, `sketch_file_roundtrip` 7.
- **`status1`**: its second hand-back has the evidence (`status1-handback.md`: the table
  whole with each piece out, 232, 53 and 6 of 574 cells; the changed expectations with
  the rows). It merged `main` once more (`63259ed6`: `sketch9`, `sketch9d`, `step3`) and
  is running the app's crate and the demos on that head. **Review AI** started at that
  head (`review-ai-brief.md`, filled; `.worktrees/v016`; report to `reviewAI/` in the
  scratchpad), with the seam between the health and `sketch9`'s words added as item 4a.
- **Running, five places:**

| What | Who | Where |
| --- | --- | --- |
| By-hand 12, sketching (since 20:22) | tester `a093c4b09f5c8f566` | `tester12/` in the scratchpad; the frozen build `main-bin-9e8ca03a/` |
| Review AI of `status1` (since 20:58) | reviewer `a43765004896a2276` | `.worktrees/v016`, detached at `63259ed6` |
| `status1`, its runs on the merged head | engineer `a349875a26b274747` | `.worktrees/v018`, branch `status1` |
| `refgone`, N-151 built, F2 to F4, the runs | engineer `a22e52ff0dbc17ed4` | `.worktrees/fixhist`, branch `refgone` |
| `solver1` (N-156) | engineer `aab6fa6ab45807002` | `.worktrees/v015`, branch `solver1` |

- **Waiting for a place:** `redraw1` (after `refgone`); a reviewer for `solver1` (Z);
  reviewer AG's delta of `refgone`; `smalls1` (after `status1`). Idle with context: the
  engineers of `step3` (`a16659858ed7c886b`, `.worktrees/v019`) and `sketch9c`,
  reviewers AF and AH. Decisions run to N-156.
- **For v0.34.2's changelog at integration**, added by `step3`: the kernel's fault 8;
  the corner cut of a fillet by a slanted or a round wall lies up to 2.53e-5 mm off its
  torus (18 edges of the table over the 1e-5 a STEP file states; kept fault 7).

## State at 21:06: the twelfth by-hand session is in; N-157; `sketch10` started

- **By-hand 12** (`by-hand-12/by-hand-12.md`, 24 parts, 62 pictures; 20:22 to 21:00):
  "Yes, mostly" for drawing without a guide; every volume the hand figure for what the
  sketch held; nothing lost; **20 of 25, 17 of 25, 14 of 20** for sketching. Its worst:
  the closing side of a typed outline is not held square, so the first edit of a typed
  length slants it (the changelog's own stepped shaft becomes a shaft with a cone-shaped
  hole, 64884.36 for 65281.42). The cause is my rule 2 of N-136.
- **N-157** rules on each finding. (1) at the close a direction outranks a typed length,
  said in the receipt: `close1` (`close1-brief.md`), to the solver's engineer on
  `solver1`'s head after its review, because it is in `relations.rs`. (2) to (5): a
  squared click lands where the cue drew it; Return reads the Size field wherever the
  focus is; what the cue promises the click does; two small ones: `sketch10`
  (`sketch10-brief.md`), started 21:06 with the engineer of `sketch9c`. "Edge is gone"
  after a plain dimension change on the morning's bracket: to `refgone` as a named cell
  (message queued). Five small ones added to `smalls1-brief.md` (items 7 to 11). The
  solve that throws a free arc 64.6 mm: the solver's list.
- **Running, five places:**

| What | Who | Where |
| --- | --- | --- |
| `sketch10` (N-157, 2 to 5; since 21:06) | engineer `aecaea091ffab9bcf` | `.worktrees/tester`, branch `sketch10` |
| Review AI of `status1` (since 20:58) | reviewer `a43765004896a2276` | `.worktrees/v016`, detached at `63259ed6` |
| `status1`, its runs on the merged head | engineer `a349875a26b274747` | `.worktrees/v018`, branch `status1` |
| `refgone`, N-151 built, F2 to F4, the bracket's cell, the runs | engineer `a22e52ff0dbc17ed4` | `.worktrees/fixhist`, branch `refgone` |
| `solver1` (N-156) | engineer `aab6fa6ab45807002` | `.worktrees/v015`, branch `solver1` |

- **Waiting for a place:** a reviewer for `solver1` (Z), then `close1`; reviewer AG's
  delta of `refgone`, then `redraw1`; `smalls1` (after `status1`); a review of
  `sketch10`. Decisions run to N-157.
- **For v0.34.2's changelog at integration**, from by-hand 12, if not repaired by then: no
  Midpoint inferred while drawing; a sketch point cannot be made Coincident with a model
  edge; a drag in the Line tool orbits; a tangent arc has no preview before its end; a
  1 km segment typed as "1e6" is made without a question; while "Solving sketch" a row
  press is held and done after, and the chain's own receipt is then not shown; the close
  of the heavy sketch cannot be cancelled.

## State at 22:00: N-158 (the bracket's dimension edit)

- `refgone`'s engineer answered the bracket's cell within minutes: refused under N-151
  too ("has changed its ends": the gussets that cut the corner moved away, their faces
  are still made). It proposed "the whole edge of one feature" and did not build it
  unasked. **N-158** takes it (`refgone-round3.md`, last section): found when the two
  faces are neighbours in one feature, one edge stands between them and both its ends are
  at that feature's own faces; the price (a piece becomes the whole edge) is said in the
  changelog. Asked with it: the bracket's cell at 106177.726, every cell that flips with
  its volume, a sketch tied to the end of a referenced piece, one gusset left.
- The five places are as at 21:06. Decisions run to N-158.

## State at 22:23: review AI of `status1` is not clean (N-159); `smalls1` started

- **Review AI** (`review-ai-status1.md`, parts and step logs in `review-ai-parts/`): the
  rule of N-137 held in every status read against the tree; review AD's findings 1 and 2
  and the three "Showing" cases are repaired; the counts with each piece out are as
  handed back. **Not clean on N-139:** the notices come 45 to 62 s after the tree shows
  them and then land after an unrelated receipt (my word "settled" did not say what it
  is on a window); "Showing Box 2" said of a hidden part; a cue followed by other parts'
  health and not the edited part's; four small ones; the one-line bar cuts the end of a
  long status (listed, not repaired).
- **N-159** rules: settled is what the tree shows (cause first; held at every take of the
  table); "P is hidden" for a hidden part; while a sketch is open or a question stands
  the bar is theirs; the small ones repaired; the bar's cut listed. Sent to the
  engineer at 22:21 (queued behind its demo run on `63259ed6`; the app's crate on that
  head: 1025 passed). Reviewer AI reads the delta after.
- **`smalls1`** started 22:23 with a fresh engineer (`a59d41d1cd0748b32`,
  `.worktrees/v019`, branch `smalls1` cut from `status1` at `63259ed6` so that its
  advice texts do not collide with `status1`'s; eleven items, `smalls1-brief.md`).
- **Running, five places:** `sketch10` (engineer `aecaea091ffab9bcf`, first commit
  22:21), `status1` (engineer `a349875a26b274747`), `refgone` (engineer
  `a22e52ff0dbc17ed4`; merged `main` at 22:01; N-158 to build), `solver1` (engineer
  `aab6fa6ab45807002`; code committed 19:31, its whole runs going), `smalls1`.
- **Waiting for a place:** reviewer Z for `solver1`, then `close1`; reviewer AG's delta
  of `refgone`, then `redraw1`; reviewer AI's delta of `status1`; a review of
  `sketch10`. Decisions run to N-159.

## State at 22:45: `solver1` handed back and is in review Z

- **`solver1`** (`solver1-handback.md`): point (1) of N-156 built (a close is two whole
  edits where it was three; 13.6 s of CPU for 20.4 by the engineer's test); point (2)
  cut by the timebox, to the solver's list after the tag. `main` merged (`baafda31`).
  **Review Z** started 22:45 on that head (`review-z4-brief.md`; reviewer
  `ac89de48a37c80db8`, `.worktrees/reviewB`): Undo and the ids after a taken copy, a
  stale copy given to the new public function, the trials' changed order, the copies
  held at once, the cost on the window by review AF's probe, and the app's whole crate
  and every demo, which the engineer did not run.
- **Running, five places:** review Z; `sketch10`; `status1` (N-159's repairs);
  `refgone` (N-158); `smalls1`. The solver's engineer (`aab6fa6ab45807002`) is idle
  until the review; `close1` (`close1-brief.md`) is its next piece.
- **Waiting for a place:** reviewer AG's delta of `refgone`, then `redraw1`; reviewer
  AI's delta of `status1`; a review of `sketch10`; `close1`.

## State at 23:25: all five at work; what is left for v0.34.2, and what the changelog still needs

- **Running, five places, none handed back since 22:46:** review Z of `solver1` (its
  app-crate run going); `sketch10` (3 commits, last 22:21); `status1` (N-159's
  repairs; no commit yet since `63259ed6`); `refgone` (N-158 built and in its
  changelog, `c551a069` at 22:37; its runs going); `smalls1` (item 7 committed 22:32).
- **The order from here.** Each needs a clean read before it merges (N-101):
  1. `solver1` (review Z) → merge → `close1` on it (the solver's engineer) → a read.
  2. `refgone` → reviewer AG's delta → merge.
  3. `status1` → reviewer AI's delta → merge → `smalls1` merges it → a read → merge.
  4. `sketch10` → a read (reviewer AF knows the tables) → merge.
  5. The release check alone on the merged tree (every worker stands still), the
     changelog's entry, the tag `v0.34.2`, the grade.
- **The cut, if the box runs out (AGENTS.md rule 1):** `redraw1` (N-155) is the piece
  that has not started and is the largest; if 1 to 4 are in and it is not built and
  read, v0.34.2 is tagged without it, and what N-151 refuses again (a reference whose
  two ends are both silent: the link's half rim after a redraw) is listed as known.
  `close1` is not cut: the changelog's own stepped shaft must not turn into another
  part at its first edit (N-157).
- **Known problems that no branch writes into the changelog (mine to add at
  integration):**
  - the kernel's fault 8: a fillet at a boss on a slanted wall builds or is refused by
    where the part stands (ignored test in the facade; N-152);
  - a corner round over a chamfer and a round is left out of STEP, and the fillet of a
    cylinder on a slanted plane, each with the export's words (`step3` lists them:
    check they are there);
  - the close of a heavy sketch: the figure review Z measures on the window; it cannot
    be cancelled; a row pressed meanwhile is done after and the chain's receipt is then
    not shown;
  - the attempt that holds every old point fails after 38 rounds on the channel's
    sketch (5.4 s an edit; older than `sketch9`);
  - a redraw after the sketch was closed and opened again is a new curve, and a shape
    deleted whole and drawn again is new (until `redraw1`);
  - two edges between the same faces with the same end faces share one name (older);
  - a hole deleted, or a feature that cut an edge moved away: the Fillet takes the whole
    edge without a word (N-158; `refgone` writes it: check);
  - the status bar is one line and cuts a long status; a first Extrude whose draft
    fails shows the extrude without its draft (N-159; `status1` writes them: check);
  - from by-hand 12, not repaired: no Midpoint inferred while drawing; a sketch point
    cannot be made Coincident with a model edge; a drag in the Line tool orbits; a
    tangent arc has no preview before its end; "1e6" makes a 1 km segment unasked; a
    radius typed on a free arc can throw it far (the solver's list);
  - one Undo for a whole visit to a sketch is not there (each sketch step is a step);
  - noted, not listed unless met again: the status after Undo under a still pointer; a
    resize while the button is held; after typing a dimension's value and Return,
    Dimension pressed once left Pick active (seen once).
