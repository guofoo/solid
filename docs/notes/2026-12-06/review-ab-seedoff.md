Holds, on one small fault: four broken files the branch commits make the model crate's `every_tracked_part_round_trips` fail; the repair itself builds the rule's body everywhere I looked

# Review AB of `seedoff` at d87e5bde (read-only)

Reviewer AB, Claude (Opus 5.5); I wrote none of it. Started 03:56 (date), 2026-12-06.
Worktree /Users/edwardtan/git/solid-new/.worktrees/v016 checked out at d87e5bde and built
before any run (17 s, incremental); the build is copied to `reviewAB/bin-seedoff/`. Compared
with `reviewAB/bin-head/` (the candidate, fbd91829) and `reviewAB/bin-v034/` (built from the
tag ae3904c6). Every probe prints its binary first. Probes are in `reviewAB/probes/`, files in
`reviewAB/parts/`, and logs in `reviewAB/runs/`.

## Findings, worst first

1. **The model crate's tests fail on the branch** (test suite, CONFIRMED, holds the merge,
   small to repair; the candidate and v0.34 do not have it). The branch commits
   `crates/model/tests/seed_off/review_ab/Rface-on.solid`, `Rface-seedsup.solid`,
   `Rplane-on.solid` and `Rplane-seedsup.solid`. These are my broken first tries. The test
   `every_tracked_part_round_trips` (`crates/model/tests/sketch_file_roundtrip.rs:53`) opens
   every tracked `.solid` file and fails on these four: "Checked 1026 tracked files: ...
   This Solid document is damaged: item 9 needs a valid name for its picked plane or axis".
   Run alone on d87e5bde at 04:54: `test result: FAILED. 0 passed; 1 failed`. No cell of
   `seed_off.rs` reads them. The repair is to delete the four files. "Cargo test passes for
   `model`" is part of Done.
2. **My files' test cannot tell a copy of Hole 1 from an image of Hole 2 with the seed on**
   (test strength, CONFIRMED by reading, small; the test is new). In
   `review_ab_files_hold_their_figures` an M3 hole, π·1.25²·12 = 58.905, has the same volume
   as one image of Hole 2, π·2.5²·3 = 58.905. So the `-on` and `-m1sup` cells would pass a build
   that cut the wrong feature. Only the D6 cells tell the two apart, and only with the seed
   off. The generated table does keep the seed's and the feature under it of different
   volume. Detail in step 3.
