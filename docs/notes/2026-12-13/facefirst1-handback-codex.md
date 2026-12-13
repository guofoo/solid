# `facefirst1`: the hand-back (Codex, a fresh engineer), 2026-12-13

The engineer's final message, word for word, as it reached the architect (the work ran from 09:32 to 11:35; head `7222ff6b` on the branch `facefirst1`, cut from `main` at `1748e7a6`). The brief it answers: `facefirst1-brief.txt` (decisions N-290, N-291). What followed: one point of the law corrected by the architect before the review (`facefirst1-codex-followup-1.txt`, decision N-292).

---

FeaturePicker opens a Visit with separate picks, Select highlighting, hover words and a cue. Escape, a repeat or another command ends it, though views normally stay and empty clicks exit. Held presses replay after the solve receipt, and Sketch on Face fits the formless picker with its own empty-click and view rules.

Local commit `facefirst1@7222ff6b`.

(a) **built** select-first controls start immediately.  
(b) **built** Flat/Take checks cue and highlight. Also tested unusable preselection.  
(c) **built** Flat, PlaneView, PlaneRow × Take match receipts and saved bytes.  
(d) **built** Round, Edge, Nested, Body, Heading, Empty check refusal words, retention and retry.  
(e) **built** Escape, 88 TOOLBAR_COMMANDS entries and sketch row match controls for document, selection, Undo and command result.

9×91 including Take = 819 cells. Without repair, Flat/Take and preselection failed on the old prompt.

**Next click taken**

Fillet yes  
Chamfer yes  
Shell yes  
Hole yes  
Sketch on Face yes  
Linear Pattern yes  
Circular Pattern yes  
Mirror yes  
Plane yes  
Section On Face yes  
Extrude Cut yes  
Revolve yes  
Revolve Cut yes  
Sweep yes  
Rib yes  
Loft yes  
Measure yes  
Roll Back no  
Remove Feature no  
Use Pick no  
Edges no  
Edit Sketch no  
Extrude no  
Duplicate no  
Union no  
Cut no  
Intersect no  
Delete no  
Shift+Delete no

Ten status setups (`status.txt`) correctly replace “To sketch on a face, pick a flat face of a part of its own” with “Click a flat face of a part of its own or a plane to start a sketch.” Then “Selected the top of Box 2” becomes “Line: click the corners. Return closes the outline”. Four rollback warnings survive. Checking’s “Hole 1 failed and is left out. Every other feature of Part 1 that is not suppressed is built” yields to the editor per N-159. No expectations changed.

Hidden README saves matched byte-for-byte (2,576 bytes) across v0.34.3 select-first and both HEAD orders. Inspected `first.png`. Plate copies matched.

**Passed, real/user/sys seconds**  
Narrow 176 96.28/143.29/6.36  
Demos 13 617.06/350.40/42.90  
App 1,285 5920.79/19846.45/539.08  

Skipped volumes, other demos and four ignored tests (three timings, solver replay). Clean tree. Nothing left running.
