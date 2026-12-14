You are a fresh engineer on Solid, a 3D CAD application in Rust on Makepad. You take one
repair, `editwait1`, on a branch of that name that already exists for you:

    worktree: /Users/edwardtan/git/solid-new/.worktrees/v016   (branch `editwait1`, cut from `main` at the merge of `relzero1`)
    report folder: /private/tmp/claude-501/s/283008210176/scratchpad/editwait1/

**The rules of the house are in /Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md .
Read that file first; every line binds you** (your worktree only; `CARGO_BUILD_JOBS=4
RUST_TEST_THREADS=4` before every cargo command and every demo or volume script; the app
only hidden, with `--remote`, a file path and private data and lock folders, stopped with
`quit`; never type `patch`; nothing under `vendor/`). Decisions N-322, N-323 and N-331 in
`docs/DECISIONS.md` are the rulings this brief carries out.

## What was found

A sketch that follows edges of the part ("Convert", a reference dimension, a distance to
an edge) is solved against the part by the display worker. Until that answer has arrived
for the part as it now is, the editor shows, and acts on, another pose: the one in the
file, or one solved against the part as it was. The measured example: a box 45 wide with a
converted edge and a 12-high rectangle tied to it, the box then made 100 wide. Open Edit
Sketch at once and, for as long as the row says "Checking support edges" / "updating...":

- a reference dimension reads 45 mm on the drawing until the 100 mm edge arrives;
- its row in Properties and the selected label in the bar keep saying 45 mm after the
  drawing has changed;
- a selected line still says 45 mm until it is picked again, and the rectangle's Width
  stays at 45 even then;
- a selected point and its fields show (-5, -6) until picked again at (22.5, -6);
- a distance added from that point to the vertical axis is set to 5 mm, where 22.5 is right;
- a diameter placed across a centreline is set to 20 mm, where 75 is right;
- Release Reference pressed early keeps 45 mm of line and gives 1620 mm3, where waiting
  gives 3600 mm3.

These are the seven lines under "Still open in Edit Sketch while the part's edges are
being checked" in `CHANGELOG.md`, and they are the same on the tag v0.34.4. The last three
are edits taken on a pose that is not the part's: wrong numbers written into the file.

**Read, before any code:**

- `docs/notes/2026-12-14/areawait1-handback-codex.md`, the section "All direct callers and
  what reaches a person": all 36 callers of the displayed pose under `app/src`, each with
  what it shows or takes before the answer arrives, with the windows that showed it. Its
  scripts and parts are in `docs/notes/2026-12-14/areawait1-handback-evidence/`
  (`marked`, `mixed`, `guide`, `large`, named `.solid.unchecked`: rename a copy in your
  own folder to open one; `inventory.py`, `early.py`, `fast.py` drive hidden windows).
- `app/src/refresh/tests/sketch_area.rs` and the five lines it holds in
  `State::measure_readout` (`app/src/combine.rs`): how `areawait1` tells that this
  sketch's own answer is outstanding, and how a test holds the answer back without a clock.
- `docs/notes/2026-12-14/review-bc-relzero1.md`, section 4a: what `display_pose` and the
  guard in `Document::edit_on_part` compare today. A pose whose authored rows differ from
  the document's is already turned away; **what passes both is a pose solved against an
  older part, and at Open no pose at all, so that the edit goes on the stored one.** That
  is this piece.

## The laws

1. **The gate (N-323).** The editor takes an edit only on a pose solved against the part
   as it now is. There is one gate, at the editor's input, and every command that changes
   the sketch passes through it: not a check written again in each of the callers.
   - It is closed from Open, and from any change upstream of the sketch, until the
     worker's answer for this sketch against the part as it now is has arrived.
   - It is **not** closed by an edit of the sketch alone: the part has not moved, and
     review BC's nine sequences show such an edit goes on the document rightly.
   - It is open once that answer has arrived **whether it is a solved pose or a failure**
     (an edge that is gone): the repairs of a lost reference (Release Reference, Replace
     Reference, Delete) must act then exactly as they do today.
   - A sketch that follows no edge of the part has no gate.