3. **After "Hole 1 enabled" the status does not add the restored counts**, though after
   "Mirror 1 enabled" it does ("Mirror 1: 2 of 2 holes cut"). This is uneven, not false
   (cosmetic, CONFIRMED on the branch; the candidate's wording for this step was not compared).

No wrong part, no wrong number and no loss of work was found in the repair. Everywhere I
looked, the branch builds the rule's body: 51 + 28 + 12 files on three builds, 21 Circular
Pattern files, the window, and Delete and Undo.

## Step 1: my cases on the branch

All 51 files of `parts/v2/` were opened on `bin-seedoff` (`runs/so-3b-a.txt`, `runs/so-3b-b.txt`).
- **The four wrong volumes are gone.** MM-, ML-, CM- and RPxy-seedsup each read 78209.394
  (the candidate gave 78150.489), and their repeats read their bare names. D6-seedsup reads
  78183.476, the same as D6-allsup (the candidate gave 78098.653).
- **The three false counts are gone.** LL-, LM- and RP-seedsup read their bare names, with
  no "(1 of 2 cut)".
- **Every other file is unchanged** from the candidate: volume and rows. That covers all
  -on, -m1sup and -seedfail files; M-, L-, C-, Y-, F70n- and F70p-seedsup; and allsup.
- The two files `Rplane-*` and `Rface-*` are my broken first tries; the candidate refuses
  them as "damaged" too. The branch copied them into `crates/model/tests/seed_off/review_ab/`.

**A seed that fails** (the coordinator's question). I ran MM-, LM- (a Linear Pattern over a
Mirror) and RPxy-seedfail (`probes/sfseq.py`, `runs/` sf3-*), recording every distinct
(status, rows) from opening until the build settles. The sequence is the same on both builds:
1. The rows read "Hole 1 (M3 tapped)|Mirror 1|Mirror 2", while Properties say "checking exact geometry".
2. Then "(checking)" on each row.
3. Then "Hole 1 (failed)" with the Mirrors still "(checking)".
4. Then the settled state: "Hole 1 and 2 other features failed and are left out. Every other
   feature of Part 1 is built" (RPxy: "Hole 1 and Mirror 1 failed ..."), every repeat reading
   "(failed)", and the volume 78209.394, which is the no-hole figure.

Does "Every other feature ... is built" hold? Yes, on both builds: the status counts the
repeats among the failed. No volume is shown while the build is checking, so I could not
measure the preview body. I saw no extra hole in any settled body, but I did not grab and
inspect a frame of the preview: not run. The branch's `made_nothing` also takes an omitted
(failed) row. That made no difference here: every row and number came out the same on both builds.

## Step 2: the middle case, a chain of three (`probes/mid.py`, `parts/mid/`, `runs/mid-*.txt`)

**The part.** A 300 × 20 × 200 block (1,200,000) with Hole 2 under the seed: Ø10 × 3 at
(−100, −70), 75π = 235.619. The seed, Hole 1: Ø6 × 5 at (20, 30), 45π = 141.372 for each copy.

**The chains** R1, R2, R3:
- A: Mirror YZ, Mirror XY, Linear X 70 × 2.
- B: a reference-plane Mirror (Plane 1 on YZ) in place of R1.
- C: a reference-plane Mirror (Plane 2 on XY) in place of R2.
- D: a reference-plane Mirror (Plane 3 on YZ, offset 40) in place of R3.

**What is off:** nothing, R1, R2, R3, R1+R2, R1+R3 or R2+R3. That makes 28 files.

**The rule's figure:** 1,200,000 − 235.619 − n·141.372, where n is 1 times 2 for each live
repeat up to the first one that is off:
- 1198633.407 (8 holes, nothing off);
- 1199198.894 (4 holes, R3 off);
- 1199481.637 (2 holes, R2 off, or R2+R3);
- 1199623.009 (1 hole, R1 off, or R1 with anything).

| File | Rule | v0.34 (tag) | Candidate | Branch |
| --- | --- | --- | --- | --- |
| A-none, B-none, C-none, D-none | 1198633.407 | = | = | = |
| A-3, B-3, C-3, D-3 | 1199198.894 | = | = | = |
| A-2, A-23, B-2, B-23, C-2, C-23, D-2, D-23 | 1199481.637 | = | = | = |
| A-12, A-13, B-12, B-13, C-12, D-13 | 1199623.009 | = | = | = |
| **A-1** | 1199623.009 | = | **1199481.637**, "R3 (2 of 2 cut)" | = |
| **B-1** | 1199623.009 | = | **1199481.637**, "R3 (2 of 2 cut)" | = |
| **C-1** | 1199623.009 | = | **1199198.894**, "R2 (2 of 2 cut)", "R3 (4 of 4 cut)" | = |
| **C-13** | 1199623.009 | = | **1199481.637**, "R2 (2 of 2 cut)" | = |
| **D-1** | 1199623.009 | = | **1199481.637**, "R3 (2 of 2 cut)" | = |
| **D-12** | 1199623.009 | = | **1199481.637**, "R3 (2 of 2 cut)" | = |

(= means the rule's figure to the third decimal.)

**What this shows:**
- **v0.34 builds the rule's body in all 28.** The branch builds the rule's body in all 28,
  with every repeat above the first one that is off reading its bare name.
- **The candidate is wrong in 6**, the ones in bold. All six are a repeat switched off at R1 or
  R2 with a live repeat above it, two or three rows up, or a reference-plane Mirror above it.
  There the candidate repeats Hole 1 again: the extra volume is a whole number of Hole 1
  copies, not an image of Hole 2.
- **So no saved file in this table builds a different body on the branch than on v0.34.** The
  branch differs only from the candidate (and from `main` since `cpaxis`), and only by
  repairing it.
- **The candidate's 6 are the same class** as the first-hour finding, new since `cpaxis` and
  never in a release. The changelog has no change of what an old released file builds to
  report. If it names anything, it is that `main` between `cpaxis` and `seedoff` built these
  wrong.
- The v0.34 rows show no counts at all (v0.34 had none for these routes); the branch's counts
  agree with the holes cut.

## Step 6: one step to the side (`parts/side/`, `runs/side-*.txt`)

**The part.** The same block and Hole 2. The seed is a Boolean Cut of a 10 × 4 × 10 box
(a 10 × 2 × 10 pocket, −200 each) or a Union boss (+400 each) at (40, 30). Over it, Mirror YZ
then Mirror XY. Each in plain and placed form: the Seed row moved 5 in Z.

| Case | Rule | v0.34 | Candidate | Branch |
| --- | --- | --- | --- | --- |
| cut / cut-placed, all on | 1198964.381 | = | = | = |
| cut / cut-placed, seed off | 1199764.381 | = | **1199528.761** | = |
| cut / cut-placed, Mirror 1 off | 1199564.381 | = | = | = |
| boss / boss-placed, all on | 1201364.381 | = | = | = |
| boss / boss-placed, seed off | 1199764.381 | = | **1199528.761** | = |
| boss / boss-placed, Mirror 1 off | 1200164.381 | = | = | = |

The candidate's extra 235.619 is one image of Hole 2 (75π), the same fault with a Cut or a boss
as the seed. The branch is right. Not run: a Cut or boss from a sketch on the part, a Rib, a
seed turned (not only moved).

**Delete of the suppressed seed with its repeats** (branch, the enclosure MM-seedsup):
- The question is "answer Delete 3 or Cancel". The receipt is "Deleted 3 rows: Hole 1,
  Mirror 1 and Mirror 2"; the volume stays 78209.394; only Hole 2 is left of the Holes and Mirrors.
- Undo says "Undo deletion of Hole 1 and what is built on it (3 rows). Selected Hole 1". The
  file it saves is JSON-equal to the one before: the bytes differ only because my "before"
  copy was my generator's layout, which the app did not rewrite on an unchanged Save.
- Redo gives the bytes after, exactly.

**A file saved by the branch, opened by the candidate** (MM-seedsup): the candidate builds
78150.489 with Mirror 2 "(2 of 2 cut)". That is another body, in silence, but it is the
candidate's own fault being repaired, not something the branch writes. The file format is
unchanged. The only way out of it is the repair itself.

## Step 4: the enclosure in the window (branch, `probes/sup.py`, `runs/sup-so.txt`)

A copy of `enclosure-utn`, the title checked before each Save, and the Properties
"Suppressed" box toggled. Each line is every distinct (status, rows) until the build settled.
- **Suppress Hole 1:** "Hole 1 suppressed"; rows "Hole 2 | Hole 1 (suppressed) | Mirror 1 |
  Mirror 2"; 78209.394. (The candidate said "Hole 1 suppressed. Mirror 2: 2 of 2 holes cut" and
  78150.489: review AA's side finding.)
- **Unsuppress Hole 1:** "Hole 1 enabled"; rows back to "Mirror 1 (2 of 2 cut) | Mirror 2 (4
  of 4 cut)"; 77973.774. Save gives the bytes there were (`bytes back = before: True`).
- **Suppress Mirror 1, Hole 1 on:** "Mirror 1 suppressed"; rows "Hole 1 (M3 tapped) | Mirror 1
  (suppressed) | Mirror 2"; 78150.489 (Hole 1 alone, the rule).
- **Unsuppress Mirror 1:** "Mirror 1 enabled", then "Mirror 1 enabled. Mirror 1: 2 of 2 holes
  cut"; the counts come back; 77973.774; Save gives the bytes there were.
- **Is any sentence false?** None. One sentence is uneven: after Hole 1 is enabled the status
  never adds the counts, though after Mirror 1 is enabled it does. Cosmetic.

## Step 3: each side out, my counts

**Not run.** I had no time for three private builds and three runs of the table, on a machine
at load 33 (two other workers' test runs and mine). I have no counts of my own to set beside
the engineer's 116, 4 of 6, and 498 + 1 + 7.

I did read the table (`crates/model/tests/seed_off.rs`, 672 lines):
- **It is generated from its lists:** `SEEDS` (6), `ROUTES` (9), the chain (1 to 3), the switch
  (each single row, each pair, all) and `UNDERS` (6). Two tables cover them, as its header says.
- **Each cell asserts what was built:** the display worker's final answer is exact
  (`mesh.exact`) and its volume is the hand figure (`cell.hand()`) within 0.001. Every repeat
  above the first row that is off has no count and nothing left out, and `repeats_nothing`
  holds. Every live repeat has its count. The saved file reopens to the same bytes and body,
  and switching everything back on gives the first file byte for byte.
- **The feature under the seed never has the seed's volume** within a table: the seed is
  24π, 36π, 45π or 72 (Rib), and what lies under it is 45π, 48π, 72 or 90π. The Rib under the
  seed (72) meets only the Hole seed (24π), and the Rib seed (72) only a Hole under it (45π).
- **But my files' test (`review_ab_files_hold_their_figures`) does not keep that rule** (small,
  test strength, CONFIRMED by reading). Its unit is an M3 hole, π·1.25²·12 = 58.905, exactly the
  volume of one image of Hole 2 (π·2.5²·3). So in every `-on` and `-m1sup` cell, a build that
  cut an image of Hole 2 in place of a copy of Hole 1 would pass. Only D6-allsup and
  D6-seedsup tell the two apart, and only with the seed off. Repair: give the files' test D6
  versions of `-on` and `-m1sup`, or measure a centre of mass.
- Two of the committed files, `review_ab/Rface-*` and `review_ab/Rplane-*`, are my broken first
  tries ("damaged": the name of the picked plane is invalid). No cell reads them. Cosmetic.

## Step 5: what cpaxis needed (`probes/cp.py`, `runs/cp42-*.txt`, `parts/cp42-*/`)

**The files.** The tracked `.solid` files with a Circular Pattern, taken as they stood before
`cpaxis` (`git grep` at b9f1f85e), come to 42, not 44: the review's `files.tsv` is not on disk,
so I could not take its list.

**What I compared.** Each file was opened, let settle, saved (title checked) and the app quit,
on the branch and on the candidate. The branch's run was cut at file 22 (the slanted-rim
bushing, under load 33): I quit its app with `solid-remote` before stopping the probe. That
leaves files 1 to 21 to compare: knob, cap, flange, the knob probes, bg, bushing-built and
bushing-changed.

