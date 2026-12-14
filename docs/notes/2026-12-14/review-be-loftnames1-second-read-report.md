# Review BE, second read of `loftnames1` (Codex, gpt-6.3-astra, session 01a274d3), 2026-12-14 09:41 to 10:23, on the trial merge `2eaa804d`

Saved by the architect from the reviewer's last message and the second-read part of its report file, unchanged. Its regression test, its two unit tests of the unproved side, the seed part and the outputs named are kept in `review-be-evidence/second/` (parts named `.solid.unchecked`).

## Last message

Not clean — reopening a patterned or mirrored Loft can move a Fillet or Chamfer to the opposite edge.

**The two original findings are repaired for direct Loft references.** Redrawing Line 1 retained the Fillet at 3399.051252 mm³ and the sketch extrusion at 48 on +X. All six edit cases behaved correctly through Undo and Redo. Both asymmetric finishes, Shell, one-face Hole and `loft-start` reopened correctly.

**The remaining fault is in `old_loft`.** A copied side has both a section and an instance parent. The reader accepts only one parent, discards the valid name and falls back to the stored point.

| Hidden window | Centre Y before → after reopen |
|---|---:|
| Fillet | 9.980 → 10.020 |
| Chamfer | 9.988 → 10.012 |

Both volumes remained unchanged. My regression test failed all six separate-copy, joined-copy and mirror cases.

The table independently derives its expected lines from geometry. All 80 window readings agreed. Removing translation failed 120/320 cells, restoring `old_loft` failed 5/11 and the swap, removing the section parent failed 320/320, and breaking either section branch failed 160/320. **Both guesses for an unproved side escaped the existing tests.** I supplied two tests that catch them.

Tag files resaved identically. The tag loses newer names on backward opening, with no additional feature data lost. The changelog's general reopening promise remains inaccurate.

**Passed / seconds:** engine 461/401, loftsides 4/8, loftnames 4/2, refsay 1/40, refgone 32/430, finish_ties 6/7, promises 10/83, combine 31/13, volumes 39/267, demos 6/750.

No requested second-read probe skipped. Whole model, facade, app, unrelated demos and the ignored timing test were omitted. The edit matrix used model APIs.

All 55 direct windows quit and were verified gone. Git status empty, no commits, nothing running.

