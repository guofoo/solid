# Brief: `smalls2`, sentences that are cut off, and sentences that say the wrong thing

From the architect, 2026-12-12. Decisions N-188 (5), N-192 (4), N-193 and N-204 (in
`docs/DECISIONS.md` on `main`). A repair for v0.34.4. Read `AGENTS.md` first.

Every item is something a designer or a reviewer read on the window and wrote down. The
sources: `docs/notes/2026-12-11/by-hand-13-report.md` findings 5, 6 and 7 (its parts and
pictures are beside it: `by-hand-13-parts/` kept as `.solid.unchecked`, `by-hand-13-pics/`);
`docs/notes/2026-12-11/review-an-smalls1.md` (its one minor finding);
`docs/notes/2026-12-11/review-al-refgone2-codex.md` (the notice cut at 1320 x 900).

The items are in the order of what they cost the designer. **A is the piece; B and C are
each one sentence made true; D is a list to be worked from the top and cut where the hour
runs out, each cut item left as a line in the changelog.**

## A. What is said can be read whole

The session's finding 5: one row's notice overflows the bar and ends "... count o"; the
same notice in the row's panel stops after two lines ("... check the"); two failing parts
with no notice already overflow ("A 20 mm fillet ne"). Pictures `s4-7-overflow.png`,
`s7-3b-twofail.png`; parts `s4-twofail`, `s7-threefail`. Review AL met the same at
1320 x 900 with an edge's notice. The status table (`app/src/refresh/tests/health_table*`)
holds what the bar says as a string; nothing holds that the string can be read.

**First, the cause, by a run and a frame, before any change:** what cuts the bar's text
and what cuts the panel's (a label of one line, a fixed height, a clip); what the platform's
label can do (wrap, measure its text); how wide the bar is at 1320 x 900 in characters of
its font. Write it in your report's first section.

**The rules:**

1. **A panel shows its sentences whole.** At 1320 x 900 and at the smallest window the app
   allows, every sentence a row's panel carries is on the screen entire: it wraps onto as
   many lines as it needs, and a panel taller than its place scrolls.
2. **The bar never stops inside a word, and never drops a sentence without saying so.** It
   wraps onto a second and a third line when it needs them (the view gives up the height).
   If three lines do not hold it, it ends after the last whole sentence that fits, and the
   words that end it say that there is more and where (the rows carry it). The receipt of
   the edit, which comes first, is always whole.
3. **Held by a table, not by a frame of one case.** Over every status string the status
   table's cells generate, at 1320 x 900: the text shown is the string, or ends at a
   sentence's end with the closing words. If the fit can be computed in a test from the
   layout, the cells are tests; if it can only be judged on the real window, say so and
   make them steps of a demo script that grabs frames, with the longest three strings by
   name. The longest string of the table at that size is in your hand-back with its frame.

If rule 2's wrap costs more than the bar's own files (the view's layout, the viewport's
size, a redraw on every status), stop and send me what it touches before building it.

## B. A fillet's failure names the edge the narrow face is beside

Finding 6, part `s7-fillet`: a fillet picked on the near straight edge of the link runs on
round the tangent loop; at r5.5 to r11 it fails with "The face of Extrude 1 is 5 mm wide
beside this edge", and the picked edge has 11 mm beside it: the 5 mm is beside the far
edge. The panel says "1 edge".

**The rule:** "this edge" is said only of an edge that was picked. Where the narrow face is
beside an edge the fillet reached by running on, the sentence says so and names that edge
as the Edges panel names edges. The panel's "1 edge" says what was picked and, where the
fillet runs on, that it does and over how many. The same for the second failing part's
sentence in the same finding. Cells: the link at r4 (builds; the session's hand figure
19598.262), r5.5 and r11 (fail, naming the far edge), and a fillet whose own picked edge is
the narrow one (still "this edge").

## C. Fillet's panel says what Return will do

Review AN: with a part's last row selected, Fillet's panel says "Picked: Hole 1" where
Return rounds every edge of that part (the part and the volume are right). The panel says
what Return will round. It is listed under v0.34.3's known limits in the changelog: take it
off the list in your changelog piece.

## D. The small words (from the top; cut where the hour runs out)

1. "Renamed to Corner holes. 4 of 4 holes cut": a rename's receipt is the rename alone
   (N-175 (2): true and one sentence too many).
2. "Linear Pattern 1: Hole 1 repeated 2 times ... 3 of 3 holes cut" with Count 3 (and
   "repeated 5 times" for a Circular Pattern of 6). One thing, two numbers. The sentence
   says the number the panel's Count holds, or says "copies" of what it counts.
3. A circle's receipt "Outline added: 1 coincident with the origin" leaves out the
   Diameter 1 = 100 mm it made; a circle on a face says "Added closed outline". One form
   for both, and every relation and dimension the tool added is in it.
4. Delete Plane 1 asks with "That is all of Part 1, and what other parts build on it" when
   no other part builds on it. The clause is said only where it is true.