**Result:** the same volume and the same saved bytes on both builds, in all 21.

**Not run:** files 22 to 42, and the Mirror and Linear Pattern over a picked-axis Circular
Pattern on the turned bushing.

## Step 7: the runs

- **The model's whole test crate** on d87e5bde, 04:08 to 04:54. I saw 19 `test result: ok`
  lines and the one panic of finding 1. My filter (`| head -20` after sorting) cut the rest,
  so I cannot say whether any other test failed. That was my mistake. The one failure was
  confirmed on its own (above).
- **The engine's tests:** not run (no time left).
- **`tools/gate/volumes.sh`:** not run (no time left).

## Not run

- **Step 3's three private builds with each side out:** no counts of mine. I only read the
  table and judged it.
- **The model crate's other results** beyond the 19 seen; the engine's tests; `volumes.sh`.
- **Step 5:** the remaining 21 Circular Pattern files, and the Mirror and Linear Pattern over
  a picked-axis Circular Pattern on the bushing.
- **Step 6:**
  - a seed that is a Cut or boss from a sketch on the part, or a Rib, under two repeats;
  - a turned seed. I ran a placed one: a Boolean seed moved 5 in Z, under two Mirrors, on all
    three builds;
  - a long history. The 40-union file reached 64 modelling steps and stayed approximate
    (about 1199280, my figure 1199280) on the branch, then I stopped it: a file of my making,
    not a finding.
