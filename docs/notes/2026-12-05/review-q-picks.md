Not clean: held by F1 and F2, old ways of working that now fail with wrong or missing words. No
loss of work and no wrong part or number was found.

# Review Q: `picks` (stages 2 and 3, head 06ed6451) before it merges


Reviewer: a Claude subagent (Opus 5.5), started without the author's context. Worktree
/Users/edwardtan/git/solid-new/.worktrees/reviewA at 06ed6451 (detached), built with
`CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`.
Main's binary for comparison: /Users/edwardtan/git/solid-new/.worktrees/gate/target/release/solid.
Started 01:45:06 PST, ended 02:44:09 PST (date). The worktree ends clean (git status empty) and every app I started has gone (pgrep).

Scripts: /private/tmp/claude-501/s/283008210176/scratchpad/reviewQ/probes/ (mw.py and four.py
copied from review P with paths changed, my probes wait 90 s, not the gate's 900 s, and check
with pgrep that each app they start has gone). Logs beside this report.

## Findings, worst first

No loss of work and no wrong part or number was found: in 94 walks to Delete on the window, and in
the 40 N8 and 8 other tagged cases, Delete removed only what was lit, shown and named, and asked
before removing more, except one route that is the same on main (pre-existing, below). What holds
the branch is an old way of working that now fails with the wrong words (F1), and a second (F2)
where the words do not say the new way.

