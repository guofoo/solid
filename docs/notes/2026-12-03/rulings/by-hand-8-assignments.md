# The eighth by-hand session's findings: who has what (2026-12-03, 18:45)

The report is `../by-hand-8-on-v0.34.md` (21, 18 and 15 of 25, 25 and 20; the seventh
session gave 22, 19 and 16). The tester's files are in `../by-hand-8/parts/` and its
pictures in `../by-hand-8/pics/`. Decision N-099: the next batch is v0.34.1 and it is
repairs only. Each finding goes to the engineer who wrote that code, with a ruling that
names the class and not the instance. Every engineer first repeats the tester's steps on
the hidden window and says what really happens: a tester's account has been wrong twice
before in a way that shaped a ruling.

The second pass of review J (`../review-j2-codex-written-repairs.md`) found four small
faults; they are in the table too (J2-N1 to N4).

| Findings | Engineer | Branch, worktree | Ruling |
| --- | --- | --- | --- |
| 1 (Revolve Cut refuses its part, then takes a projected line as its axis: a wrong part), the second half of 4 (a cut that leaves two pieces says nothing) | Claude, who wrote Revolve Cut | `revcut2`, `.worktrees/v019` | Extrude Cut and Revolve Cut find their part by one function, walked by one table of sketches; an axis is taken without a question only when the person drew exactly one centreline, and a projection of the part's edge is never counted as a centreline and never taken silently (Revolve too); a cut that leaves its part in more pieces than it had says so when it is made and whenever a rebuild makes it so |
| 2 (Delete ... only leaves a part with no body, bosses still drawn, no repair), "Sketch 5 (waiting for Rib 1)" left after Delete 6, top-five item 3 (a sketch whose reference is gone cannot be repaired) | Claude, who wrote Delete | `delete3`, `.worktrees/v016` | After any Delete a part has the body its remaining buildable rows make; what stood on the deleted row fails with its reason and names the repair, nothing waits for a row that is neither building nor failed; the view never shows a body the document no longer holds; the repair the bar promises works, or the bar does not offer "only" |
| 3 (a chamfer on a rim cut by a slit: 0.013 off, and our own STEP of it will not import), 7 (a plain bore's third decimal is one too high), the bracket reading differently native and from STEP | Claude, who wrote the digits | `digits3`, `.worktrees/fixhist` | First say which is wrong, the body or its measure, against a closed form checked twice; the window writes only digits it can vouch for, on every body, so the bound counts the measure's own error; a file we export is one we can import, or the export says which face it cannot vouch for; no kernel change without a commit of its own and the architect's review |
| First half of 4 and top-five item 1 (a cylinder's outline, or another sketch's line, cannot be picked in a sketch), top-five item 4 (Collinear), the notice "Line 4, a centreline, moved 10 mm" about a projection, a radius listed as a "Distance"; J2-N1 (a feasible typed value refused), J2-N3 (the notice after Undo) | Codex, the sketch's engineer (session `01a238e5-b4cb-7bf2-b95e-802cf4cdbfbc`) | `sketch8`, `.worktrees/audit` | `sketchhabits-followup-sketch8.md` |
| 5 (Edges says "2 edges, 2 lost" on a chamfer that is built), Edges not naming the edge under the pointer | Claude, who wrote the second round of Edges | `edges3`, waits for a place | What Edges lights and counts and what the build binds come from one resolution: "lost" in Edges means the build cannot find it |
| 6 (a Circular Pattern of an Up to Next Hole fails when a copy lands on an existing hole, with a false reason), "abc" in a Hole's field, Hole pressed first while rolled back; J2-N2 (a 0.5 Hole through a cylinder of radius 1000 reads "about") | Codex, the Hole's engineer (session `01a232d8-b29d-72f0-9919-f6ab05b24a21`) | waits for a Codex place | A copy that has nothing to remove is left out and said, and does not fail the others |
| Plane taking its second reference only with Shift, the new Plane jumping to the top of the tree, Plane giving no reason for refusing a round face; the close question not naming the document; Measure from a hole's rim to a face; mass properties while rolled back | Claude, who wrote Plane as a command and the status | waits for a place | to be written |
| J2-N4 (Return in a typed depth after End was changed puts End back to Blind) | Codex, the input queue's engineer (session `01a239a8-ac64-70a2-b29b-250524857319`) | waits for a Codex place | A draft belongs to the field as it was when typed: changing what the field means drops it |

Running at 18:50, five in all: the third pass of review I (Codex, since 17:55),
`revcut2`, `delete3`, `digits3` (Claude), `sketch8` (Codex).

The architect checked one thing before ruling: the clamp's saved bore circle is exactly
radius 10 at (0, 14) (`by-hand-8/parts/clamp-built.solid`), so the bore's 0.001 is not the
sketch solver's tolerance; it is in the body's measure.

## Added at 19:30: the third pass of review I

The review is `../review-i3-second-repairs-and-revolve-cut.md` (Codex, 17:54 to 19:24;
verdict "withdraw v0.34"; all 22 of the second pass replay as repaired; 18 new confirmed
findings: three of loss of work, four of wrong geometry or numbers, eleven of wrong
behaviour). Decision N-100: the tag stays, the record says what v0.34 does, the grade is
76, and v0.34.1 waits for the repairs, a release check and one hour of the reviewer on
the acceptance tables. Each finding went to the engineer already at work on that code,
as a message; the rulings in short.

| Findings | Engineer | Branch, worktree | Ruling |
| --- | --- | --- | --- |
| 1, 2, 10 (a cancelled Plane, a Revolve's axis question left, a worker's refusal, or Use Pick switched to Plane: the pick stays selected and Delete removes it) | Claude, who wrote the picks' mechanism | `fixh3`, `.worktrees/v017` (started 19:28) | What the person selected and what a tool has picked are two things; a visit runs from the press to its end by any exit and its questions are part of it; one function ends a visit; the test is a table generated from the lists of tools, stages and exits, by saved bytes |
| 3, 4, 9 (a Loft's sketches deleted unnamed; a nested cutter's delete moves a Hole 4 mm; a projection re-pointed to the wrong survivor) | Claude, `delete3` (running) | `.worktrees/v016` | One plan prints every receipt; each entry of the table is tested by every route to it and on what is observed to go, stay and move; one function chooses the survivor |
| 8 (after a Revolve Cut about the sketch's own axis the sketch cannot be edited: the allocator is not committed) | Claude, `revcut2` (running) | `.worktrees/v019` | A transactional commit copies the whole of what it prepared, by one function |
| 5, 13 (the bound too small on crossed drills, far too large on flat stock), and a test with a fixed 120 seconds | Claude, `digits3` (running) | `.worktrees/fixhist` | The bound is measured per kind of inexactness; the test compares the rendered numeral with closed forms |
| 6, 14 (Take Away Lost removes a good edge while only a preview is drawn; a Finish on an approximate body drops an untouched edge's name), with the by-hand session's "2 edges, 2 lost" | Claude, who wrote `edges2` | `edges3`, waits for a place | "Lost" is decided only on the exact body, by the resolution the build uses; while only a preview is drawn Edges says it is checking; a commit never erases a name it was not told to remove |
| 7 (a point clicked on a crossing is put on a grid point beside it and tied to other lines) | Claude, who wrote the ties | waits for a place | What the status names before the click is what is saved: the grid never overrules a tie the status has named |
| 11, 12 (the status counts ten waiting where the tree shows twelve; two parts with one heading) | Claude, who wrote the status and the names | waits for a place | One count, from the rows; every heading that is made goes through the one check |
| 15, 16, 17, 18 (a demo's helper that ends it early; spellings that pass the three guards) | nobody | | Not taken further (N-100); `docs/ARCHITECTURE.md` now says what the guards hold |

Running at 19:30, five in all: `revcut2`, `delete3`, `digits3`, `fixh3` (Claude),
`sketch8` (Codex). Load 18 at 19:27.

## Added on 2026-12-04 at 00:30: the Hole's pattern copy, the ruling on a row whose copies all miss

`hole3` (a new Claude engineer, `.worktrees/v017`; brief `hole3-brief.md`) handed back
"No" after building the rule for a copy with nothing to cut, because two earlier demos
(v0.11, v0.16) and one model test expect a copy off the part to fail the whole row, and
it asked before changing them. What it found on the designer's case: the copy at 90
degrees lands in Hole 2; its drill found its start where the axis first meets material,
the far wall of the bore, went through the hub there, found no void, and the whole
pattern was refused. Beyond the case: a Blind copy over an existing hole used to be
drilled into the far wall, a wrong part with nothing said.

The ruling sent back: **a repeater builds what cuts, says what it left out, and fails
only when it made nothing.** A row that repeats a cut builds every copy that has
something to remove and leaves out one that has not (in a void, off the part, no gap for
Up to Next), saying how many of how many cut and which did not and why. If none of the
row's own copies cuts (the seed not counted), the row has made nothing: it is failed with
the true reason and passes its body on, as before; so a Mirror whose one copy lands off
the part still fails. An earlier demo's or test's expectation is changed only where this
rule changes the outcome, and each change is listed with its old and new words.

Also started at 00:06: `draft2` (a new Claude engineer, `.worktrees/v015`; brief
`draft2-brief.md`: a typed value is dropped when another control changes what its field
means; the reviewer's N4, End going back to Blind) and `digits4` (the digits' engineer,
`.worktrees/v019`: which of the bracket's three volumes is right; whether a mirrored body
is measured wrong; the approximate Mirror's digits).