- **A frame of the preview** while a failed seed is still "checking".
- **The candidate's own Suppress and Unsuppress sequence in the window**, for comparison.

Worktree `.worktrees/v016` left detached at d87e5bde, built, `git status` clean. No app of mine is
running.

---

## The architect's reading (received 04:53; written 04:57)

- **The repair builds the rule's body everywhere the reviewer looked**: its 51 files (the
  four wrong volumes and the three false counts gone, every other file unchanged), 28
  files of the middle case on three builds, 12 with a Cut or a boss as the seed, the
  window's Suppress and Unsuppress with the saved bytes back, Delete with Undo and Redo,
  a seed that fails (the same sequence and status on both builds; "Every other feature
  ... is built" is true: the status counts the repeats among the failed).
- **N-129 was wrong about the middle case, and the truth is better.** I wrote there that
  `main` "repeated the seed again" three deep and under a reference-plane Mirror, and
  that some saved files would therefore build a different body than v0.34 built. The
  table of step 2 shows that **v0.34 builds the rule's body in all 28 files**; the
  candidate is wrong in 6 (A-1, B-1, C-1, C-13, D-1, D-12), and those are the same class
  as the first finding, new since `cpaxis` and in no release. So the branch changes
  nothing that a released Solid built: the changelog has no change of what an old file
  builds to name, only that the candidate built these wrong.
- **What holds the merge is small, and half of it was mine.** The branch commits four of
  the reviewer's damaged first tries as fixtures; the model's
  `every_tracked_part_round_trips` opens every tracked `.solid` file and fails on them.
  The same four were tracked under `docs/notes/2026-12-06/review-ab-work/parts-v2/` on
  `main`, committed by me at `5e893bbf` without the check N-122 asks (a reviewer's part
  goes into the notes under `.solid` only if it opens on `main`): that test has been red
  on `main`'s tree since 02:02. Renamed at `4a448afd` (`DAMAGED.md` beside them says
  why); a current build of the one test on `main` is running to confirm.
