Holds the merge: V1, a loss of work of M1's class on `visit5`. While Use Pick waits for a face, a click on empty space in the view says "Nothing selected", lights nothing in the tree and shows nothing in Properties, and then Delete removes the sketch ("Deleted Sketch 1"; the saved file has lost it). The four do not agree, and the visit table passes over it. Everything the repair set out to do holds on the window.

# Review M, second part: the branch `visit5` (d35412b1) before it merges

Worktree /Users/edwardtan/git/solid-new/.worktrees/v018, detached at d35412b1. Start 18:29:43 PST.
Probes in /private/tmp/claude-501/s/283008210176/scratchpad/reviewM/probes (`four.py` reads the four: the status, the tree's lit rows from a frame's pixels, Properties' Name field, then Delete; `p5_sides.py`, `p5_ordinary.py`, `p5_worker.py`); logs in `v5/`, saved files and frames in `work/v5-*`.

## The disagreement (leads)

### V1. CONFIRMED. Loss of work. Use Pick's wait for a face: a click on empty space says "Nothing selected", and Delete removes the sketch.
- Where: `app/src/visit.rs`, the line the branch kept: `Command::Part(..) => tool.is_some() || self.s.edge_edit.is_some() || visit.repair`. The empty click is a `Command::Part(None)` (`app/src/actions.rs:251-252`), it belongs to the repair's visit, so the visit stays open while the click clears what is shown; Delete then ends the visit (`end_visit` puts back the sketch) and removes it.
- Repeat (`probes/p5_sides.py usepick-viewempty usepick-viewempty2 usepick-empty-shift ctl-viewempty`; file: review L's `face-line.solid`, Sketch 1 on the top of Box 1, plus a Box 2): Top view; press the row Sketch 1; press Use Pick ("Pick a flat face, then press Use Pick"); click empty space in the view: status "Nothing selected", the tree lights nothing, Properties shows nothing (`work/v5-usepick-empty.png`). Press Delete: "Deleted Sketch 1"; Save: the file has Box 1 and Box 2, no Sketch 1. Shift+Delete instead: "Deleted 1 part: Sketch 1". Twice, the same. Control without Use Pick (Sketch 1 selected, click empty space): "Nothing selected", Delete says "Select something to delete", nothing goes.
- Why the table passes: `takes(UsePick, ViewEmpty)` is true (a click in the view is the repair's pick), and `agree()` compares Delete's targets with the lit rows only when no visit is open (`app/src/visit/tests.rs`, `if app.s.visit.is_none()`), so in this cell "the status says nothing, the tree lights nothing, Delete removes Sketch 1" passes. The table asserts the fault as the expected outcome.
- Not new on this branch: the `Command::Part` line is as it was on `main`, so `main` has it too (I did not run `main` for it). It is M1's class: the ruling's invariant ("the rows the status says are selected, the rows the tree lights, the row Properties shows and the rows Delete would remove are the same") does not hold here.

### V2. CONFIRMED. Wrong words (no loss). Use Pick's wait, a click on another part's face: "Selected the top of Box 2", and Delete removes Sketch 1.
- Same file and start; click the top of Box 2: status "Selected the top of Box 2", the tree lights Sketch 1 and Box 2, Properties nothing; Delete: "Deleted Sketch 1". The face is the repair's pick and Sketch 1 is lit, so what goes is lit; the status reads as a selection of Box 2's face.

### V3. CONFIRMED. Wrong behaviour (no loss: Delete asks). The invariant's named gap is a state where three things differ.
- `p5_ordinary.py o3-face-fillet`: click the top of Box 1 (status "Selected the top of Box 1", tree lights Box 1), press Fillet (it waits: "Pick edges on one body to round ..."): the tree now lights Fillet 2, Properties shows no row, the status names nothing, and Delete asks "Delete Box 1 and what is built on it: Fillet 1 and Fillet 2? That is all of Part 1". So the status says one thing, the tree lights another, and Delete would remove a third. The question names everything before anything goes, so no work is lost. This is the "face picked" gap the author listed.

## The four probes on the window
All four now remove the row the person pressed:
- `p2_rowpress.py`: Edges on Fillet 2, row Fillet 1, Delete: "Removed Fillet 1. Box 1 stays", the file keeps Fillet 2. Row Box 1: Delete asks "Delete 3 ..." (Box 1 and what stands on it), cancelled, nothing lost.
- `p4_rowcmd.py`: row Box 2 (another part): "Deleted Box 2", Fillet 1 kept.
- `p4_heading.py`: heading Part 2, Shift+Delete: "Deleted 1 part: Part 2", Part 1 kept.
- `p2_names.py`: Edges open on Fillet 2, row Fillet 1, Delete: Fillet 1 goes, Hole stays, 6207.171 (as by hand).
- Use Pick and a row: row Box 2: "Selected Box 2", Box 2 lit and in Properties, Delete removes Box 2. Its own row Sketch 1: "Selected Sketch 1", Delete removes Sketch 1. Heading Part 2 and Shift+Delete: Part 2 goes. The window holds. A click in the view: V1 and V2.

## One step to each side of "a row belongs to a visit only while a feature tool waits for picks"
- Revolve and Revolve Cut, command first, take the row Sketch 1 (the axis list opens); Escape: "Cancelled. Nothing was changed", nothing lit; Delete: "Select something to delete". The pick never became the selection: holds.
- Mirror, command first, the row Fillet 2: "Selected Fillet 2. Pick a reference plane ..."; Escape: "Feature command cancelled"; Delete removes nothing. Linear Pattern the same. Fillet (command first) with the row Box 2: the same. Hole with the row of a sketch with no points: refused in words, then Escape, nothing goes. Holds.
- Mirror with Fillet 2 selected first, waiting for its plane; the row Box 2: "Selected Box 2" (the wait ends). Holds.
- A row the tool does not want: Revolve waiting for a sketch, the row Box 2: the status keeps "Pick an unused closed sketch ...", nothing lit, Delete: "Select something to delete". The press was refused as a pick in words, and the selection stays empty. Holds.
- A row pressed twice (Edges, Fillet 1 twice): "Selected Fillet 1", lit and in Properties; Delete removes Fillet 1. Holds.
- The tool's own row (Edges on Fillet 2, row Fillet 2): Fillet 2 selected and removed. Holds.
- Shift-click on a row with Edges open: "Selected 2 objects", Fillet 2 (from before Edges) and Box 2 lit; Delete removes both. The same as with no tool open (control). Cmd-click: "Selected Box 2", Box 2 removed. All four agree in each.
- Clicks in the view: Edges, another part's body or empty space: the edge edit's status stays, Fillet 2 lit, Delete removes Fillet 2 (agree). Plane, empty space: Plane's prompt stays, Fillet 2 (selected before) lit and removed (agree). Plane, another part's top: "Created Plane 1 from the top of Box 2", Delete removes Plane 1 (agree). Use Pick: V1, V2.

## The four by hand in ordinary use (`p5_ordinary.py`)
Twelve states, each status / lit / Properties / Delete:
- a face clicked: lit Box 1, Delete asks for Box 1 and all on it (agree).
- a face, then Shift-click a face of Box 2: status names only "the top of Box 2", lit Box 1 and Box 2, Delete refuses "For this pick, select the feature in the tree" (no loss).
- a face, then Fillet: V3.
- a heading: Part 1 everywhere, Delete removes Part 1 (agree).
- an edit and Undo: Fillet 2 everywhere, removed (agree).
- Duplicate: "Box 2 copy" everywhere, removed (agree).
- a Box added: Box 3 everywhere, removed (agree).
- a face, then Plane: Plane 1 everywhere, removed (agree).
- Edit Sketch, Finish Sketch: Sketch 1 lit and removed (agree).
- a face, then Escape: nothing anywhere, nothing goes (agree).
- a face and Shift+Delete: Part 1 goes (agree with Properties).
- a face, then Hole: "Created Hole 1", then Escape: nothing anywhere, nothing goes (agree).

## The repair taken out
I put the old line back (`Command::Pick | PickHeading | Part` belong while `tool || edge_edit || repair`), keeping the rest of the branch:
- The visit table fails 60 of 1,398 cells (172 s). All are UsePick and Edges presses, with "the status names another row" and "rows ... expected ...". The author reports 32: their put-back was not the same as mine (I left the `sketch_pick_target` keep in `commands.rs`).
- On the hidden window all four probes fail again, as in review M: Fillet 2 goes, Fillet 1 goes, Part 1 goes, Fillet 2 goes.
- Reverted; `git status --short` empty; rebuilt.

## The rest
- A build already on the worker: the sheave's Revolve Cut, axis chosen, the row Sketch 1 pressed at once: "Selected Sketch 1", Cut 1 is still made (57009.435), Sketch 1 stays selected. Holds.
- Select first is still each command's input (Sketch 1 then Revolve/Revolve Cut asked for the axis; Fillet 2 then Mirror asked for the plane). Holds.
- The app's test crate: 870 passed, 2 ignored, plus 2 and 5 in the other binaries (307 s).
- `tools/gate/demos.sh` v0.20, v0.33, v0.34: "demos: 3 passed, 0 did not" (188 s).
- `tools/gate/volumes.sh`: "39 bodies compared, 0 not compared, all as recorded" (91 s; 289.8 s of CPU).
- The worktree ends clean at d35412b1; every app started was quit by solid-remote and seen gone.

Clock: start 18:29:43 PST, end 18:44:13 PST (read with `date`).

## Probes not run
- V1 on `main` (the line is unchanged; not run there).
- Use Pick's wait reached from a failed Fillet or Chamfer with a face (only the sketch's wait).
- Mirror waiting for a plane, with a plane's row pressed (no reference plane row in my file; the base planes are buttons, not rows).
- Ctrl-click on a row (Shift and Cmd were run).
- The keyboard route through the tree (arrow keys).
- Whether the cell list of the visit table has other cells where `agree()` skips Delete because a visit is open: I read only UsePick ViewEmpty.
