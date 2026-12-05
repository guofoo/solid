Clean: no loss of work and no wrong part or number confirmed on `visit5` at c8d4327a. V1, V2, V3 and M1 are repaired on the hidden window, every demo passes, the app's test crate passes, and the volumes are as recorded.
The named case (a face picked with no tool open) is a known problem a version can ship with: Delete asks before removing more than the row the status names and the tree lights, and Properties edits only the row it shows. It was so on v0.34 and on `main`. Its one fault is that Properties shows the part's last feature: not the row pressed, not the row lit. The changelog's sentence should say that, not "the Extrude whose Up to Face it is".

# Review M, fourth part: `visit5` again (c8d4327a), before it merges

Worktree /Users/edwardtan/git/solid-new/.worktrees/v018, detached at c8d4327a. Start 20:10:10 PST.
Probes in /private/tmp/claude-501/s/283008210176/scratchpad/reviewM/probes: `four.py` (status, the tree's lit rows read from a frame's pixels, Properties' Name field, then Delete), `p5_sides.py`, `p5_ordinary.py`, `p2_rowpress.py`, `p4_rowcmd.py`, `p4_heading.py`, `p2_names.py`, and this round's `p6_named.py`, `p6b_upto.py`, `p6c_tip.py`, `p6d_side.py`. Logs in `v52/`.

## V1, V2, V3 and the four M1 probes, on the hidden window
- V1 (Use Pick waiting, empty space clicked): "Nothing selected", nothing lit, Delete: "Select something to delete"; Shift+Delete the same. Repaired. With the round taken out (below) it comes back on the window ("Deleted Sketch 1").
- V2 (Use Pick waiting, the top of Box 2 clicked): "Picked: the top of Box 2"; the tree lights Sketch 1 and Box 2; Delete: "Deleted Sketch 1". The words now say the face is the tool's pick, and Delete removes Sketch 1, the row Use Pick is for, not the picked face. The four agree in the ruling's sense: what is selected (Sketch 1) is lit and removed, and the pick is said as a pick and never removed. One thing remains: the tree lights the picked body (Box 2) the same way it lights the selection, so in the tree alone a pick and a selection look the same.
- V3 (a face clicked, then Fillet): nothing lit, Properties empty, Delete: "Select something to delete". Repaired.
- Use Pick then Escape: "Cancelled. Nothing was changed", Sketch 1 lit, Delete removes Sketch 1 (it was selected before Use Pick, and it is lit): agree.
- M1 probes: `p2_rowpress` (Fillet 1 pressed with Edges open on Fillet 2: Fillet 1 goes; Box 1 pressed: Delete asks "Delete 3", cancelled); `p4_rowcmd` (Box 2: "Deleted Box 2"); `p4_heading` (Part 2, Shift+Delete: Part 2); `p2_names` (Fillet 1 goes, Hole stays, 6207.171). All hold.

## The named case: a face picked with no tool open (`p6_named.py`, `p6b_upto.py`, `p6c_tip.py`)
What it is, on the window: clicking a face selects the part's body row (its last feature) with the face as a pick. The tree lights the feature that made the face, the status names the face, Properties shows the selected row (the part's last feature), and Delete acts on the lit feature.
- A part Stock + Union 1 (a boss) + Union 2 (a second boss). Union 1 pressed in the tree (Properties: Union 1), then the front of Stock clicked: status "Selected the front of Stock", tree lights Stock, Properties shows **Union 2** (not Union 1, which the person had pressed, and not Stock). Delete asks: "Delete Stock and what is built on it: Union 1 and Union 2? ... That is all of Part 1" (cancelled: nothing lost). On `main` (built from `git archive main`, before visit5) the same, word for word.
- With one boss (Stock + Union 1, Union 1 pressed): status "Selected the front of Stock", Stock lit, Properties Union 1. Delete asks the same question (Delete 4). Shift+Delete: "Deleted 1 part: Part 1", without asking, as Shift+Delete always does: the part the status, the tree and Properties all point into.
- The same, then Depth edited in Properties (10 -> 12, Return): the edit goes to the row Properties shows (Union 1's Extrude 1: height 12 saved); the tree then lights Union 1 and Delete says "For this pick, select the feature in the tree, or use Shift+Delete for the whole part", so the four disagree (lit Union 1, Delete refuses) but nothing is removed.
- The boss's own end face clicked: "Selected the end of Extrude 1", Union 1 lit and in Properties, Delete removes Union 1 with its tool and sketch without asking: agree (it is the last feature).
- A face of another part (Wall, or a Block with a Fillet), with Extrude 1 or Fillet 1 in Properties before: Properties moves to that part's last feature (Wall; Fillet 1 for the Block), and edits go there (Wall's width 40 -> 12 saved). Wall: Delete removes Wall, which the status names and the tree lights. Block: Delete asks for Block and Fillet 1.
- Where it could lose work silently: Delete removes a row other than the one Properties shows only when the lit feature is not the part's last feature, and then it has something built on it, so Delete asks and names everything. Where the lit feature is the last feature, it is the row Properties shows. I found no route where the person is told one thing and loses another without being asked.
- History: v0.34 has the same two lines (`combine.rs` lights the face's feature, not the body row; `refresh.rs:300` shows the one selected row), so it was always so; `main` shows it on the window.
- My answer: a known problem a version can ship with. Delete asks before it removes more than the row the status names, and Properties edits only the row it shows. The defect is that Properties shows the part's last feature (Union 2), which is neither the row the person pressed (Union 1) nor the one the tree lights (Stock). The changelog's sentence says Properties shows "the Extrude whose Up to Face it is", but it shows the part's last row whatever that is (a Fillet, a second boss). The words should say so.

## The every-step check (`app/src/visit/tests.rs`, `agree()`)
- Delete is not pressed on a copy of the state. After every step the table compares the screen with `State::delete_preview`, a test-only function. It ends the visit by the same `after_visit` and asks `delete_targets_of`, the function the real Delete uses, so it shares the deciding code, but it is a model of Delete, not Delete. The ruling's "presses Delete after every step" is met by that model only. The real Delete is pressed at each cell's end (as before).
- With a visit open: yes, `delete_preview` ends a visit as Delete would.
- What it excuses, by name:
  1. any state where Delete's question is open (no check at all);
  2. the named case (`face_of_selected`: a face picked on the selected row, no tool open, Properties may show the selected row);
  3. a status that is neither "Selected ..." nor "Nothing selected" (tool prompts, "Picked: ...", receipts) is not compared with anything, and the names in "Picked: X" are not compared with the rows held;
  4. with a face or an edge picked, "Selected X" is checked only for the tree lighting something, not for lighting X's feature.
  So the named case is not the only excuse: 1, 3 and 4 are also passes. I found no fault hiding in them on the window.
- Faults put back (each reverted, `git status --short` empty after each):
  - **The round taken out** (`after_visit` always putting back, `held_words` never saying "Picked", the V3 clearing in `begin_feature_pick` off, Properties' filter of held rows off; the helpers the table needs kept): 958 of 1,398 cells fail (the author reports 844 for its own taking-out). On the window V1 comes back: "Nothing selected", Delete "Deleted Sketch 1"; V2 says "Selected the top of Box 2" again.
  - **`after_visit` always restoring** (my fault): 429 of 1,398 cells fail, V1's eight cells among them ("Delete would act on rows [5], the screen shows [] selected").

## One step to the side of "puts back only if the tree still lights all of it"
- Two rows selected (Fillet 2 and a new Box 3, Shift), Plane opened, Undo (which takes Box 3 away): "Undo creation of Box 3", nothing lit, Delete removes nothing. Agree.
- A field typed while Edges is open (Fillet 2's Radius 3 -> 4 and Return; whether the radius was taken I did not read), Escape: "Fillet 2 kept its edges", Fillet 2 lit and in Properties, Delete removes Fillet 2. Agree.
- A tool made a row, then another row pressed: the Hole tool drilled Hole 1 ("Created Hole 1", the tool stays open); pressing Box 2 is taken as the Hole tool's pick and refused, and the words only repeat the prompt ("Click a flat or cylindrical face ..."): Hole 1 stays lit and in Properties, and Delete removes Hole 1. Agree. The status does not say why the press of Box 2 did nothing (wrong words, minor; the same with Revolve and a body row).
- Escape twice in Edges: "Fillet 2 kept its edges", then "Nothing selected"; Delete removes nothing. Agree.
- A tool opened from a row's menu: not run (I found no menu on a row by the remote's right button).

## Gates on this commit
- `tools/gate/demos.sh`, every demo, on the final build (clean, after the faults were reverted and the app rebuilt): "demos: 34 passed, 0 did not" (634 s).
- `cargo test --release --offline -p solid`: 870 passed, 2 ignored; plus 2 and 5 in the other binaries (264 s).
- `tools/gate/volumes.sh`: "39 bodies compared, 0 not compared, all as recorded" (133.6 s of CPU).
- The worktree ends clean at c8d4327a; every app I started was quit and seen gone.

Clock: start 20:10:10 PST, end 20:32:34 PST (read with `date`).

## Probes not run
- A tool opened from a row's context menu.
- The keyboard route through the tree.
- The named case with a feature whose face is made by a Boolean's tool branch (a face of a tool body that has a feature of its own branch on it).
- A field edit while Use Pick or Plane waits.
