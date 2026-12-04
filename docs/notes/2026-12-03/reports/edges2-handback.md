# The repairs of Edges: hand-backs of branch `edges2` (2026-12-03, 14:48 and 15:57; merged at 16:04)

By a Claude engineer (Opus), not the one who wrote Edges. The architect's record of the
engineer's two messages. The brief is `../rulings/edges2-brief.md`; the findings are the
second pass's 3, 7, 8, 16 and 17.

**Can this be merged: Yes** (both times). First head `ba9e1c69`: every target built;
`tools/gate/demos.sh` 34 passed; 2,075 tests, 0 failed; the table of volumes 38 as
recorded; nothing under `vendor/`; no demo script changed. Twelve tests in
`app/src/edge_edit/tests.rs`, seven of them failing before the repair; rulings 1 to 4
checked on the hidden window with frames and the saved file read after each Finish.

**How the set is kept.** Edges holds the stored edges as the feature stores them (a point
in its frame and the lasting name), which of them were taken away, and the edges added;
never the numbers of the edges on screen. The lit edges are worked out again on each new
drawing. A named edge is found only by its name.

1. With the exact body replacing the preview, Finish applies what was chosen; Fillet and
   Chamfer volumes match hand figures; Finish with nothing changed leaves the same file,
   revision and Undo text.
2. The panel shows "every edge" and Edges lights and counts all 12; taking one away
   stores the other 11 by name, and the status says so once. Fillet of 2: 23,701.687 to
   23,734.879; Chamfer of 2: 23,328 to 23,401.333. At a corner where only two edges are
   rounded: the solid common to two quarter cylinders, 2 r^3 / 3, in place of
   pi r^3 / 6 (a chamfer: a^3 / 3 in place of a^3 / 4).
3. A lost edge shows as "2 edges, 1 lost" and the status names it; it stays exactly as
   saved, and the feature fails, until the new **Take Away Lost** button takes it out
   (on the window, 23,982.832 afterwards).
4. After Finish, input waits in the input queue and is then an ordinary click or key;
   another command leaves Edges through `leave_feature_pick`.
5. A suppressed feature: refused, "Fillet 1 is suppressed: Unsuppress it, then press
   Edges to change its edges".
6. Rolled back: "Roll Forward to the end of the part, then press Edges to change the
   edges of Fillet 1".

Shared files: `commands.rs` (the end of Edges calls `leave_feature_pick`),
`commands/picking.rs` (`leave_feature_pick` ends Edges and is `pub(super)`),
`refresh.rs` (the count, the button, a status line when the body arrives), `finish.rs`
(a new `edge_set_job`; a stale answer resets Edges), `deferred_input.rs` (one method to
hold input until the answer), `main.rs` (Return and Escape go to Edges only before
Finish). Not done: "every edge" lights the drawn sharp edges, and its match with the
kernel's list is tested on a block only; a lost edge's reason still ends "press Use
Pick", the engine's wording.

**The test that failed once.** The architect's first merge failed one of the new tests
in the app's whole suite (it passed alone) and was taken back. The engineer: the test
was wrong, not the product; these tests ran no display worker, so `failures` never
filled and the check rested on the status line, which later messages can replace. Finish
now starts the display worker in the test and waits until `part_round_running` is
false, then checks the row's failure; eight checks in six tests changed. Five runs of the
app's suite: 833 passed, 0 failed each. Second head `68364133`.

Architect's note: the second merge had two conflicts in the changelog (resolved). On the
merged tree: the app's suite twice, 836 passed and 0 failed each time, and
`tools/gate/demos.sh` on `v0.34` and `v0.20` (2 passed).