2. **Closed means refused in one sentence, with nothing changed and nothing queued.** The
   document, the undo list, the picks and the tool in hand are as they were. The words
   say what is being waited for, in the vocabulary the window already uses for it. The UI
   thread never waits (rule 4 of the house): no blocking, no spinning, no timer. Things
   that are not edits of the sketch stay available: picking, hover, the view, a change of
   tool, Undo and Redo, Finish Sketch and Cancel where they commit nothing typed.
3. **While it is closed, no figure of an unchecked pose is said as a figure (N-322).** A
   dimension's label on the drawing, a row in Properties, the selection's words in the
   bar, a field: "updating..." (the word the window already uses) in the number's place,
   or the row not shown. The drawing itself may stand as a picture.
4. **When it opens, everything shown is of the solved pose, without another pick:** the
   drawing, the labels, Properties' rows (the rectangle's Width among them, which reads
   the stored outline today), the bar's selected label, a selected point's fields.
5. **No clock.** A test holds the answer back by something it can observe and lets it go;
   it never sleeps and never asserts on elapsed time.

If a law cannot be met as written, stop and say which and why, with the measurement, in
place of building something near it.

## The table (the done-test of this piece)

Generated from the lists that define the class, on real documents, asserting on what was
built or saved:

- **the commands**: every caller of the inventory that is an edit (say for each of the 36
  which it is: an edit, a figure shown, or a picture), taken from the code's own list of
  the editor's commands where there is one, so that a command added later joins the table;
- **the states**: opened and the answer outstanding; a change upstream and the answer
  outstanding; the answer arrived with a solved pose; the answer arrived with a failure;
  an edit of the sketch alone with its own answer outstanding.

Closed: the sentence is said and the saved file is byte for byte what it was. Open: the
edit is taken on the solved pose, against hand figures (22.5 and not 5; 75 and not 20;
100 mm and 3600 mm3 after the release). A figure cell says "updating..." while closed and
the right figure after, with no pick between.

Then the put-backs, each alone: the gate out (the edit cells fail on content, with the 5,
the 20 and the 1620); law 3 out; law 4 out. Say the counts.

## The demos

A demo script that edits a sketch straight after a change upstream would now be refused.
Run **all** of `tools/gate/demos.sh`. A script that needs it waits for something it can
observe, with the helpers the scripts already have; never a sleep, never a shorter
deadline.

## Where others are working

`barfit2` (the status bar's fit) is in `app/src/refresh.rs`, `app/src/layout.rs` and
`app/src/sketch_ui.rs` lines 138 to 229 (the readout Finish Sketch installs). Stay out of
those regions; if the gate's sentence must be fitted on the bar, write it through the
ordinary status and leave the fit alone.

## Runs on the final head (serial, release, offline, four threads)

The new table; the app's `part_sketch::tests`, `dimensions::tests`, `combine`,
`refresh::tests::sketch_area`, `refresh::tests::approx1`, `savehand`,
`edge_edit::tests::promises`, `patterns`; `refresh::tests::health_table` last (it is
long: about an hour); the model's and the engine's whole crate only if you touched a file
or a test of theirs (then the whole crate); `tools/gate/volumes.sh`; every demo. Then, on
hidden windows of the release build, the seven lines above on `marked.solid` and
`mixed.solid`, three starts each, with what each reads while closed and after.

## The changelog (v0.34.5)

The seven lines leave "Still open in Edit Sketch while the part's edges are being
checked" and a short piece says, in a user's words, what the editor now does while the
part is being checked and after. Anything you leave open is listed under the piece's own
"Still open".

## Hand-back

One round is the timebox; if the gate is in and the figures (laws 3 and 4) are not, hand
back the gate with its table and list the rest. Your final message is the report (the
harness may refuse you a report file): the commits; where the gate stands and how it
knows the answer is for the part as it now is; the 36 callers classed; the table's size
and what failed before; the put-backs with counts; the windows; the runs with counts and
seconds; the demos you had to change and how each now waits; what was not run; the tree
clean and nothing of yours running.
