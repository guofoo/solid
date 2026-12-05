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

## The review before its merge, and the second round (2026-12-04)

**The review** (the reviewer who found M1, 18:29 to 18:44;
`review-m-visit5-before-merge.md`): M1 repaired in all four probes on the hidden window.
Held for V1, the same kind of loss by another door: while Use Pick waits for a face, a
click on empty space says "Nothing selected" and Delete then removes the sketch; the
table passed over it because it compared Delete with the screen only when no visit was
open. V2: wrong words on a click on another part's face. V3: the gap the engineer had
named. The ruling sent back: what is on the screen is what Delete acts on at every
moment, tool open or not; `end_visit` never puts back what the screen no longer shows;
the table presses Delete after every step; and if the rule cannot be held without
keeping picks apart from the selection, say so in a hand-back of "No".

**Second hand-back (`c8d4327a`, about 20:08):**

**Can this be merged: No.** V1, V2 and V3 are repaired on `visit5` (c8d4327a, main
merged). But the rule cannot hold for a face picked with no tool open unless the
selection and the picks are kept apart. I tried making Properties show the row the tree
lights. That broke v0.23: Up to Face uses the picked face as a reference for the Extrude
shown in Properties. So the face is two things at once: what the tree lights and Delete
removes (Enclosure stock), and a reference for another row. Properties is back on the
selected row. This is the one case the table lets pass, and the changelog names it.

**The rule as built:** `State::after_visit` (visit.rs). A visit's end puts back the
earlier selection only if the tree still lights all of it. While a tool is open, its
picks are said "Picked: ..." and Properties never shows them. Fillet or Chamfer pressed
over a face starts with nothing selected.

**The every-step check:** first run, 66 of 1,398 cells failed. All were my oracle, which
ignored the exit's own Undo or Delete. A later run failed 180 cells: Properties was
showing rows a tool held (Hole, Plane, Mirror, Revolve). Fixed.

**Repair taken out:** all of this round: 844 cells fail, V1's cell among them. Only the
end-of-visit check: 205 fail.

**Window:** V1: "Nothing selected", Delete removes nothing. V2: "Picked: the top of Box
2", Sketch 1 lit and removed. V3: nothing lit, nothing removed. The four M1 probes hold.

**Checks:** test crate passed 870. Volumes all as recorded.

**Demos:** 31 of 34 passed on the full run. The 3 that failed were mine (v0.23, v0.33,
v0.34). After the fixes they pass on reruns. v0.34 now expects "Picked: edge". The other
31 were not rerun on the final build.

## The architect's reading

The "No" is the answer the brief asked for where the rule could not be held whole, and
it is held everywhere but one named case: a face picked with no tool open is both what
the tree lights and Delete removes, and a reference for the row shown in Properties (Up
to Face, since v0.23). That is the debt decision N-103 already names (a tool's picks and
the person's selection are one set), seen from another side; it is not the family of
"something puts back a selection the screen no longer shows". The branch goes to its
reviewer as it is: if the review finds no loss of work in the named case or anywhere
else, it merges and the case is a known problem of this version, with the structural
change the first work after the tag; if it finds one more loss of this family, the
structural change is made before the tag.

**Reviewed again before its merge** (20:10 to 20:32; `review-m-visit5-second-round.md`):
clean. V1 and V3 repaired on the hidden window, V2 right, the four M1 probes hold. The
named case (a face picked with no tool open) is a known problem and not a loss of work:
Delete asks before it removes more than the row the status names and the tree lights,
and Properties edits only the row it shows; it has been so since v0.34. With the round
taken out, 958 of 1,398 cells fail and V1 comes back on the window; `after_visit` always
putting back fails 429. What the table still lets pass: the named case, any state with
Delete's question open, and statuses other than "Selected" or "Nothing selected" (so
"Picked: X" is not checked); and it compares each step with a model of Delete that
shares Delete's deciding functions, it does not press Delete. All 34 demos pass on the
branch; the app's test crate 870; volumes as recorded.

**Merged by the architect at 20:37** (no conflict; the changelog's known problem
corrected as the reviewer said: Properties shows the part's last feature). On the merged
tree: every target compiled; the app's tests, 877 passed, 0 failed.