[Continued report and evidence](file:///private/tmp/claude-501/s/283008210176/scratchpad/codex/review-loftnames1/report.md)

## Report (the second read)

## Second read — trial 2eaa804d, 2026-12-14

Not clean — reopening a patterned or mirrored Loft can put a Fillet or Chamfer on the opposite edge.

### Wrong part on reopen (N-101, N-334)

Start with `second/patternfilletseed.solid`, a 10×10×20 Loft patterned twice along X at 20 mm spacing. Pick the 20 mm edge at (25,5,10), shown as “Loft 1, copy 2 of Linear Pattern 1 edge (Line 2 / Line 3)”. Add Fillet 2 or Chamfer 1. Set Linear Pattern 1's Y position to 10. Save and reopen. The finished edge goes from Y 15 to Y 5. The window warns that an “old loft name does not identify a section”. It gives no indication which edge now carries the finish.

| Hidden release window | Volume both times (mm³) | Body centre Y saved → reopened (mm) |
|---|---:|---:|
| Fillet | 3982.832 | 9.980 → 10.020 |
| Chamfer | 3990 | 9.988 → 10.012 |

`second/uiFillet/part.solid` and `uiChamfer/part.solid` are the window saves. The corresponding `open` folders hold second saves with pick_names removed and version 13 → 10. See `repeatFillet.out`, `repeatChamfer.out` and the frames. Independently, with radius 1 the surviving sharp vertical midpoint switches (25,5,10) → (25,15,10) in `further.out`. The regression test at the end of `corners.rs` fails all six cases on this trial, both finishes on separate and joined linear copies and on a mirror (`corners.out`).

`crates/engine/src/exact/names.rs:148,172–179` and `src/names.rs:90` give the side both its section and an instance. `crates/model/src/file/names.rs:305–331` accepts only a singleton section parent. It discards the entire pick and uses its former point. Preserve the section when checking a name with valid instance parents, including nested copies and edge ends. Keep rejecting a sectionless side. Test the retained edge, bytes and open notes.

**Main separately.** First parent 5cb30e28 gives a Loft side no name. Its point-only behaviour already allows a jump during a move. This branch introduces the valid saved side name and drops it at reopen. The latter decides this review.

### Replays and other shapes

Both right-first and reversed outlines gave four correct names. Model edits with Undo and Redo restored the original state and repeated each outcome in `replay.out`.

| First-section edit | Sketch on Face and Fillet |
|---|---|
| Replace Line 1 with same ends | Stay +X, 48 and 3399.051252 mm³ |
| Move referenced Line 2 | Follow +X, 48 and 3639.256655 |
| Replace Line 2 | Both gone |
| Add fifth segment before it | Triangles, sketch cannot verify, Fillet gone |
| Redraw whole loop starting right | Both gone |
| Widen first rectangle of equal pair | Stay +X, 48 and 5877.328376 |

Explicit and implicit closing edges, Rectangle and path, different section orders, offset, face to datum, and off-centre cases each had four correct names. Three sections gave 0/4. Splitting one line into two collinear halves gave triangles, 0/8 named with the first split, 0/4 with only the second split. The previous sketch said “could not verify” and Fillet “is gone”. Undo restored both. Identical five-line sections gave five separate exact faces, each on its own line (`variants.out`).

### Independent checks and put-backs

`loftsides.rs:58` takes distinct face vertices in the first sketch plane and checks at least two on a finite sketch line by cross product and projection. It does not use the recipe's rectangle or side order. The widening comparison uses fresh +X and +Y picks in the same engine, so it checks location without independently deriving volume.

I opened ten model-built parts and picked every side in Select and Measure. The expected line came from the extreme sketch midpoint along the view direction. All 80 readings agreed. Each digit below is a line number, in order −Y, +X, +Y, −X (`picks.out`, `variants.out`).

| File | Corner, traversal | Sections | Redrawn line | Read |
|---|---|---|---|---|
| cell0 | lower right CCW | unequal | — | 4123 |
| cell1 | lower left CW | unequal | — | 4321 |
| cell2 | upper right CW | equal | — | 2143 |
| cell3 | upper left CCW | equal | 2 | 5341 |
| cell4 | lower left CCW | unequal | 1 | 5234 |
| cell5 | lower left CW | equal | 4 | 4321 |
| cell6 | lower right CW | unequal | 3 | 1452 |
| cell7 | upper left CW | unequal | 2 | 3514 |
| cell8 | upper right CCW | unequal | 4 | 3412 |
| cell9 | lower left CCW | equal | 1 | 5234 |

Each removal ran alone with restoration and clean status between runs (`mutations.txt` and individual diffs).

| Change | Observed failure |
|---|---|
| Translation out | 120/320 and Line 1 redraw |
| Previous old_loft | 5/11 reopens and swap |
| Section parent out | 320/320, 5/11 reopens and swap test |
| Equal index shifted | 160/320 and edits |
| Unequal index shifted | 160/320 and edits |
| Guess at absent entry or produce a guess | Both survived all four tests |

**Coverage finding.** A five-line path stops before the four-corner rectangle mapping. The table never exercises a missing mapping. `none.rs` injects one unmapped slot beside a known slot in Origins. It passes on the trial and fails when the slot is guessed (`probeGood.out`, `probeGuess.out`).
`ambiguous.rs` calls the producer with a zero-width rectangle, so two lines coincide and two have zero length. It passes as written and fails with four guessed indices (`producerGood.out`, `producerBad.out`). These isolate both clauses at unit level. Neither synthetic input is a user-built valid Loft.

### Files and the merged recipe

- Hidden windows on a 20×14 to 10×8 taper with upper centre (2,1), moved +10 Y, retained the 20.322 mm edge between Lines 2 and 3 and resaved identical bytes. Fillet 2 stayed at 3383.146 mm³ with centre (0.768,10.376,8.029). Chamfer 1 stayed at 3390.135 with centre (0.782,10.387,8.034). See `asymFillet.out` and `asymChamfer.out`. The merged recipe kept the finish ordering code and the Loft translation. All six finish_ties cases passed.
- Shell 704, one-face Hole 1968.584 and repicked loft-start moved 12 mm, 78228.771 → 76450, all resaved identically. The reopened window still said “no longer ends at the side of Loft 1 along Line 4” (`notice.out`). Twelve direct model saves matched after reopen, with move, Undo and Redo on each side of the save (`results.txt`). All eleven exchanged-section probes reported gone (`further.out`).
- Tag → trial, cap Hole 1937.168 and side Fillet 1995.708 both byte-identical. Removing the section parents by hand gave the expected old-name warning, point fallback and version 13 → 10.
- Trial → tag, 13 files (`settled.out`). The tag warns “uses its stored point because its old loft name does not identify a section” on finishes, Shell and one-face Hole. The asymmetric finishes fail at their stored points. The moved square Fillet changes corners. The tag loses pick_names on resave, including loft-start, with automatic version changes. No other feature data lost. The two-edge Hole and both patterns fail, sketch extrusions wait, and those files resave identically. This is older-reader behaviour.

**Changelog.** The redraw and direct reopen examples held. The two new limitations on exchanged sections and older point picks agree, though 9.961 → 10.039 describes the body's centre. The general reopening promise is false for copies. Users can save a correctly finished copy and reopen it with the opposite corner cut.

**Passed / wall seconds** from `suite.txt` and `times.txt`, release, offline, four threads. Engine 461/401, loftsides 4/8 (320 sides, 8 edits, 11 reopens), loftnames 4/2, refsay 1/40, refgone 32/430, finish_ties 6/7, promises 10/83, combine 31/13, volumes 39/267, demos v0.6, .10, .14, .18, .27 and .34 together 6/750. The extra copy regression failed as described above.

**Limits and cleanup.** No requested second-read probe skipped. No whole model, facade or app rerun, ignored combine timing test, unrelated demos or repeat of first-read-only gates. The edit matrix and creation of the ten outlines used model APIs, with Select and Measure in real windows. No exhaustive nested-copy tests. All 55 direct windows quit remotely with pgrep clear. Demo gate finished. Empty git status, no commits, no remaining jobs. Evidence is under `second/`.
