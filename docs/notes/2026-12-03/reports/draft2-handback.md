# draft2: a typed value belongs to the field as it was when typed (review J2, N4)

Engineer: a fresh Claude engineer (Opus, high effort), from `rulings/draft2-brief.md`.
Worktree `.worktrees/v015`, branch `draft2`, handed back at `bf0f452e` on 2026-12-04 at
about 01:20. **Not merged: reviewed on its branch first** (review K, sent at 01:22).

## The hand-back, as given

**Can this be merged: Yes.** The class is repaired in one place, and its table fails with
the repair taken out. Commits `a64f3572` and merge `bf0f452e` on `draft2`, worktree
/Users/edwardtan/git/solid-new/.worktrees/v015.

**What the reviewer's case really did on the hidden window:** With the mouse, or a
screen-reader press, opening the End list first enters the typed depth ("Blind depth 9
mm"), so End stays Through All. That exact case cannot be reached from the window. The
fault was real for any control changed while the field kept the keyboard: a screen-reader
toggle of Both sides, with 4 typed, saved Blind depth 4. With the repair, the same toggle
with 7 typed shows 10, and the saved file has Mid Plane with depth 10.

**The one place:** `Binding::Property` now carries the row's meaning: every caption, every
row that has a list, every check box, and Other end. So `publish_panel_text` drops the
draft (`panel_text.rs` `Meaning::of`, computed in `refresh_selection_panels`).

**The table:** `app/src/refresh/tests/meanings.rs` builds its rows from the panels as
shown, and its check boxes from the layout. It covers 11 panels and about 98 (row, control
value) pairs. Each pair runs with Return, blur and Escape, with the build's answer
released before and after the change: 588 runs. Each run checks the saved file.
- **Beyond N4 it covers:** Both sides, Reverse, Suppressed, Hole Kind, screw Size and
  depth, Other end, pattern axis and second direction, Mirror plane and Keep/Whole,
  Revolve axis, and Measure as.
- **Repair taken out:** 160 of 174 runs failed across 6 tables, the reviewer's case among
  them.

**Passing:** draft1's tests and finish tests (115 tests), all release targets after the
merge, demos v0.14, v0.23, v0.32, v0.33 and v0.34 (5 passed).

**Left:**
- Sketch Row and section fields.
- Rows a control adds.
- 7 tables last ran before a fixture refactor.
- The full table takes about 20 minutes.

**Shared files touched:** `refresh.rs`, `panel_text.rs`, `field_choices.rs` (`labels` made
`pub(super)`), `refresh/tests.rs`, `CHANGELOG.md`.

## The architect's note

Two things given to the reviewer beyond the usual: the table's time (twenty minutes for
one table is too much for a suite that every merge runs: what makes it slow and the
cheapest honest cut), and the other side of this repair, where it can do harm: a draft
dropped because "the meaning" was computed as changed when the person changed nothing
(a late answer changing a caption or re-making a list).

## Second round, after review K (handed back at `38b00844`, head `eb007ad2`, 2026-12-04, about 02:06)

The review (01:22 to 01:48, `../review-k-repairs-before-merge.md`): clean; the table
passes but took 1,429 s of wall time; a typed value is also dropped by a control that
does not change its meaning (Keep Original, Suppressed).

**Can this be merged: Yes.** Both points are done on `draft2` (`38b00844`; `main` merged at
`eb007ad2`, every target builds).

**Table:** 588 runs, 1,429 s wall, about 7,670 s CPU before; now 131 runs, 114 s wall, 871
s CPU (764 user, 107 sys). Each panel opens one window, reset by Undo between runs. Each
pair runs once with Return; the first pair of a panel adds blur, Escape and the answer
released after. The bracket stays.

**Repair out, failures per panel:** Extrude Cut 8/8, Extrude 8/9, Mirror 5/8, Revolve 3/4,
axis dimension 4/4, sketch Hole 26/33, cylinder Hole 6/27. Every dependent Return run
fails, except two second-direction rows that the toggle hides. Fillet, Chamfer and both
Patterns have no dependent pair, so they pass.

**Opposite fault (drop on every refresh):** 9 of my 14 tests fail, and 11 of `draft1`'s.

**Fields that name their controls** (`panel_text::depends_on`): extrusion End and Depth,
Extrude Draft, Hole Diameter and bore rows, cylinder From end and Angle, pattern Count and
Spacing, Revolve Angle, Mirror Offset, Fillet and Chamfer size, dimension Value.

**Fallback:** planar Hole X/Y, sketch Hole Points and Sketch, primitives, Shell and Rib,
Plane, other patterns, sketch point and outline fields.

**Is it lost:** no, in all three (file Offset 7.25): rename of another row, another part
answering, the Undo command.

**Checks:** app tests 869 passed; demos 5 of 5 passed.

**Reviewed again before its merge** (review K, 02:07 to 02:19): clean. The table run twice
and one panel alone: identical outcomes, 131 runs, about 170 s of wall time on the busy
machine; with the repair out, the author's failures exactly, and the runs that still pass
are the ones that should; a control a field names drops its draft and stands in the file,
one it does not name leaves the typed value to be committed; nothing from the brief's
list is missing from `depends_on`. Not run: planar X/Y, the opposite fault, Sketch Row and
section fields.

**Merged by the architect at 02:27** (no conflict). On the merged tree: every target
compiled; the app's tests: 876 passed, 0 failed; `tools/gate/demos.sh` on v0.14, v0.23,
v0.33 and v0.34: all four passed.
