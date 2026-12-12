# Review AO, second read of `points1` (trial merge bbc78556 = main f54e593e + points1 c5812de4)

Started 08:41:11 PST 2026-12-12 (date). Worktree clean at bbc78556.
Branch since the first read: 3e3467ee (merge of main), 406b3af1 (repair: relations.rs `Relations::choose_sizes`, `join_sizes`; typed_ends_tests.rs), c5812de4 (changelog).

## Working notes

### Build
`cargo build --release --offline -p solid -p solid-remote-client` 08:42:14 to 08:42:44, exit 0 (one warning from main's merge: `row_notes` never used, app/src/patterns.rs:704; not this branch).

### 1. Finding 1 replayed on the hidden window (scripts/p4_legs.py, 08:43)
Sketch Front; Line click (-60,-40), `30 0` Return, `20 90` Return, Escape; Line click (-60,-40), `36.0555 33.69`:
- cue "Segment 36.056 mm at 33.69 degrees, 1 corner. The typed end joins Point 3, at (-30, -20) and ends the line"
- Return: "Joined at (-30, -20). Segment 36.056 mm at 33.69 degrees. Closed outline. The length and angle follow from the join and were not added"; "Under-constrained: 2 degrees of freedom", "1 closed outline, area 300 mm2".
- saved: horizontal(1), vertical(2), length(1)=30, length(2)=20; nothing else (no guide points either). Rows: "Length 1 = 30 mm", "Length 2 = 20 mm".
- Undo "Undo edit to Sketch 1. Selected Sketch 1" (open at 2 points); file differs from before the join only in id counters (next_ids [4,3,5] -> [4,4,5], next_outline_id added), as any Undo; Redo "Redo edit to Sketch 1", file byte-identical to the joined one.
- Length 1 = 35: "Length 1 = 35 mm. Sketch 1 has 2 degrees of freedom left. Point 1 can still move", area 350; diagonal 40.311289 (hand sqrt(35^2+20^2) = 40.311289).
- Length 2 = 25: accepted, area 437.5, diagonal 43.011626 (hand 43.011626).
- Finish, Extrude (10 mm default): exact volume 4375.0 mm3 = hand 35*25/2*10.

### 2. Repair taken out (08:43:36 to 08:44:19; `git show 406b3af1 -- app/src/sketch_tools/relations.rs | git apply -R`, restored by `git checkout -- app/`)
`cargo test --release --offline -p solid -- joined_sizes_by_freedom_target_and_act joined_axes_by_freedom_and_act`: "24 joined sizes, 18 failed", "8 joined axes, 4 failed", 0 passed 2 failed (logs/r2-ruleout.log).
Failing cells: every Length, Angle and Neither cell at the three targets by Return and click (18); the four `held` axis cells. Both cells pass in all four Keep::Both cases and the four unheld axis cells (correct: nothing to drop).
On content: panics at typed_ends_tests.rs:301 (stored set (length, angle) differs) x8, :308/:309/:310 (receipt lacks the "follows from the join" words) x10, :387 (axis receipt words) x4; the open-end Neither cell's saved geometry shows the old over-definition: Length(3, 36.0555), Fix(4), Fix(5), Angle(4,3,213.69).

### 3. The four cases, my own table (probe_ao2_tests.rs `ao3_join_sizes_by_hold`, 08:45:57; logs/probes3.log)
Start S = end - (30, 20), typed `36.0555 33.69`, by Return and by click (results equal for both acts in every row), saved file read back:
| target | S held by | freedom before -> after | stored | said |
| open end (end of another line, free) | nothing / on a fixed line / on a fixed circle about the end / on a fixed circle, singular / Fix | 6->4, 5->3, 5->3, 5->3, 4->2 | length and angle | nothing (none left out) |
| origin | nothing | 2->0 | length, angle | - |
| origin | on a fixed vertical line | 1->0 | length | "The angle follows from the join and was not added" (at Escape, logs/probes4.log) |
| origin | on a fixed circle about the origin | 1->0 | angle | "The length follows ..." (the end joins the circle's centre, a sketch point, not the origin) |
| origin | on a fixed circle, singular (length stationary) | 1->0 | angle | (said at chain end) |
| origin | Fix | 0->0 | neither | "The length and angle follow ..." at Escape |
| part corner | same five holds | 2->0, 1->0, 1->0, 1->0, 0->0 | as for the origin | as for the origin, plus "Snapped to the part" |
Every stored size edited +5 on the saved file: Ok in every row. Every dropped length added back: "The driving dimension is redundant" and freedom unchanged. No size stored that takes no freedom; none dropped that takes one.
- The engineer's "converted corner" (Part, Angle cell): the test sets Distance(S, corner) with the corner taken through `part_snaps(..).draw_relation`, which turns the part corner into a sketch point of the sketch (a part point). The typed end then joins that sketch point (shares it, ends the line), not the part corner by Coincident. This is exactly what a designer gets by dimensioning to a part corner first, so the designer's case is covered. The unconverted corner with angle only is reached in my singular-circle row: Coincident to the part point, angle stored, length dropped, by Return and click.
- At the origin and a part corner the chain goes on, so the note comes in the receipt that ends the chain (Escape: "Kept as an open path ... The angle follows from the join and was not added"), not in "Joined at (0, 0). ..." itself.

### 4. One step to the side (logs/probes4.log, probes5.log, probes6.log)
- Order: at the origin with S on a vertical line, either size alone would take S's one freedom; the length is kept, the angle dropped, as the changelog orders it and as said at Escape.
- Axis: S fixed, `30 0` free, `20 90` onto T held on a fixed vertical line (1 freedom): Length 2 kept, vertical dropped, "The vertical direction follows from the join and was not added", Return and click alike. With the repair out the same chain stores Vertical: Line 3 while it takes no freedom (probes5-ruleout.log).
- FINDING A, the note is lost on a click close. Line, click (-30,-20), `36.0555 33.69` Return (joins the origin, goes on), `30 180` Return, click (-30,-20): "Outline added: 1 horizontal, 1 vertical, 2 length dimension, 1 coincident with the origin"; saved: H2, V3, Coincident origin, Length 1 = 30, Length 2 = 36.056; the joined side's angle is not stored and not said. With S fixed: "Outline added: 1 horizontal, 1 coincident, 1 length dimension, 1 coincident with the origin. The closing side is already held, and was given no direction": both sizes dropped, not said. Same at a part corner (two more rows). Cause: commit_outline appends `omissions` only in the `retained` branch (Line and Effect::Path); a click on the chain's first corner commits Effect::Add. Contrary to N-211 and the changelog's "The receipt says which sizes were left out". Sizes and part are right (freedom 0, nothing wrong); a sentence is missing.
  Order here: the closing side's automatic Vertical is asked (add_only_what_holds) before the joined side's sizes, so it takes S's freedom and the joined side's typed angle gives way. With the repair out, both joined sizes were stored and side 2's typed 30 gave way to the close instead ("The length of Line 2, 30 mm, follows from the close").
- FINDING B, a refused size refuses the whole side. Legs typed `30 0`, `20 90` (Escape), then Line from (-60,-40): `18.027756377319946 33.69006752597977` Return (free, half the diagonal), `18.02775 33.69` Return or click (joins (-30,-20), collinear): "Refused: the constraints cannot all hold. Conflicts with Horizontal: Line 1, Vertical: Line 2, Length 1 = 30 mm, Length 2 = 20 mm, Length 3 = 18.028 mm, Length 4 = 18.028 mm." The joined side's length takes no freedom (singular), so by N-211 it should be left out and said; instead `choose_sizes` returns None on the first refused trial (`trial(...)?`) and the edit is refused. Escape then repeats the same refusal four times and the chain stays in progress; Backspace then Escape keeps the free half ("Kept as an open path"). Not a loss of saved work. The same refusal and Escape loop with the repair taken out (probes5-ruleout.log), so it came with round 1's join, not with this repair; main does not join at all.
- Hair: `30` (no angle) with the pointer level, onto a point 0.0003 mm above: free target "Length 1 = 30 mm", "Angle 1 = 0.001°" stored (no Horizontal: the side is 0.00057° off the axis); both ends fixed: both left out and said. As in round 1; noted only.
- Designer's clicked legs (scripts/p1_designer.py new, 08:52): "Joined at (-30, -20). Segment 36.056 mm at 33.69 degrees. Closed outline" (no note), saved Length 36.05551275463989 and Angle 213.69006752597977 with its guide, Extrude 3000.0; the saved file is byte-identical to the first read's (cmp).
- Undo/Redo across the new receipt: item 1 above (window); probe ao2_undo_plain_and_joined passes.

### 5. First read's probes on this tree (logs/probes3.log, 16 passed)
All AO/AO2 lines equal the first read's (logs/probes1.log, probes2.log) except the typed-legs rows, which changed as intended: edits of Length 1, Length 2 accepted (points move), no Angle row, receipt ends ". The length and angle follow from the join and were not added".

### 7. What the close2 and arc1 engineers must know (reading only; `git merge-tree` of bbc78556 with close2 6d67e980 and arc1 ee60bcdf both conflict in relations.rs, arc1 also in CHANGELOG.md)
- `choose_sizes` calls `self.add_only_what_holds(&trial)` and reads `trial(..)?.0`. close2 changes that function to `(swing, trial_of -> Option<Trial>, holds)` and the trial to a `Trial { freedom, ties }`: the merge must thread `swing` and `holds` through `choose_sizes` and read `.freedom`.
- Join sizes are decided after `add_only_what_holds`, so close2's closing-direction trade (N-157, N-191) and its `holds` check (N-182) never see the joined side's sizes; a joined side's size is added only if it removes a freedom left after those. If close2's `holds` is to judge the final set, it must run after `choose_sizes`.
- `choose_sizes` refuses the whole edit on any refused trial (`?`), with `restore_draft`, before main's fallback that keeps snapped joints and before arc1's `required` (TangentArc) refusal. With a join in the chain, the base trial failing also refuses (Finding B's mechanism).
- The trial closure now records `failure` on every refused trial, including those `add_only_what_holds` tolerates; the message shown is the last one.
- `commit_completed` gains `omissions: &mut String`; `commit_outline` appends it only in the `retained` branch (Line, Effect::Path). arc1's early `return format!("{receipt}. {message}")` for a tangent arc comes before that branch, so a chain with a tangent arc and a joined typed side would lose the note, as a click close already does (Finding A).
- In `relations()` the typed-segment hunk now sends a joined side's sizes to `join_sizes` and sets `at.free = true` afterwards; arc1's Segment::Arc hunk (`free = true` for a constructed arc) sits in the same loop.
- `choose_sizes` passes `&self.inferred[..n]` as the kept set, so the `tried` cache keeps the last accepted copy; close2's closure must keep that contract.

### 6. The changelog piece (c5812de4), sentence by sentence
1. "Return or a click joins the typed end to a sketch point outside the chain being drawn, the origin or a part corner when the gap is less than 0.0005 mm (0.000 mm at the window's precision)." True by the 40 cells and my probes, with one nit: a gap typed as 0.0005 joins (ao_threshold: 0.0005 joins, 0.0005001 does not), so "at most" is the exact word. The chain's own first corner is excluded by "outside the chain being drawn" (true: self-close probe, Return leaves it open).
2. "Hold Alt to place it freely." True (first read, unchanged code).
3. "The receipt gives the joined side's length and angle." True.
4. "Each size is kept only if it removes a freedom, length first, then direction." True in every row of item 3 and the axis rows; where a trial is refused the side is refused instead (Finding B), which the sentence does not cover.
5. "The receipt says which sizes were left out." FALSE on a click close of a chain that joined the origin or a part corner (Finding A, four rows). At the origin and a part corner it is said only when the chain ends.
6. The clicked example: "Joined at (-30, -20). Segment 36.056 mm at 33.69 degrees. Closed outline", 3000 mm3: true (window, byte-identical file).
7. "Type the legs as `30 0` and `20 90` instead, and the joined side follows both leg lengths. Changing Length 1 to 35 mm makes the diagonal 40.311 mm." True (window: 40.311289; Length 2 = 25 gives 43.011626; Extrude 4375 = hand).
8. "For a larger gap the end stays where typed. Choosing Coincident keeps the line, and the second click takes the nearest other point within reach." True (first read; dimensions.rs and picking.rs untouched by 406b3af1).
9. Still open, Coincident `36.0655`: true in the first read; not re-run on this tree (code untouched).
10. Still open, self-close: Return leaves it open, saved gap 0.0000443 mm (first read, and ao2_self_close unchanged on this tree); "Clicking the first corner instead closes the outline": true (probe ao7: `30 0`, `20 90`, click (-60,-40): "Outline added: 1 horizontal, 1 vertical, 2 length dimension", 1 outline).
11. Still open, "Angle 1 = 213.69°" where the angle is kept: true (designer replay saves Angle 213.69006752597977; row "Angle 1 = 213.69°" in the probes).

### Runs on bbc78556 (each with CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4)
- `cargo test --release --offline -p solid -- sketch_tools:: sketch_ui:: tests::seam`: 192 passed, 0 failed, 926 filtered out (08:52:57 to 08:54:38; 1:41.01 total), logs/narrow2.log. Includes typed_ends_by_target_distance_and_act (the 40 cells), joined_sizes_by_freedom_target_and_act, joined_axes_by_freedom_and_act, four tests::seam tests.
- `cargo test --release --offline -p solid-model --test opens_as_main --test sketch_file_roundtrip`: 3 passed, 7 passed (08:54:52 to 08:55:07).
- My probes (probe_ao_tests.rs, probe_ao2_tests.rs, probe_ao3_tests.rs, copied in and removed after): 16 passed, then 3, 1, 1, 1; logs/probes3..7.log.
- Window: scripts/p4_legs.py and scripts/p1_designer.py on the release build, hidden, private folders; each app quit through the remote ("app exit 0") and pgrep found none after.

### Not run
The app's whole crate; the engine's and model's whole suites; demos; the volume gate; health_table, orders, meanings. Coincident `36.0655` not re-run. close2 and arc1 not built or merged (item 7 is reading only). No window check of Findings A and B (unit level only).

## Verdict: Not clean
No loss of work; no wrong part or number. One false sentence (5) by Finding A. Finding B is a ruling gap off the changelog's path, from round 1.