5. "... or choose X, Y or Z The right button offers ...": the full stop.
6. An angle typed 91 shows "Angle 1 = 89°" (part `s3-typed-angle`). Find the cause. If it
   is the side chosen when the dimension is made, the dimension shows the number that was
   typed. If it is anything else, report and leave it. The same family (review AO of
   `points1`, finding 3, added 2026-12-12): a side typed at 33.69 and joined onto a point
   shows "Angle 1 = 213.69°", and a typed -60 on a closed outline shows 300°.
7. A sentence that starts with a row's name is capitalised by its first byte
   (`crates/model/src/document/finish_edges.rs`, two places). A row renamed to start with a
   letter outside ASCII: what is said? Repair if it is wrong. (Repaired on `refgone2` at
   `2d81c3e3`, N-192: this item is dropped if that branch is merged when you start.)
8. "Length 3 = 32 mm" beside "The length of Line 3, 52 mm ... was not added" (part
   `s3-L-return`): dimension numbers do not follow line numbers. Not asked: list it.

## The cells and the rule-outs

Each of A, B, C and each item of D you repair has a test that fails with the repair taken
out, shown by a run. A status string that the status table holds and that you change is
changed in the table, and the hand-back lists each changed expectation with the item that
allows it; none is changed for another reason.

## Where, and the rules

Your worktree and branch are given in your prompt, with the rules that are not negotiable.
UI code reaches geometry only through `engine`; nothing under `vendor/`. `seed1` (in work
beside you or merged before you) adds a mark and a sentence for a repeat whose seed is
switched off, in `app/src/combine/tree.rs` and `app/src/patterns.rs`: D.2 is in the same
file; merge `main` before your whole runs and say what met.

## Hand back

At most 300 words, **Can this be merged** first; A's cause and what was built, with the
longest string and its frame; B, C and each item of D as repaired, cut or left, with its
cell and what it fails without; the runs with counts, wall time and the head (the app's
whole crate; the model's and the engine's whole crates if you touched them; the 34 demos;
the 39 volumes as recorded); the changelog piece under v0.34.4; what you did not run.

---

## Added on 2026-12-12 at the start of the work (decision N-239)

What two later sources read on the window, in the same family. Same rules as above: a cell
that fails with the repair out for each one repaired; cut from the bottom where the hour
runs out, each cut item a line in the changelog.

**A, a fourth rule: the tree never cuts a caption without a sign** (decision N-237;
picture `docs/notes/2026-12-12/seed1-c-link-mark.png`). At the tree's default width a row
reads "Mirror 1 (Cut 1 is suppres": cut inside a word, with nothing to show that it was
cut. The rule: a caption that does not fit ends with an ellipsis at a place it can be
read to, and the whole caption can be read somewhere without changing the window (say
where: the row's panel already carries the name and, for a mark, its sentence). First the
cause, as for the bar: what cuts it, whether the tree's width can be changed by the
designer, what the platform's label offers. The mark's words are another branch's
(`seed1`, not merged when you start): you repair the cutting, with any long caption (a
row renamed to forty letters shows it on `main` today).

**D, three more items** (the fourteenth by-hand session,
`docs/notes/2026-12-12/by-hand-14-report.md`, findings 4, 5 and 2; its parts beside it
in `by-hand-14-parts/`, kept as `.solid.unchecked`):

9. A projected edge clicked in a sketch says "Selected centreline. Press Delete to remove
   it". It is not a centreline. The sentence names what was clicked as the sketch's own
   list names it.
10. The status says "Depth 20 mm" of a depth of 19.9996 while the panel's field shows it
    right. A size in the status is the size as the panel shows it: one function for both.
    Look for the same in the other sizes a receipt says (a length, a radius, an angle), and
    list what you find.
11. *Report, do not build:* Roll Back to before a Pattern, Sketch on Face on the Hole's
    body, Extrude Cut: refused ("Linear Pattern 1 repeats this feature. Insert before its
    seed or after Linear Pattern 1"), after the sketch is drawn, and the sketch is left at
    the top of the tree to be deleted by hand. Where is the earliest step at which the
    refusal is known (Sketch on Face at that position?), and what would it touch to say it
    there? Three lines in your hand-back; the architect rules.

**Beside you:** `refgone2` (a fifth round, in work) changes `app/src/patterns.rs`,
`app/src/edge_edit*` and `crates/model/src/document/finish_edges.rs`; `seed1` (in review)
changes `app/src/combine/tree.rs`, `app/src/patterns.rs` and the oracle of the status
tables. Keep D.7 dropped (it is repaired on `refgone2`). Touch `finish_edges.rs` only if
B needs it, and say so.

**The hour:** a release check runs alone on this machine this afternoon and waits for
every worker. At 15:30 by `date` you stop, with everything committed on your branch, the
tree clean and nothing of yours running; you are resumed after the check. So today: A's
cause (the bar, the panel and the tree) written down, then C, B and D from the top with
narrow runs only. The whole runs named under "Hand back" come after the check.
