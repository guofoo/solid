# Review X2: `cpaxis` at 06c5402a, second read (no engineer hand-back)

Reviewer Q (Claude), read-only, in `.worktrees/reviewA` detached at 06c5402a and built with
`CARGO_BUILD_JOBS=6 cargo build --release --offline`; the build ended at 12:13 PST. Main for
comparison: the frozen build of bcf42d04 at `main-bin-bcf42d04/` (probe root `mainroot2/`). The
probes are in `probes/` (new this round: `nested.py`, `straight2.py`, `side.py`, `mutate2.py`).
Logs and pictures are in `branch2/`, `main2/`, `mutations2/` and `*2*.log`.

Every app I started was started hidden, with private data and lock folders and a copy of the file,
and was stopped with `solid-remote N quit`. One probe of mine (the first revolve scan) ran too
slowly; I quit its app with `solid-remote 20832 quit`, confirmed the app had gone, and then the
probe's own Python ended on the lost endpoint. Nothing was killed.

The private mutation copy is `reviewQ/mut/solid`, refreshed to 06c5402a (commit "head
06c5402a"). It was reset to that head after each fault.

**Clean.**
- No loss of work, and no wrong part or number on any route I reached.
- The straight edge, F1, F3, F5 and F7 are done. Each repair, taken out, fails a test.
- The commit not asked for, b95e7ec4, repairs a wrong part that is also on main: a pattern of a
  pattern about a picked axis, on a turned seed. On main it gives 42503.611 (3 of 4 cut); the
  hand figure and the branch both give 42229.916.
- Tests, volumes and all 34 demos pass. All 44 Circular Pattern files give the same volumes and
  the same bytes on both builds.
- Started 12:12 PST; this report was written at 13:40.

## Part one: what was done against `cpaxis-round2-brief.md`

1. **A straight edge gives its own line. Done, and it holds.**
   - The part: Box 1, 10 x 10 x 10, x 20..30, z 10..20, used as a whole body, turned about its
     own vertical edge "Box 1 edge (front / left)".
   - Clicked while it waits: 6 copies give 4392.305. My hand figure is 4392.31 (by a grid, and by
     50·(tan30 − 2tan15 + 2 − cot60)·6·10). Count 4 gives 4000, against 4000.
   - Picked with the seed: the same, 4392.305 and 4000.
   - Undo of the count gives 4392.305. Undo of the pattern removes the row. Redo puts it back at
     4392.305.
   - The words are as briefed: "... a straight edge to turn about it, or choose X, Y or Z".
   - Properties reads "about Box 1 edge (front / left)" (F6 repaired).
   - The older document (`straight-main.solid`, made on main) gives 23748.673 on both builds, with
     the same words. Its bytes after Save are unchanged on both. The Axis field now reads "about
     Box 1 edge (back / top)"; main read "Picked axis".
   - The table, `circular_axis.rs`, has 220 cells and gains `Straight` as Before and After on
     every plane and seed, each against a hand figure. Taking the straight line out of
     `pattern_axis` fails 40 of the 220 cells.
2. **F1. Repaired.**
   - Hole 1's own rim, clicked at (583,393) after the press, is refused: "Hole 1 turns about its own
     axis there: every copy would land on it". It goes on waiting and makes no row.
   - Picked with the seed: the same.
   - The check (`check_seed_axis`, repeat.rs) covers walls, rims, and faces or edges coaxial with
     the seed. It runs at the click and when it resolves (patterns.rs, repair.rs).
   - Taken out, two tests fail (`a_body_and_a_circular_cut_cannot_turn_about_their_own_axis`,
     `coincident_hole_axes_are_refused_before_or_after_the_question`).
3. **F3. Repaired.**
   - The new test `every_pattern_question_the_window_opens_is_in_the_visit_tables` runs the real
     command for each `PatternTool::ALL` and compares `pattern_waiting()` with the list.
   - With Circular taken out of the `stages()` entry, that test fails.
4. **F5. Repaired.**
   - The bore and the outer face picked with the seed give "Pick one round face or edge for the
     axis. Circular Pattern of Hole 1: click ...", and it waits.
   - Put back, `two_references_ask_for_one_axis_and_the_next_click_finishes` fails.
5. **F7. Repaired in the window; the cause was not reported.**
   - (650,350) on the back rim now builds 42229.916, with the Axis field "the axis of Revolve 1
     edge (Line 4 / Line 5)".
   - The pick check now uses `pattern_axis_name` in place of `round_axis_name`. With no hand-back I
     cannot say which of the two lookups the click had failed.
6. **The round kinds as cells. All nine are in `reference_kinds.rs`.**
   - The cells are cylinder face, cone, torus, fillet face, ball (refused), rim, arc, rim on a
     slant, and spline edge (refused).
   - I printed the built volumes from a private copy of the test and checked three of them against
     my own hand figures:
     - Cone: frustum r20 to r15, h10, less six flat drills r1 x 2, so π(10/3·925 − 12) = 9648.8782.
       Built 9648.8782.
     - Torus: a band revolved from the profile, its half-disc r2 centred at radius 20, less six
       through drills r1 x 4, so π(4·384 + 32/3 − 24) + 80π² = 5573.1668. Built 5573.1668.
     - Arc: six half-discs r20 x 4 about the arc's centre give the full disc, 1600π = 5026.5482.
       Built 5026.5481.
   - The cylinder, fillet, rim and slanted rim are each 42229.9156, built 42229.91560.
7. **`b95e7ec4` (not asked for) repairs a wrong part, and the wrong part is also on main.**
   - The case: the bushing with Hole 1 turned (29°, 17°, 0). A pattern of 2 at 60° about the
     bore, then a pattern of that pattern, 3 copies over 360° about the bore, gives the six-hole
     bolt circle. By hand 42229.9156.
   - Main bcf42d04: "Ring (3 of 4 cut)", 42503.611. One drill pair lands on another ("The copy
     turned 240° lands where the copy turned 120° has already cut").
   - The branch: 42229.916, "Ring", no copy left out.
   - The same case unturned is right on both builds (42229.916).
   - With b95e7ec4's engine change taken out (f2859de0 alone), its test fails: one copy is left
     out ("lands where Hole copy 4 has already cut").
   - What it changes: `Repeat::take_attached_pose` folds the nested input's `Placed` poses into one
     pose. The drills land in the seed's frame and the finished body is moved once.
   - I found no file it changes that was right: see the files sweep below.

## Findings, worst first

Nothing holds the merge. Two low findings about words are new, and two carry over from round one.

- **G1. Low, words, short.**
  - The problem: a flat face clicked while the seed is still being checked answers with the
    question alone. Once the seed is exact, the same click says "Click a round face, a round edge
    or a straight edge for the pattern axis."
  - The repair: in app/src/commands/picking.rs (the Circular branch that uses
    `tool.next_pick`), say "Wait for the exact part before picking its axis". That sentence
    already exists in `candidate`.
- **G2. Low, words, short.**
  - The problem: when the axis edge is gone, the row says "Box 1 edge (back / top) is gone", but
    the Axis field still reads "about Box 1 edge (back / top)". Main read "Picked axis".
  - The repair: in `body_params` (app/src/sketch_ui.rs), mark the field as missing when the
    pattern's status is that the pick is gone.
- **F2 and F4, carried from round one, the same on main, low, not short.** Save or a tree-row
  click ends the wait without a word, and a second press says "cancelled". This is the class of
  `publish_answer`.

## Part two: the review

- **The bushing.**
  - Main bcf42d04 still builds at once about Y: "3 of 6 cut", 42752.6.
  - The branch waits with the new words. The bore clicked gives 42229.916; it reopens the same
    and saves the same bytes.
  - The bushing has no straight edge (a full revolve with a round hole), so I took my straight
    edge on a box, above.
  - Save while it waits still ends the wait without a word: F2 of round one, unchanged and the
    same on main.
- **The files sweep.** All 44 tracked files with a Circular Pattern were opened, the row pressed, and saved, on
  both builds (`branch2/files.tsv`, `main2/files.tsv`).
  - The label, the volume and the bytes are the same on both in all 44.
  - 40 gave an exact volume. 4 (review-r-work parts) gave no exact in 200 s on either build.
  - 43 are byte-equal to the file. `samples/flange.solid` changes on Save on both builds alike
    (an older format).
  - Only the Axis words differ: on the two sheave files the branch says "the axis of the side
    of Revolve 1 along …" where main says "Picked axis".
- **The default about Y, put back:** 128 of 220 cells fail, plus every geometry cell of
  `reference_kinds`; 5 tests in all.
- **Each repair of this round taken out alone:**
  - F1's refusal: 2 tests fail.
  - The straight line: 40 of 220 cells.
  - F5's words: 1 test.
  - F3's entry: the new guard fails.
  - b95e7ec4: its nested test.
- **One step to the side:**
  - **The seed's own straight edge** (a whole-body box about its own edge): it builds, by hand,
    as above.
  - **A straight edge of another part** (Box 2's edge while Box 1's pattern waits): "Click the
    part being patterned. Circular Pattern of Box 1: click ...". It goes on waiting, and nothing
    is built.
  - **An edge parallel to the seed's axis and through it**: the knob profile revolved 270°, so that its axis line is a real
    edge, "Revolve 1 edge (end / start)":
    - As a whole body, that edge clicked while it waits builds six copies about it, 25564.71. By
      hand, the full knob is 8137.5π = 25564.71, and the seed is 19173.533 = 0.75 of that.
    - It is not refused, rightly: the cut faces move, so the copies are not all the seed.
  - **The axis edge deleted after the build** (a Fillet on Box 1's back/top edges put before Hole
    1 in the older document):
    - The row reads "Circular Pattern 1 (failed)": "Pattern: Box 1 edge (back / top) is gone.
      Choose X, Y or Z in Axis, or recreate the pattern with another pick. Press Use Pick, then
      click a round face, a round edge or a straight edge for the pattern axis".
    - The volume is the Hole's, 23680 (by hand 24000 − 2·(4 − π)·40 − π·4·20 = 23680.0).
    - Main says the same without the Use Pick sentence. The branch's Axis field still names the
      gone edge, "about Box 1 edge (back / top)".
  - **Undo and Redo across the click**: as above, exact each way.
  - **The click while the exact build is pending**:
    - Circular Pattern pressed while the seed is still being checked waits with its question.
    - A flat face clicked then is refused with the question alone.
    - The bore then builds 42229.916.
  - **A round face of another part** (Cylinder 1's wall, plain or Shift): "Click the part
    being patterned ...", and it waits.
- **The runs, one at a time**, at 06c5402a in reviewA. While the tests ran, my mutation builds
  and window probes ran beside them; the load average was 13 to 19. 
  - `cargo test --release --offline -p solid -p solid-engine -p solid-model`: 2,069 passed, 0
    failed, 8 ignored (the app alone: 904 passed, 2 ignored). 12:15 to 13:07.
  - `tools/gate/volumes.sh`: 39 bodies compared, all as recorded.
  - `tools/gate/demos.sh`: 34 passed, 0 did not. It ended at 13:20.

## Probes not run, and why

- A build of the app at f2859de0 alone, for the nested case in the window. I took the engine
  change of b95e7ec4 out in the private copy and ran its test instead, which reports the left-out
  copy. Main's window answer stands for "before".
- The cause of F7. There is no hand-back, and finding it would need a build of the app with each
  lookup taken out, which I did not make.
- "Add a stage" for F3. I only took one out. A new `PatternTool` would need code, not a list entry.
- The four placings in the window. I ran them in the table (220 cells) and drove one placing by
  hand.
