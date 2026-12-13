# By-hand session 15 (Opus 5.5), 2026-12-13, on `main` before the tag of v0.34.4 (fixed build of `d236c6bb`): nothing should stop the tag; marks 24, 23, 16

The designer's hand-back, word for word, as it reached the architect at 09:09 (the session
ran from 08:34:01 to 09:09:11 by its own clock; the brief gave it 85 minutes). Its brief:
`by-hand-15-brief.md`. Its notes as it went: `by-hand-15-notes.md` (they hold two
observations the report leaves out: Save pressed with Edges open drops the pick in hand,
and a typed size behind a close that may lose the close's receipt). Its parts:
`by-hand-15-parts/` (under `.unchecked` names, decision N-131); its pictures:
`by-hand-15-pics/`. What followed: decision N-290.

---

Yes. A SolidWorks user can build a part on this build without a guide. The first thing that trips them: pressing Sketch on Face and then clicking a face only selects the face, and Sketch on Face has to be pressed a second time.

**Times (from `date`):** started 08:34:01, ended 09:09:11, 2026-12-13. I did all seven steps.

**Should anything stop the tag today? No.** No work was lost. No wrong part or number appeared silently: about 35 volumes, each equal to my hand figure to every digit shown. No crash, no hang, and no `ui find` took longer than about a second. Nothing the fourteenth visit found to hold has gone back. Crash recovery also works: Open Recovered gave the unsaved state at 25175.

**Step 1**
- **A, rounded lug (`parts/a-link.solid`): finished.** One chain of lines with a tangent arc, closed on its first corner. Then a Hole, a Fillet, and a notch Cut put in under the Fillet with Roll Back. Hand and shown agree at every row: 18283.185, 17497.787, 17463.451, 16997.787, 16978.902.
- **B, plate (`parts/b-plate.solid`): finished.** A Hole, a Linear Pattern, a Mirror and a Chamfer: 24242.832, then 24202.832, equal to hand.
- Each command that makes a row said what it made, once.

**Step 2 (busy sketches): holds.** Each close or end showed "Solving sketch", then its receipt, then the answer to each press in order (Undo, F, Save, a row). Pressing fast and pressing slowly saved identical files (`cmp`), twice. One thing I could not settle: once, a size typed with Return during "Solving sketch" left only "Click the first point before entering a size" on the bar, with no receipt before it. I could not show that the typing landed inside the wait.

**Step 3 (Arc in a chain): holds.** The (30, 20) cue and receipt match, and so do the refusals straight ahead and behind. Clicked link: 4 Tangents, 2 degrees of freedom, 21323.893. Typed link: 25068.583. One Undo takes the whole chain and Redo brings it back. Still open lines 2 and 3 are true as written. I did not try the near-tangent figures, because clicks snap to whole millimetres.

**Step 4 (seed off): holds.** On B and on a copy of the old d-edit, the row marks, the panel sentence and every receipt match the entry. That covers Undo, Redo, Roll Back and Roll Forward, the Pattern off, deleting an idle Mirror and undoing it, and Whole body. Every volume matches hand (25560, 25333.805, 38274.329).

**Step 5 (split edge): holds.** On the old two-pieces part, clicking the lit upper piece leaves the lower alone at 36132.843. Undo gives 36105.889 and Redo 36132.843. Escape leaves the file identical (`cmp`). Put back, Take Away Lost (refused with a true reason), adding an unrelated edge and Chamfer pieces all matched hand (16982.336, 23817.832).

**Findings (b) and (c), worst first**
1. **(b) The pick does not mention the tangent chain.** On `parts/s11-f2.solid` (copy of a-step1), Fillet, then click the front-right vertical edge. The panel says "1 edge, 8 mm in all" and the bar "Created Fillet 2". The volume becomes 17344.726, because the whole top outline is rounded (picture `pics/y1.png`). That follows the documented tangent-chain rule, which SolidWorks also follows, but nothing says it beforehand.
2. **(b) A piece cut in two is called "changed its ends".** On `parts/s9-lostplus4.solid`, Mirror Cut 1 on a part whose Fillet holds one piece. The Mirror goes in before the Fillet and cuts that piece in two. Edges says the edge "has changed its ends". A click on a piece only adds it ("2 edges, 1 lost") instead of replacing it, so Take Away Lost is needed too. After Return the same sentence appears twice on the bar.
3. **(b) Sketch on Face needs two presses** (above).
4. **(c, small) A dropped typed length goes unmentioned.** With all four sides of a rectangle typed, the receipt names only Line 3's length as dropped. Line 4's typed 30 is not kept either, and nothing says so.
5. **(b, small)** Both pieces of a split edge get the same words, "(Line 2 / end)", so the receipt cannot tell you which piece. The Mirror's end-face notice says "copy 2 of Mirror 1" for a Mirror that has one copy.

**The fourteenth visit's findings**
1. Repaired: one piece clicked gives one piece rounded.
2. Not repaired: the cut between a Hole and its Pattern is refused the same way. It is listed in v0.34.3's known problems, and the listing is true.
3. Not tried.
4. Not tried.
5. Not tried.
- The first-corner click after typed sides now closes the outline, so last visit's first trip is gone.

**What I reached for and did not find:** a preview of a fillet's tangent chain; new features going at the end of the tree (a Mirror goes right after its seed); a second Pattern of the same Hole; a tangent-arc preview; setting the radius before a Fillet made from a preselected edge is created.

**Marks**
- **It does what it says: 24/25.** Every claim in the entry I tried held, except the unproven typed-size case.
- **It tells the truth: 23/25.** Every figure was right, but "1 edge, 8 mm" and "changed its ends" mislead.
- **A SolidWorks user without a guide: 16/20.** Sketch on Face, Mirror placement and the chain without a preview each cost a step.

**Not done:** the entry's examples on review files (tag42, tag-switch) that I do not have, the near-tangent figures, the 25/26-arc join cue, and visit findings 3 to 5. No app of mine is running: pgrep found none at 09:09. Notes are in `/private/tmp/claude-501/s/283008210176/scratchpad/tester15/notes.md`.
