# visit5: what the person selects while a tool is open is what is selected (review M, finding M1)

Engineer: a fresh Claude engineer (Opus, high effort), from `visit5-brief.md`. Worktree
`.worktrees/fixhist`, branch `visit5`, handed back at `d35412b1` on 2026-12-04. **Not
merged: reviewed on its branch first** (the reviewer who found M1, in `.worktrees/v018`).

## The hand-back, as given

**Can this be merged: Yes.** The M1 repair is on `visit5` (head d35412b1, main merged in).
The visit's table fails without it. The four probes now remove the row the person
pressed. The test crate and the three demos pass.

**What M1 did:** I ran it on the hidden window and it happens as reported. The tree shows
"Selected Fillet 1", but Delete removes Fillet 2. With Part 2's heading pressed,
Shift+Delete deletes Part 1. The cause: a row press counted as part of the Edges visit.
It ended the edge edit, and then `settle_visit` -> `end_visit` put back the selection from
before the tool. Use Pick's wait for a face had the same fault (32 cells in the table).

**The rule:** it lives in `belongs_to_visit` (app/src/visit.rs). A row or heading belongs
to a visit only while a feature tool is waiting for picks. Otherwise the visit ends before
the press runs, so the row pressed is the selection. `end_visit` is still the one end.

**The invariant:** after every step of every cell, the status, the tree's lit rows,
Properties and Delete's rows must agree. It also found that Fillet or Chamfer opened with
a face selected lost that face when left. Delete then said "For this pick...". Repaired in
`begin_feature_pick`. A gap: the status and Properties are not checked while a face is
picked (Properties shows the part, the tree shows the feature). This is listed as a known
problem.

**Table:** 15 tools, 59 tool/control/stage walks, 10 exits plus 8 presses (presses end in
Delete or Shift+Delete), 1398 cells (584 before). With the M1 repair taken out, 32 cells
fail (Edges and Use Pick x other part's row, same part's row, both headings x both ends).
With the face repair taken out, 102 cells fail.

**Checks:** test crate 870 passed, 0 failed. Demos v0.20, v0.33 and v0.34 passed. Every
target builds. Nothing under `vendor/` changed; volumes not run.

**Left:** the known problem above, and no Use Pick probe on the window (only in the
table).