**F1. Medium, CONFIRMED. "Select Other" on a face's menu while a tool holds picks ends the tool
without a word, and the bar keeps the tool's prompt.** app/src/tree_menu.rs:368 ends the visit for
every row and face menu entry, including "Select Other" (handled at :377), which is a way of
picking, not a command. Steps (so.py, so2.py, so3.py; both binaries): Box 1 + Fillet 1, Box 2;
Top view; Plane; Shift-click the top of Box 1 ("Picked: the top of Box 1. Shift-click a parallel
face ... or press Return for a plane on this face", Box 1 amber); right-click the top of Box 2,
Select Other. The amber mark goes and Plane has ended, but the bar still says "Under the pointer:
the top of Box 2. Picked: the top of Box 1. ... press Return for a plane on this face". Return
then does nothing at all (main: "Created Plane 1 from the top of Box 1"). Choosing "1. Flat face of
Box 2 (the top of Box 2)" from the list selects it ("Selected the top of Box 2"); on main the same
choice went to Plane ("Created Plane 1 from the top of Box 2"). With Fillet open the same: its
pick is dropped and the choice becomes a selection, without "Fillet cancelled". Nothing is lost
from the file. The visit table's menu cells (menus.rs) expect this ending, so they do not see it;
the stale bar is not checked by any cell.

**F2. Medium, CONFIRMED. The old order of Use Pick and of Up to Face fails with words that do not
say the new order.** Steps: main's v0.15, v0.17, v0.22, v0.23 steps on the branch (part 4).
Sketch 2 selected, a face clicked: the face replaces Sketch 2 as the selection, the Use Pick
button goes with Sketch 2's panel, the bar says "Selected the side of Extrude 1 along Line 4". In
the hole repair (Hole 1 (failed) selected, a face clicked) the bar says "For this pick, select the
feature in the tree before deleting" (app/src/selection.rs:19): words about deleting, after a
click. In v0.23 the face selects the stock, Properties shows the stock, and typing "Up to Face"
gives ""Up to Face" is not a number". The new order is said only once Use Pick is pressed ("Pick
a flat face, then press Use Pick", app/src/commands.rs:394) or Up to Face chosen ("Click the flat
face to extrude up to"), and the second press of Use Pick is said there too. Safe in every case:
nothing changes.

**F3. Low, CONFIRMED. A Properties field edited while a tool waits ends the tool without a word.**
Box 2 selected, Mirror (waiting for its plane), Width 33 and Return: "Width 33 mm", Mirror has
ended; Box 2 stays selected. A face of Box 2 selected, Fillet (waiting; Properties now shows Box 2,
main showed only Fillet's panel), Width 33 and Return: "Width 33 mm", Fillet has ended and the
selected face is gone too (nothing lit). The edit itself is right and saved.

**F4. Low, CONFIRMED. "Picked:" is still the word for the person's selection in Properties.**
app/src/parts.rs:167: with a face selected, Properties says "Picked: 1 face, 800 mm2 in all"
while the bar says "Selected the side of Extrude 1 ..."; the branch's own vocabulary keeps
"Picked" for a tool's (amber) picks.

**F5. Low, CONFIRMED (tests). Two assertions lost without an equal.** No test asserts which tree
rows Delete's question draws in its third colour (object_list.rs:109, fed at refresh.rs:295); the
old test asserted all three rows were marked. `parts::ambiguous_view_picks_leave_the_document_and_selection_untouched`
was removed; its refusals survive in parts.rs:716, but nothing asserts the selection is
untouched after the refusal.

**F6. Low, CONFIRMED. Two guard gaps.** The guard in `tests::sources` passed with (a) a new method
of unit result in the selection module that sets the selection from the tool's picks
(selection_access.rs:36 reads a body only when the function returns something), and (b) the
visit's `operands` made `pub(crate)` and read outside the module by destructuring (the scan looks
for `.operands`). It did catch a `.rows_mut()`/`.parts_mut()` call by name and an accessor that
returns a Selection. The tables caught (a)'s behaviour (90 cells), so nothing slipped on the
window; the guard alone would not.

**Pre-existing, the same on main (not this branch):** after Undo of a Union's creation its two
inputs are selected and the bar says only "Undo creation of Union 1"; Delete then removes both
without a question. A double click on a row leaves "Click a dimension to edit it" on the bar with
the row lit, and Delete removes that row. After Delete removes a feature its stock is selected, so
a second Delete removes the stock. Shift+Delete on an unused sketch says "Deleted 1 part: Sketch
1" (a sketch called a part).

## Part 1. The losses that have held a tag, on the hidden window, to the saved file

(probes/part1.py, probes/n8.py; logs part1-head.log, part1-main.log, n8-head.log)

Each line: the steps, then the four before Delete (status / lit rows read from the frame's
pixels / Properties' name field), Delete's answer, and the saved file. All HELD.

- Plane, Shift-click the top of Box 1 ("Picked: the top of Box 1. Shift-click a parallel face
  ..."), Escape ("Plane cancelled"): nothing lit, Properties empty; Delete "Select something to
  delete"; file keeps Box 1. HELD (main the same).
- Revolve Cut, unused Sketch 1 pressed ("Picked: Sketch 1. Revolve Cut needs an axis ..." with
  Vertical/Horizontal axis listed), Escape: "Revolve Cut cancelled" (main: "Cancelled. Nothing was
  changed"); nothing lit; Delete "Select something to delete"; file keeps Box 1 and Sketch 1. HELD.
- Use Pick waiting (face-line part: Sketch 1 pressed, Use Pick pressed: "Pick a flat face, then
  press Use Pick"), a click on empty space ("Nothing selected"): Delete "Select something to
  delete"; file keeps Sketch 1, Box 1, Box 2. HELD.
- Edges open on Fillet 2, the row Fillet 1 pressed ("Selected Fillet 1", Edges closed, Fillet 1
  lit and in Properties): Delete "Removed Fillet 1. Box 1 stays in the part"; file keeps Box 1 and
  Fillet 2. HELD (Delete removed the row the four named).
- A recent file opened while Plane waits, and while Linear Pattern holds Box 1: "Opened
  ...-b.solid", nothing lit; Delete "Select something to delete"; the new file keeps both its
  rows. HELD (both tools).
- N8, the face of a Boolean's tool (the pocket's floor / the tool's top / the tool's bottom), by
  Cut, Union and Intersect, plain tool and a tool with a Fillet, by the Delete key, Shift+Delete,
  the face's menu "Delete this feature" and the lit row's menu "Delete"; each answered Cancel and
  answered Yes, 40 cases on the window (n8-head.log; five parts: Cut, Union, Intersect, a
  Cut whose tool has a Fillet, a Cut whose tool is a Union of two boxes). Status "Selected the face of Cut 1 (the top
  of Pocket tool)" (Union 1, Intersect 1 and Cut pocket alike); the lit row and Properties are the
  Boolean. Cut and Union by key, face menu and row menu: "Delete Cut 1 together with Pocket
  tool?" [Delete 2]; Cancel keeps all; Yes removes exactly Cut 1 and Pocket tool (Stock stays).
  Shift+Delete: "Delete Cut 1 together with Stock and Pocket tool? That is all of Part 1, as
  Shift+Delete" [Delete 3]; Cancel keeps all, Yes removes the part. Intersect by key and menus:
  "Removed Intersect 1. Its inputs stay as separate bodies", no question, only Intersect 1 goes
  (one row, the one named). The tool with a Fillet: "Delete Cut pocket together with Cutter and
  Tool fillet?" [Delete 3]; the tool of several features: "Delete Cut 1 together with Tool A, Tool
  union and Tool B?" [Delete 4]; Yes removes exactly the rows named, Cancel nothing. HELD on every route. (The wording "the top of Pocket tool" for the
  pocket's floor, which is the tool's bottom face turned over, is as on main; not this branch.)
- N7: Linear Pattern open, First pressed ("Picked: First"), Second's row menu, Delete: "Deleted
  Second", no question (one row, the menu's target); First and Third kept. HELD.
- Escape on Revolve Cut's list of axes inside an open sketch (Sketch 1 in edit): "Revolve Cut
  cancelled", the sketch stays open (Finish Sketch still shown), Sketch 1 lit and in Properties;
  Delete inside the sketch "Pick an outline curve, point, dimension or relation to delete";
  nothing removed. Repeated four times, the same each time. HELD. On main the same Escape closes
  the sketch and leaves the stale "needs an axis" status, and Delete then removed Sketch 1
  (part1-main.log): the branch repairs by-hand finding 15.

## Part 2. Four faults put back, and the table's lists

Each fault was put back alone in a copy of the branch
(/private/tmp/claude-501/s/283008210176/scratchpad/reviewQ/mut/solid, probes/mutate.py), and the
app's unit tests run (`cargo test --release --offline -p solid --bin solid --no-fail-fast`); logs
in mutations/<name>.log. The copy was reverted after each.

1. **A tool's click writes the selection (Plane).** In planes.rs, after `take_tool_part`, also
   `select_part`. Failing: the visit table, **98 of 2,568 cells** (all Plane: 68 "the tool
   changed the selection", 30 "the exit changed the selection"; every exit and press); the menu
   table, 3 of 504 cells (Tool(Plane)/row/Show, face/Select Other, edge/Select Other);
   `commands::picking::tests::a_command_pressed_in_another_tool_starts_with_nothing_picked_for_every_pair`
   ("Plane should hold one pick"); `visit::tests::question_escape::escape_cancels_a_question_at_its_origin_and_leaves_an_open_sketch_in_edit`.
   4 tests failed, 879 passed. (The author counted 73 cells for his version of this fault; mine
   also writes on additive clicks.)
2. **An exit writes the picks back (Escape).** First version (writing the visit's operands into
   the selection after `Command::Pick(None, false)`, through a new accessor in the selection
   module): only the guard failed ("app/src/selection/operands.rs exposes fault_operands ->
   Option<Selection>"); the table did not, because Escape does not reach the app as that command
   when a tool is open. So I put it back twice more where Escape arrives (main.rs
   `dispatch_window_event`): 
   - escape2, through the public API only: when an Escape ends the visit, `select_result` of the
     rows the tool had picked. Failing: the visit table, **54 of 2,568 cells**, all "the exit
     changed the selection" (Fillet 12, Mirror 6, Chamfer, Cut, Revolve, Revolve Cut, Rib, Shell 4
     each, Circular, Hole, Linear, Loft, Plane, Sweep 2 each; faces are not carried by this
     version, so face-only picks do not show); and
     `visit::tests::question_escape::escape_cancels_a_question_at_its_origin_and_leaves_an_open_sketch_in_edit`.
     2 failed, 881 passed. The guard does not fail: a write through the public API is the tables'
     matter, and they hold it.
   - escape3, through a new method in the selection module with no result
     (`fn fault_keep(&mut self)`, which sets `chosen` to the visit's operands, faces and all),
     called on every Escape key. Failing: the visit table, **90 of 2,568 cells** (82 "the exit
     changed the selection", 4 "selection Selected Sketch 2, lit []", 4 "Delete on the window
     differed"; Fillet 16, Revolve Cut 16, Chamfer 8, Hole
     edges 8, Mirror 6, and 2 to 4 for each other tool); `edge_edit::tests::escape_cancel_or_another_command_keeps_the_feature_as_it_was`;
     the question_escape test. 3 failed, 880 passed. The author counted 89 for his version.
     **The guard passed** (`tests::sources::the_walk_reads_every_folder_of_tests ... ok`): a
     method of unit result in the module that writes the selection from the picks is not seen
     (selection_access.rs:36 reads a body only when the function returns something). F6.
3. **Delete does not ask when it removes more than the status names (a Boolean's tool).** In the
   model, `DeletePlan::asks` back to `!built_on.is_empty()` (crates/model/src/document/delete_plan.rs).
   Failing: the Boolean delete table, **54 of 72 cells** (Cut 24, Union 24, Intersect 6, the
   Intersect cells being Shift+Delete: "unexpected confirmation state", "wrong saved document");
   `combine::deleting_combinations_keeps_placed_inputs_and_a_mixed_refusal_is_atomic`,
   `combine::tests::delete_counts_removed_requests_and_explains_each_refused_input`,
   `combine::whole_part_history_from_a_nested_row_gives_the_root_and_count_in_both_directions`,
   `parts::delete_picks::deleting_a_picked_plate_face_keeps_the_boss_and_deleting_the_boss_face_removes_the_union`.
   5 failed, 878 passed. The main visit table does not fail: its oracle (`delete_lit`,
   agreement.rs:85-87) asks the same `plan.asks()`, so a fault in the model moves the window and
   the oracle together; the Boolean table, with its own expectations, is what holds this class.
   (I did not run the model crate's own tests with this fault.)
4. **A menu's command is taken as the open tool's pick.** The `end_visit` before a row or face
   menu's command removed (tree_menu.rs:368). Failing: the menu table, **313 of 504 cells**,
   1 test failed, 882 passed. Matches the author's count.

**The table's lists** (app/src/visit/tests.rs). 17 tools (Fillet, Chamfer, Shell, Hole, Mirror,
Linear, Circular, Rib, Cut, Revolve, Revolve Cut, Sweep, Loft, Plane, Use Pick, Edges, Hole
edges); stages up to the first pick; 10 exits (Escape, Cancel, Select, Plane, Delete, Undo, Redo,
Open, Open Anyway, New) and 8 presses (own row, row of the same part, row of another part, the
pick's row, same heading, other heading, empty view, another body in the view); every cell ends
with the real Delete or Shift+Delete key (`end`, tests.rs:170), answers Yes to a question, checks
that the question named exactly the lit rows, and compares the saved bytes with an ordinary
deletion of the lit rows (tests.rs:549-555). "Picked:" is asserted at the first-pick stage
(tests.rs:499). The four are compared by `agree` (agreement.rs:7). The other tables
(menus.rs, boolean_delete.rs, face_fields.rs, question_escape.rs, operands.rs) cover menu commands
from inside a tool, Boolean tool faces, field picks and the question. No cell is excused by name;
the two skips in the guard are named (a `field.selection` in drafts tests, `tag.picks` in finish).
Missing from the lists, and run by hand in part 3: Properties' fields while a tool waits, double
click, Save, view keys, Roll Back, W/Q, Measure, the face menu's Select Other, recent files (part
1). One gap in what is checked: `agree` reads the bar only when it starts "Selected" or "Nothing
selected" (agreement.rs:16), so a tool's prompt left on the bar after the tool ended (F1) passes
every cell.

## Part 3. One step to the side of the table, on the hidden window

(probes/part3.py, special.py, sf2.py, upto.py, fin.py, cmp.py; logs part3-head.log,
special-sf.log, sf2.log, special-rest.log, upto.log; main's binary run beside where a
difference mattered.) The verdict line in part3-head.log was written before I corrected its
accounting (it counted what the exit itself removed, a menu's Delete, as Delete's); every line
marked FAIL there was read by hand and is explained below. My count, read by hand: **94 cases
walked to Delete (and Shift+Delete where Delete removed nothing); 92 held: Delete removed only
rows that were lit, in Properties and named in the status, and asked before removing more. The
other 2 are one route, pre-existing and the same on main: after Undo of a Union's creation, Delete removed the
two lit inputs without a question while the status said only "Undo creation of Union 1"
(once plainly and once as the Undo exit of Up to Face; see the end of this part).** (3 more cases, listed below, were not completed.) Besides
these, 31 walks with no Delete at their end (select first then press, 28; Use Pick, 3). The
findings are of words and of guidance, not of loss.

### A tool open with a pick, left by an exit the table lacks (53 cases run, 3 not completed)

Fixture: Part 1 = Box 1 + Fillet 1, Part 2 = Box 2, an unused Sketch 1. Tools: Fillet (face
click), Chamfer, Linear Pattern, Circular Pattern, Mirror (row Box 2), Plane (Shift-click a
face), Shell, Hole (face), Extrude Cut and Revolve (Sketch 1), Edges (on Fillet 1), Measure
(two faces). Exits: double click on another row and on the tool's own row; the row menu of
Fillet 1, each item (Edit Edges, Suppress, Roll Back, Delete, Rename, Hide, Rebuild); the face
menu of Box 2, each item (Sketch on Face, Hole, Shell, Plane, Measure, Roll Back to before this
feature, Delete this feature, Hide the part, Select Other); Undo (button and Cmd+Z), Redo,
Save (Cmd+S), W, Q, F, Iso and Top, Sketch Front then Escape, Edit Sketch then Finish, a
second click on the same face or row, Shift-click another face, a part heading, Roll Back,
Select, Rotate. Each: the four, then Delete, then Shift+Delete, each against the saved file.

- Every exit that is another command ended the visit, and the selection afterwards was what
  that command made or selected: a menu's command acted on its menu's target (Delete on
  Fillet 1 removed Fillet 1 only; "Delete this feature" on Box 2 removed Box 2 only; Edit Edges
  opened Edges on Fillet 1; Roll Back rolled back and lit Box 1, and Delete then asked
  "Delete 2"; Hide, Rebuild, Rename, Suppress, Plane, Hole, Shell, Sketch on Face did their
  thing on the target). No amber row survived an ended visit. The exception in words is Select
  Other (F1): it ends the tool too, but the bar keeps the tool's "Picked: ... press Return".
  Delete after it removed nothing.
- Ways of looking (F, Iso, Top) kept the visit and its amber picks; Delete then found nothing
  selected and removed nothing.
- Undo, Redo, Save, W, Q, Select, Rotate, Roll Back with nothing selected ended the visit and
  left nothing selected; Delete removed nothing.
- A second click on the tool's own pick took it away (Linear Pattern, Box 2: "Nothing
  selected. Pick the body or feature to copy ..."); a part heading pressed in Linear Pattern
  became its pick ("Picked: Part 2"), as the table's `takes` says.
- Where Delete did remove something it was the row the tree lit and Properties showed, and
  the status named it (a menu's result "Removed Fillet 1. Box 1 is the part's last feature
  now" lights Box 1; a second Delete then removes Box 1: the same on main, cmp.py).
- Not completed (probe faults, not the app's): shell + Edit Sketch (Shell took Sketch 1 as its
  pick, so no sketch opened and my script found no Finish Sketch); revolve + face menu (with
  the axis list open a right-click opens no menu); edges + face menu "Delete this feature"
  (with Edges open a right-click on a face gives the view's menu: Edges takes only edges).

### Select first, then press (sf2.py on both binaries, special.py sf)

- Box 2 selected, Mirror (waits for its plane), Escape: "Mirror cancelled", Box 2 still lit
  and in Properties. HELD, as main.
- A face of Box 2 selected, Fillet (waits), Escape: "Fillet cancelled", Box 2 still lit and in
  Properties (main lost the selection here: "Feature command cancelled", nothing lit). Better
  than main, as the ruling asks.
- Box 2 (or a face of it) selected, Fillet / Chamfer / Linear Pattern / Shell: the command
  applies at once ("Created Fillet 2", "Linear Pattern 1: 3 of Box 2 ...", "Created Shell 1")
  and selects what it made. HELD, as main.
- Box 1 and Box 2 (two parts) selected, then Linear Pattern / Mirror / Fillet / Shell / Union /
  Cut: refused in words ("For Linear Pattern, select a part of its own", "Choose separate bodies
  to combine. Box 1 is part of Fillet 1"); both rows stay lit; Return repeats the words; Escape
  then clears the selection ("Nothing selected"), exactly as main (no tool was left open, so
  Escape is the ordinary one). Plane over the same two: Escape "Plane cancelled", both still lit.
  Measure: both stay lit throughout.
- Colours (frames' pixels): a selected row is (214, 228, 251), a picked row (247, 219, 172),
  a row that Delete's question would take (245, 214, 209). A row that is both selected and
  picked (Box 2 selected, Mirror pressed) is drawn blue (the code adds a pick mark; I did not
  measure the mark's pixels).

### Properties while a tool is open (special.py pe, fin.py)

- Box 2 selected, Mirror waiting: Properties shows Box 2's fields. Width set to 33, Return:
  "Width 33 mm"; Mirror has ended without a word; Box 2 still lit; Delete "Deleted Box 2".
- A face of Box 2 selected, Fillet waiting: Properties shows Box 2 (main showed only the tool's
  panel). Width 33, Return: "Width 33 mm"; Fillet has ended without a word, and the selected
  face is gone with it (nothing lit afterwards). Delete removed nothing. See finding F2.

### Measure, Move, Rotate (special.py mm)

- Measure, two faces clicked ("the top of Box 1 to the top of Box 2: 17 mm ..."): nothing lit;
  Delete and Shift+Delete "Select something to delete"; nothing removed. HELD.
- A face of Box 2 selected, then Move (and, separately, Rotate): Box 2 stays lit and in
  Properties; Delete "Deleted Box 2" (one row, the one shown). As the ruling says: the
  selection persists. HELD.

### Up to Face as a field's own pick (upto.py)

Fixture: Stock; a sketch on its top extruded and joined (Union 1); a Wall in another part.
Union 1, End set to "Up to Face": "Click the flat face to extrude up to", Union 1 stays lit and
shown. Exits: Escape ("Up to Face cancelled", End stays Blind, file unchanged); Sphere pressed
(Sphere 1 added and selected; Delete removed only Sphere 1); the Stock row pressed ("Selected
Stock", Delete asks Delete 4); a click on empty space ("Nothing selected"); Undo ("Undo creation
of Union 1", Stock and Sketch 1 lit, Delete removed those two, no question: pre-existing, see
the end of this part); an edge of the Wall (another part) clicked: "Picked: Wall edge (front / top). Pick a named
flat face on the stock for Up to Face." (the field keeps waiting; Delete asks Delete 3 for Union
1); the Stock's top clicked: Union 1 takes it and fails with its reason ("the top of Stock must
be ahead of the whole profile"), saved and reopened the same. All HELD but Undo (pre-existing). Not run: a round face and
a face of the row itself (my centre click landed on the Stock's top, not on the boss); a valid
face then Undo (the only valid stock face lies behind the profile in my fixture).

### Use Pick, whose order changed (special.py up, and main's demo steps, part 4)

- New order: Sketch 1, Use Pick: "Pick a flat face, then press Use Pick" (it says the second
  press); the face: "Picked: the top of Box 1" (Box 1 amber, Sketch 1 blue); Use Pick: "Updated
  Sketch 1". Escape instead of the second press: "Reference pick cancelled", nothing changed.
- v0.34's order (the face first): the click selects the face ("Selected the top of Box 1"), the
  Use Pick button goes with Sketch 1's panel, and nothing on the screen says to press Use Pick
  first. Nothing is changed or lost. Finding F1.

### Delete's question while it is open (special.py dq, fin.py)

Box 1 selected (Fillet 1 built on it), Delete: "Delete Box 1 and what is built on it: Fillet 1?
That is all of Part 1, as Shift+Delete" [Delete 2]. The tree: Box 1 blue, Fillet 1 in a third
colour (245, 214, 209); for Part 1's heading: Part 1 blue, Box 1 and Fillet 1 in that colour.
(On main both rows were blue.) With the question open: Iso keeps it; Sphere pressed cancels it
and adds Sphere 1; Undo cancels it ("Nothing to undo"); a row pressed cancels it and selects the
row; a recent file opened cancels it and opens the file; Escape: "Delete cancelled. Nothing was
deleted". The file kept every row in all six. HELD.

### Shift+Delete (special.py sd)

- Part 1 heading (two rows): asks "Delete Part 1 (Fillet 1) together with Box 1?" [Delete 2]
  (plain Delete asks the same).
- Part 2 heading, or Box 2 (a part of one row): removes it at once, "Deleted 1 part: Part 2".
- Fillet 1: asks "Delete Fillet 1 together with Box 1? That is all of Part 1, as Shift+Delete".
- Box 1: asks [Delete 2].
- Part 2 heading and Fillet 1 together: asks "Delete Part 2 (Box 2) and Fillet 1 together with
  Box 1? That is all of Part 1, and what other parts build on it" [Delete 3]; plain Delete then
  removes Fillet 1 and Box 2 at once (both named in "Selected 2 objects: Part 2, Fillet 1").
- Sketch 1 alone: "Deleted 1 part: Sketch 1" (a sketch called a part; the same on main).
So it asks exactly when more rows go than the ones selected. HELD.

### A tool that stays open (Hole) (special.py ho, fin.py, both binaries)

Hole, a face clicked: "Created Hole 1. Click a flat or cylindrical face to drill there ...";
Hole 1 is selected (blue) and in Properties; nothing is amber. A second click on the same body
makes Hole 2 and selects it. Delete removes the last hole made, the row shown ("Removed Hole 2.
Hole 1 is the part's last feature now"). Identical on main. HELD.

### A failed row, a suppressed row, a rolled-back tree (states.py, rb.py; states.log)

Fillet 1 failed (radius 30), Fillet 1 suppressed, and the tree rolled back to before Fillet 1;
each as the thing selected (its row), a face of its stock clicked, and as Linear Pattern's pick
then Escape. Row selected: the status names it (with the failure's reason for the failed one),
Delete removes Fillet 1 alone. Face of Box 1 clicked: "Selected the top of Box 1", Delete asks
[Delete 2] for Box 1 and Fillet 1. Picked by Linear Pattern: amber, "Picked: Fillet 1. A 30 mm
fillet does not fit ..."; Escape "Linear Pattern cancelled", nothing selected; Delete and
Shift+Delete remove nothing. 9 cases, all HELD. Roll Back selects Box 1, so Linear Pattern pressed
next patterns Box 1 at once ("Linear Pattern 1: 3 of Box 1 along X, 50 mm apart"): select first,
said, the same on main. (One run showed "Click a dimension to edit it" after a single click on the
rolled-back row; it came from the right-click on the same row just before it being taken as a
double click, and did not repeat when another row was pressed between: not a finding.)

### Pre-existing, same on main (not this branch)

- A double click on a row (with or without a tool open) leaves the status "Click a dimension to
  edit it. Escape closes the dimensions" while the tree and Properties show the row, and Delete
  then removes that row without a question (one row): the status is not "Selected ...".
- Undo of a Union's creation selects its two inputs (Stock, Sketch 1) and the status says only
  "Undo creation of Union 1"; Delete then removes both without a question ("Deleted Sketch 1,
  Stock"). Both rows were lit, but the status had not named them. Identical on main (undo.py, both
  binaries). Not this branch, but it is a route where Delete removes what the status did not name.
- After Delete removes a feature, the surviving stock is selected ("Box 1 is the part's last
  feature now"), so a second Delete removes the stock.

## Part 4. The expectations that were changed

### The six demos (old steps from `main`, run on the branch's binary; olddemo-out/*.log)

- **v0.7 and v0.10.** Old: `expect_status "Selected 2 objects"`; new: the same with the names
  ("Selected 2 objects: Box 1, Linear Pattern 1", "... Sketch 1, Sketch 2", "... Cylinder 2,
  Circular Pattern 1"). The new steps are stronger. The old steps on the branch stop only because
  `expect_status` matches the whole line (v0.7: "the status bar is "Selected 2 objects: Box 1,
  Linear Pattern 1", expected "Selected 2 objects""). Safe; nothing for a person to learn.
- **v0.15.** Old: reopen, Sketch 2, click the face, Use Pick, expect the refusal "A sketch cannot
  follow a face that depends on that sketch". New: Sketch 1, Use Pick, the face, Use Pick, the same
  refusal. Two changes: (1) the order (the ruling); (2) the target, Sketch 2 to Sketch 1. I ran
  the new order on Sketch 2 (olddemo-out/v0.15s2.log): the branch now accepts it, "Updated Sketch 2.
  It moved from the end of Extrude 1 to the side of Extrude 1 along Line 4". That is right, not a
  lost refusal: Sketch 2 lies on Extrude 1, the face is now named by the feature that made it
  (Extrude 1, which does not depend on Sketch 2), where main took it as the Union's face. The
  changed target keeps the refusal tested on a real cycle. Old steps on the branch: Sketch 2, the
  face click selects the face ("Selected the side of Extrude 1 along Line 4"; Properties shows
  Extrude 1 with "Picked: 1 face, 800 mm2 in all"); the Use Pick button has gone with Sketch 2's
  panel; nothing says to press it first. Safe (nothing changed); silent about the new way (F1).
- **v0.17 and v0.22.** Old: Hole 1 (failed) pressed, Right, F, a face clicked, expect "Picked: 1
  face", Use Pick. New: Use Pick pressed before the click, and after it. Old steps on the branch:
  the click replaces the selection, and the status says "For this pick, select the feature in the
  tree before deleting" (app/src/selection.rs:19): words about deleting, after a click, that do
  not say press Use Pick first. Safe; misleading (F1).
- **v0.23.** Old: a face clicked, then Union 1's End set to Up to Face (the face taken from the
  selection), expect "Picked: 1 face". New: Union 1 pressed, End set to Up to Face, expect "Click
  the flat face to extrude up to", the face clicked, expect "Up to Face follows". Old steps on the
  branch: the clicked face selects Enclosure stock, so Properties shows the stock, not Union 1;
  the step types "Up to Face" into the stock's field and the bar says ""Up to Face" is not a
  number"; nothing changes. Safe; the words do not say the new order (F1).

The new steps are what the rulings say (a field's own pick waits for its click; Use Pick takes
the reference after it is pressed).

### The changed tests (git diff main...HEAD; 52 test functions read, asserts.txt)

Moved intact: tree_menu/tests.rs, finish/edge_hole/tests.rs and the other split files (one
`assert_eq` in edge_hole relaxed to `ends_with(". Checking the two hole edges")`).

Removed and not replaced by one at least as strong:
1. `parts::ambiguous_view_picks_leave_the_document_and_selection_untouched` (removed). Its
   cases (a stale mesh, an exact face without a name: Delete refuses with the UNRESOLVED words
   and the document's revision is unchanged) survive in
   `parts::named_picks_select_both_features_and_unresolved_picks_leave_the_document_untouched`
   (parts.rs:716) except "and selection untouched": nothing now asserts that the refused Delete
   leaves the selection as it was. Weaker by one assertion.
2. `delete_question` test: `marked.len() == 3` (every row that would go was lit) became
   `marked == [cut]` (only the selected row lit). The rows that will go are now drawn in a third
   colour (`removing`, ItemRemoving #xf5d6d1, object_list.rs:109, fed from the question's rows at
   refresh.rs:295; seen on the window, part 3). The question's row list is checked
   (boolean_delete.rs:69 uses it), but **no test asserts which tree rows are drawn in the removing
   colour**: a regression that drew none, or drew them blue, would pass.
3. `commands::picking::tests::a_command_pressed_in_another_tool_starts_with_nothing_picked_for_every_pair`
   lost its Sweep/Loft arm (`assert!(app.s.feature_pick.is_none())`); those pairs now fall to the
   general arm, which asserts that the tool is open. Changed meaning by ruling, not weaker.
4. `switching_to_move_or_rotate_drops_picked_faces_and_edges`: removed; by the ruling (the
   selection persists through Move and Rotate), and part 3 confirms it on the window.
5. Changed by ruling, each to an assertion as strong: Properties now shows the tool's row
   (history/tests, replies/tests: `None` became `Some(id)`); "Added " became "Picked: " in
   edge_edit; Revolve's editor stays open (revolve tests); the model's loft delete now asks;
   the heading-undo loop in picks/tests answers the question; `a_selection_taken_in_one_document`
   replaced by `replacing_the_document_drops_the_visit_even_when_row_ids_coincide`.

## Part 5. The code

- **The four questions** (app/src/selection.rs:113-147): `properties_row`, `tree_selection`,
  `delete_targets` and `selection_status` all go through one function, `Selection::tree_rows`
  (selection.rs:22), on `self.chosen` and `self.doc`. None reads `inputs()` or the visit. The one
  thing beyond the document they read is `surfaces`, the row a face was resolved to from the
  displayed mesh at the gesture (or its rebind), cached in the selection, as its comment says
  (selection.rs:14-16). Because the four share one function they cannot disagree by
  construction: Properties is the tree's row when there is exactly one; Delete plans exactly the
  tree's rows; the status names them. One soft edge: when `tree_rows` refuses (an unresolved
  face), the tree lights nothing (`unwrap_or_default`, selection.rs:118) while the status says
  "For this pick, select the feature in the tree before deleting" and Delete refuses with the same
  words; they agree on the outcome. I could not build a state where they disagree, by code or on
  the window (every case in parts 1 and 3 read all four; none disagreed).
- **`State::inputs()`** (selection/operands.rs:23): `visit.operands` when a visit is open, else
  `chosen`. Nothing else.
- **The guard** (app/src/tests/selection_fields.rs, selection_access.rs), by reading and by
  putting each gap back in the copy (part 2 lists the runs):
  - a `.rows_mut()` or `.parts_mut()` call outside the module: caught by name
    (selection_fields.rs:16).
  - a new accessor in the module that returns the selection or the operands
    (`fn fault_operands(&self) -> Option<Selection>`): **caught** ("app/src/selection/operands.rs
    exposes fault_operands -> Option<Selection>", the escape run).
  - a new method in the module that returns nothing and writes `chosen` from the operands
    (`fn fault_keep(&mut self)`): **not caught** (part 2, escape3: the guard passed; the tables
    caught the behaviour, 90 cells). By reading: `check` inspects a body
    only when the function returns something (`!result.is_empty()`, selection_access.rs:36), so a
    setter of unit result is not seen.
  - `operands` made `pub(crate)` and read by destructuring outside the module (no dot), in
    commands.rs: **not caught** (the guard run: `tests::sources`, 5 passed, 0 failed). By reading: the scan looks for `.operands`, so a pattern `Visit { operands, .. }`
    is not seen.
  - And by design not a guard's matter: the public API can write the selection from the picks
    (`select_result(self.s.inputs().rows().to_vec())`); only the tables can catch that (escape2).
- **grep** for `restore_pick_state`, `after_visit`, `held_rows`, `held_words`, `PickState` in
  app/ and crates/: nothing.
- **Sizes**, main to branch: combine.rs 1707 to 1638 (the brief's 1,754 is an older main),
  features.rs 1279 to 1218, parts.rs 918 to 852, visit.rs 216 to 153, selection.rs 293 to 243,
  tree_menu.rs 572 to 463. None grew. Part of the shrinking is by moving code into new files
  (combine/tree.rs, selection/{operands,delete,order,pointer,topology,panel}.rs,
  tree_menu/tests.rs); 94 files changed, +2472 -1689.
- **No builds on the UI thread**: no new `MeshEngine` build outside tests in the diff (the
  `MeshEngine` calls added are in parts.rs tests). **No kernel type in `app`**: none added.

## Part 6. The tests and the demos

- `cargo test --release --offline` on the branch (reviewA): the app's unit tests 883 passed, 0
  failed, 2 ignored (416.97 s); sketch_latency 0 run, 1 ignored; sketch_parity 2 passed, 1
  ignored; step_exchange 5 passed. 890 passed, 0 failed, 4 ignored. Whole run 473.8 s by the
  clock, 1,871.8 s user CPU (other workers on the machine).
- The visit table alone (`visit::tests::every_tool_at_every_stage_left_by_every_exit_leaves_only_what_the_person_selected`,
  2,568 cells), run alone on the clean copy's test binary under /usr/bin/time: passed;
  **171.5 s user + 11.7 s system CPU**, 207.2 s by the clock.
- `tools/gate/demos.sh` on the branch's binary, every demo: **34 passed, 0 did not** (02:10:30 to 02:27:28 PST, demos.log), run while my
  fault runs built in the copy.

## Probes not run, and why

- An imported body as the thing selected or picked: making one needs Import STEP, which raises
  the file panel; I found no saved document with an imported body among the notes in the time.
- Up to Face: a round face, a face of the row itself, and a valid face followed by Undo: my
  fixture's clicks did not land on those faces (the only valid stock face lay behind the profile).
- Tools opened inside an open sketch other than Revolve Cut: the feature buttons are not shown
  while a sketch is open (Revolve Cut's case held, part 1 and insk.log).
- Three part-3 cases not completed (shell + Edit Sketch, Revolve's axis list + face menu, Edges +
  face menu Delete), for the reasons in part 3.
- The model crate's own tests under the Boolean fault; the pixels of the pick mark on a row that
  is both selected and picked (the row read blue; the mark was not measured); dragging the
  rollback bar while a tool is open.
- Colours were read from frames grabbed from the hidden window, not judged on the screen.