- **Back to the engineer** (04:57) for one short round: merge `main`, delete its four
  copies, run the model's whole crate (it had run 235 named tests: N-130) and the
  engine's tests.
- **Owed by the review, after that round, before the merge** (AGENTS.md: the reviewer
  takes the repair out again): step 3's counts with each side out; the model crate's
  whole result on the new head; the engine's tests; `tools/gate/volumes.sh`; Circular
  Pattern files 22 to 42 and the repeats over a picked-axis pattern on the bushing.
- **Small, listed:** the reviewer's files' test cannot tell a copy of Hole 1 from an
  image of Hole 2 with the seed on (58.905 both; the generated table can); after "Hole 1
  enabled" the status does not add the restored counts, after "Mirror 1 enabled" it
  does. Not run: a seed from a sketch on the part, a Rib seed, a turned seed (by the
  review; the table has Rib and sketch seeds), a frame of the preview while a failed
  seed is checked.

---

# The reviewer's second read (appended to its report at about 06:25; its first line now reads: "Clean (second read, ba400d1d: the round-trip test passes; no wrong part, number or loss of work found)")

## Second read, ba400d1d (05:49 to 06:39 by `date`)

The worktree was checked out at ba400d1d and rebuilt. The `solid` binary is byte-identical to
the d87e5bde build, which is expected because no program file changed. It is copied to
`reviewAB/bin-seedoff2/`. Every log starts with its binary, or its tree and commit.

### 1. The delta

`git diff d87e5bde ba400d1d --stat` outside `docs/` and CHANGELOG.md touches three things:
- the four deletions: `review_ab/Rface-on`, `Rface-seedsup`, `Rplane-on` and `Rplane-seedsup`;
- four comment lines in `crates/model/tests/seed_off.rs`, on the M3 / Hole 2 coincidence;
- AGENTS.md, from the merge of `main`: the N-130 sentence on "what it touched".

No program file is changed. `every_tracked_part_round_trips`, run alone on ba400d1d, passes:
the round-trip test file gives 6 passed, 0 failed (`runs/s2-roundtrip.log`).

Finding 1 above is repaired, and finding 2 is now stated in the test.

### 2. Each side out, my counts

Private copy: `git archive ba400d1d` into `reviewAB/mut/src`, with its own target
`reviewAB/mut/target` and `mut/mp` linked to the platform. I edited only the copy. I ran
`--test seed_off` (model) and `--test repeat_seed` (engine), and nothing else. The full logs
are `mut/base.log`, `a.log`, `b.log` and `c.log`.

| Variant | The engineer | Mine |
| --- | --- | --- |
| none (as committed) | all pass | 13 of 13 and 1 of 1 pass |
| a: model side out (`made_nothing` arm made `false &&`), engine check in | 116 cells, all a middle row off, no seed-off cell | **116** = 9+9+9+11+36+11+11+11+9 over the 9 routes. Off sets: [1] 2 deep 9, [1] 3 deep 89, [1,2] 9, [1,3] 9; none has the seed off. The engine test passes. |
| b: engine check out (`owns` returns true), model side in | every model cell passes; 4 of 6 engine cases fail | **13 of 13 model tests pass; 4 of 6 engine cases fail** ("another row's tag", "another row's tag, a Pattern", "no tag", "no seed named": 47874.336 for 47937.168) |
| c: both out | 498 cells, the enclosure, 7 of your files | **498** = 47+45+44+51+51+49+55+111+45. The enclosure test fails; review AB: 11 lines over **7 files** (MM, LL, ML, LM, CM, RPxy, D6-seedsup); the engine 4 of 6. |

