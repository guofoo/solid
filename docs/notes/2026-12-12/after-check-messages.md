# What each worker is sent after the release check of v0.34.3 (written 2026-12-12 while the check runs)

The architect's messages, ready to send when the check has ended and a place is free
(at most five at once). Each is to an engineer who already has its brief, worktree, rules
and report folder; each ends with the same hand-back form as before. Review AL's prompt
is `review-al-refgone2-fifth-read-prompt.txt`, `arc1`'s is `arc1-codex-followup-3.txt`,
the port's is `port1-round-after-review-aq-brief.md`.

## `refgone2`, round 5, Part B (the split edge), to its Opus engineer

Part B, as ruled in N-243 and N-238. Your answer on the stored ends decided where the
rule goes: at the root.

1. **In `edge_match::find`: for a name stored without ends, the edges that the row's
   other picks are found as are not taken out of its candidates.** A pick without ends
   was the whole of what its two faces had in common when it was picked
   (`Bindings::unique_edge_name`), so another pick between the same two faces can only
   have been made after the edge was split and is a piece of this pick's own edge. It is
   found when one candidate stands and has split when several do. One condition; say in
   the comment why.
2. **Before anything else is built on it, show that no stored part builds differently:**
   the 104 lines of the `refgone` table, the tracked parts' round trip, the volumes
   script, and a count over the tracked parts of rows that hold a pick without ends
   beside another pick between the same two faces (I expect none). If one changes, stop
   and send me the part.
3. **Then N-238's rulings on top:** a click in Edges on a piece of a lost, split edge
   takes that pick's place (the lost pick leaves the row with the click; the other piece
   is one more click); a click elsewhere leaves it lost "until Take Away Lost takes it
   out", which is true again by 1; Escape leaves the row as saved; Undo after Return
   brings the saved pick back. The engine reports a split pick's pieces
   (`LostAs::Split` carries them); no kernel type crosses into `app`.
4. **The table** from lists (Fillet, Chamfer; 2 and 3 pieces; which piece is clicked; a
   second click on another piece; exits Return, Escape, Undo, Redo, save and reopen),
   each cell asserting the saved picks, the status's words and the volume against a hand
   figure. The session's part and figures: `review-al-4-evidence/parts/d-edit.solid.unchecked`,
   the lower piece alone 36132.843 mm3, both 36105.889, the row failed 36161.814
   (`dresults.py.txt`). Rule-outs: 1 out (the click makes the saved pick the other
   piece); 3 out (the pick stays lost beside the piece).
5. The changelog piece says it under `## v0.34.4`, and that v0.34.3 has the fault.

Part B is its own commits, after `ee72fda7`, which review AL is reading meanwhile: do
not rewrite or amend anything at or before that head. Narrow runs while you work (the
engine's whole crate, since you change it; the model's `refgone`; the app's
`edge_edit::`). Whole runs are not asked yet: they are made once on the tree that
integrates this version's branches.

## `seed1`, round 3, the rest, to its Opus engineer

The one rule is taken as built. What is left, in this order:

1. **The table, generated from three lists and not one**, as your own notes say: the
   `Command` enum; the panel's boxes that are not commands (`property_actions`: Whole
   body, Keep original, the rib's flip, separate body, Use Pick); the typed fields
   (`FieldExit`). For each entry: can it change which repeats are idle? If it can, a
   cell (the receipt names exactly the repeats newly idle, on a Hole with a Pattern of
   it and a Mirror of that, each off in turn). If it cannot, one cell per group
   asserting that nothing is added. An entry the generator cannot drive is listed by
   name with the reason. The generator fails when the enum gains a variant that is in
   neither list (so a new command cannot slip past it).
2. **Creation cells for Mirror and Circular Pattern** on a seed that is off (the
   reviewer's steps: its `create.txt`), and a Mirror of an idle Pattern; the advice to
   change the plane is not said of a suppressed Cut.
3. **The oracle's "idle" from the model:** a cell showing that a live row whose caption
   ends in " is suppressed)" by a fault is not excused.
4. **The set kept between refreshes (`State::idle_seen`).** It is state, and state can
   be stale. Cells: a file opened with idle repeats (nothing is said at open); New;
   Recent; a recovered document; a second window's document if there is such a thing;
   an edit refused (the set is not advanced past what the receipt said); Undo of an
   edit that made a repeat idle, then the same edit again (said again). If any of these
   says the sentence when nothing became idle, or is silent when something did, that is
   the fault to repair first.
5. Then `git merge main` (v0.34.3 will be tagged) and narrow runs. Whole runs are made
   once on the tree that integrates this version's branches.

## `smalls2`, the rest, to its Opus engineer

1. **B: the run-on edge is named.** A field on the engine's build error carries the
   engine's lasting name of the edge the narrow face is beside; the model words it from
   the source body's mesh as Edges words a pick. The cells you have gain the name. The
   panel's "1 edge" says what was picked and, where the fillet runs on, that it does and
   over how many edges.
2. **A (2), the bar's cap:** three lines at most; over that it ends after the last whole
   sentence that fits, and the words that end it say that there is more and that the
   rows carry it; the receipt of the edit, which comes first, is always whole.
3. **A (3), the table** over every status string the status table's cells generate, at
   1320 by 900 and at the smallest window the app allows: the text shown is the string,
   or ends at a sentence's end with the closing words; the longest string, with its
   frame, in your hand-back. If the fit cannot be computed in a test, say so and make
   the three longest strings steps of a demo script that grabs frames.
4. **The tree's ellipsis and the panel's wrap get cells** (they are held by frames only
   so far): a caption of forty letters; the idle mark's sentence when `seed1` is merged
   (its panel sentence is cut after "makes" on that branch today: your wrap is what
   shows it whole, and `seed1` does not merge before you).
5. **D.11 stays unbuilt**, as you found (my ruling's condition, "certain", is not met:
   a Separate body extrude is accepted). One line in the changelog piece.
6. `git merge main` (v0.34.3 will be tagged). Narrow runs; the demo `v0.11` since you
   changed its script. Whole runs are made once on the tree that integrates this
   version's branches.

## `testtime1`, to its Codex engineer (when a Codex place is free)

Your hold was right, and the condition that failed was mine and wrong (decision N-244):
the old harness does not give the same takes twice, so no change could have matched it.

1. **Is any passing state systematically unseen?** Tests D, E and F, five runs each
   way, and the named case of A (twelve waiting rows with Sketch 5 unmarked before
   settlement 60), three runs each way. A status and tree pair seen in **every** polling
   run and in **no** notice run of the same interval is systematic: name it, with the
   two answers whose arrival hides it, and stop there: I rule (a hand-off for that pair
   in the test's own callback, or accepted because the window's thread cannot see it
   either). The reverse (seen only with notices) is listed too.
2. If none: the whole of the three status modules with the wait in, once: every settled
   observation compared with a polling run of the same modules (the digest of settled
   observations only), CPU and real seconds in the form of table 1.
3. **Table 3, for the next ruling:** for each of the three modules, the exact builds
   that repeat a document already built in the same process (count, CPU, real seconds
   on the test's critical path), and whether each is behind a gate the test holds (so
   that when its answer is computed does not change what a take sees) or not behind one.
   No cache is built.
4. `git merge main` first (v0.34.3 will be tagged).