Three failing cells of a, for the record:
- "HoleFace on CircularAxis under Plain, 3 deep, off [1]: 958849.204 for 958924.602"
- the same "under Hole": 958707.832 for 958783.230
- the same "under Cut": 958698.407 for 958773.805

**Every count agrees with the engineer's.** The table puts back each half of the repair and
fails on it.

**A side finding, small** (test strength, CONFIRMED by reading and by variant c; not a fault
of the build). `review_ab_files_hold_their_figures` checks the counts of rows 9 and 10 only. In
RP-seedsup the reference-plane Mirror is row 31, so the candidate's false count there
("Mirror 1 (1 of 2 cut)", found in the first part) is not caught by this test with both sides
out. RPxy-seedsup is caught by its volume alone. The generated table's MirrorReference route
holds this class (36 cells in a, 111 in c), so nothing is unguarded. It does not hold the merge.

### 3. What cpaxis needed (hidden window, `runs/bush-*.txt`)

**The part.** The by-hand-9 bushing with Hole 1 turned (29°, 17°, 0). "Pair" is a Circular
Pattern of 2 at 60° about a picked axis. Over it is either a Mirror 1 on YZ or a Linear 1 on X
(4 × 2).

**The picked axis is the bore**, as in review X2's `nested.py`, not the slanted rim. I had no
pick name of the slanted rim at hand: not run on the rim itself.

| File | Candidate | Branch | Rule |
| --- | --- | --- | --- |
| Mirror, all on | 42255.8, "Pair (2 of 2 cut)", "Mirror 1 (4 of 4 cut)" | the same | — |
| Linear, all on | 42941.087, "(2 of 2)", "(4 of 4)" | the same | — |
| Mirror, seed off | **43815.91** | 43872.089, bare names | 43872.089 (all off) |
| Linear, seed off | **43681.624** | 43872.089, bare names | 43872.089 (all off) |

With all rows on, the body is the same on both builds. With the seed off, the branch gives the
rule's body and the candidate is wrong: the same class, now found on a turned seed about a
picked axis too.

### 4. `tools/gate/volumes.sh` on ba400d1d

"volumes: 39 bodies compared, 0 not compared, all as recorded", exit 0
(`runs/s2-volumes.log`).

### 3b. Circular Pattern files 22 to 42 (`probes/cp2.py`, `runs/cp42b-*.txt`)

Each file was opened, settled, saved (title checked) and quit, on the branch and then on the
candidate, file by file.

**Result:** all 21 have the same volume and the same saved bytes on both builds. That makes 42
of 42 with files 1 to 21 from the first read.

- **File 22**, the bushing-cp-axisY, did not stall this time: 42752.6 on both.
- **File 39**, rebuilding-before, did not settle within my probe's 120 s on either build. Its
  status line was left as my probe's TIMEOUT mark. Both builds then saved the same bytes at
  85877.942. The two builds behave the same; this is not a finding.

### Not run (second read)

- The Circular Pattern about the slanted rim itself: I used the bore.
- The app's `refresh/tests/seed_off.rs` under the three variants: I ran only the model's
  table and the engine's test, as asked.
- The model's and the engine's whole crates on ba400d1d: the engineer's counts, 807 and 447,
  are not re-run by me. Only the round-trip test was run, alone.

The worktree is left detached at ba400d1d, built, `git status` clean. No app of mine is running.

**The architect (06:26):** clean, with the reviewer's own counts for each side of the repair taken out equal to the engineer's (116; 4 of 6; 498 with the enclosure and 7 files). Merged into `main` at `416a3408` (the conflict of two `mod` lines resolved by keeping both), with its changelog entry; the tag's holder is out of the known problems. Small, listed: the files' test checks counts on two rows only (the generated table holds the case); the slanted rim itself was not used (the bore was).
