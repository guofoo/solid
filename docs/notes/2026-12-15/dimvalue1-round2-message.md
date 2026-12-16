# dimvalue1, round 2: an ask has one end and one text (message to the same Opus engineer), 2026-12-15

Review BN read your branch at `87ea419a` and it is **not clean**. Most of what you built
held on 916 hidden windows (the reviewer's list is long: read it), and four findings are
the branch's. They are ruled in decision **N-393**. Read first, in the main checkout
(`/Users/edwardtan/git/solid-new`): N-393 in `docs/DECISIONS.md`, then the reviewer's
report whole, `docs/notes/2026-12-15/review-bn-dimvalue1-report.md` (the files of each
finding are in `review-bn-evidence/<case>/`, and its own folder is
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-dimvalue1/`).

Branch `dimvalue1`, worktree `/Users/edwardtan/git/solid-new/.worktrees/new/trialC`, head
`87ea419a`, tree clean.

## The four findings

1. **A number in another dimension.** Two lines; Length 1 placed; click Size, type 12,
   no Return; click the second line and a place (the ask for Length 2 opens at 20); click
   Size, Return. The file holds [10, 12]; `main` holds [10, 20]. (`sketch_ui.rs`
   868–870 calls `ask_from_size` only on Return; `dimensions/ask.rs` 179–184 gives the
   surviving text to whichever label is selected.)
2. **An answered ask still open on the worker's path.** A sketch of 63 circles and one
   line; Length 1, 14, Return or Tab; "Length 1 = 14 mm" and the canvas has the focus;
   a 9 typed on the canvas goes to Value and Save writes 9. A small sketch keeps 14.
   (`commands.rs` 97–98 returns when the worker takes the edit; `dimension_edit.rs`
   250–256 publishes the answer without ending the ask.)
3. **The same after Save and after a click.** 12 typed, Save clicked ("Length 1 = 12 mm
   … Saved"), a 3 on the canvas, Save: the file holds 3. And: a diameter, 24 typed, then
   Pick; click empty space; one click on the label; a 9 on the canvas; Save writes 9.
   (`ask.rs` 81–89, 143–145, 202–210: the stored ask is filtered by the selection and
   never cleared.)
4. **A false number in the new sentences.** A stored 0.000000001: "Length 1 = 0 mm …
   Escape to keep 0.000000001", then "Length 1 kept at 0 mm". A stored 12.3456789:
   "kept at 12.346", "stays 12.346 mm".

And two that law 5 covers, though `main` does the same: a placing click on another curve
with 12 typed applies the 12 and says nothing of it (`dimension_at` posts a status that
uses up `ask_said`, then `open_ask` replaces it); a click on another dimension's label
with 27 typed takes the 27 and then selects nothing ("No outline selected").

## The laws (N-393), each by construction

**A. One end.** An ask is one value held in one place, and it ends once, through one
function, for one of a closed list of reasons: answered (Return or Tab, reached); kept
(Escape); its text taken by a click, by Save, by a command; its dimension deselected,
deleted or undone; the sketch left; another ask opened. After its end nothing typed
anywhere reaches that dimension, and a digit on the canvas does what it did before your
branch. **Both paths of an answer end it:** the one that settles at once and the one
that comes back from the worker. The ask is *taken out of its place* at its end (an
`Option` taken, or its like), never found again by what is selected; the reasons are an
enum and the one function matches it with no default arm. A value that is refused does
not end the ask (law 3): that is the one case where it stays.

**B. One text.** While an ask is open there is one typed text and it is the ask's. What
is typed in Size is typed into it; every exit that takes the text takes that one; no
field holds a text of an ask after its end. How Size shows it is yours to choose; say
what a person sees.

**C. The number whole.** Every sentence the ask says of the value (the ask itself,
reached, kept, stays) gives the stored number as its field does, by
`fields::field_number`. The label drawn in the view keeps its three decimals. (Another
branch is changing `show_number`; do not touch that function: call `field_number`.)

**Law 5, completed.** What can be clicked is a closed list: empty space; another curve
with the tool in hand (it places the next dimension); another dimension's label, by one
click and by two; a toolbar button; a row of the tree. For each: the typed text is taken
first, the bar begins with what became of it, and the click then does what it does with
no ask open. Where the click opens the next ask, the receipt comes first in the same
sentence ("Length 1 = 12 mm. Diameter 1 = Ø20 mm. Type its value …").

## The table

Red first, on `87ea419a`: the reviewer's sequences as cells, failing on content. Then
from the lists above:
- a **state whose answer comes from the worker** (a sketch large enough; say where the
  line between the two paths is and how the table knows which it took), by every key;
- for **every end**, a digit on the canvas and then a Save: the saved value is the one
  the end left;
- **text left in Size** at every end, and then a second placement and Return in Size;
- the **click targets**, each with text typed;
- **0.000000001 and 12.3456789** in the four sentences, against literals written by
  hand (N-386, N-389);
- the ends from the enum: each reason reached through the window at least once, and the
  compiler forcing a new reason into the table.
Say the table's size, what is made and what is not, and how many cells are red on your
head before the repair.

## Not in this round

On `main` too and outside the ask; list each in the changelog's piece under "Still
open": text pending in Size at Save or at a click when no ask is open; a refused zero on
the worker's path that is put back as 10 with the canvas focused; an ordinary receipt's
three decimals where no ask speaks; a reference made by picks received as "Dimension
added (reference)". And say in the changelog that a diameter across a centreline is made
with the tool, the label placed across the line (N-391).

## Runs, at your final head

`main` has gained the toolbars that wrap (`toolwrap1`, decision N-392): **merge `main`
first** and build with the tests before anything else (N-391). Then, each with
`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, release, as tasks you can stop, each
waited for: the build; `cargo test --release --offline -p solid -- dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: edit_gate::`;
the source guards
(`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
`tools/gate/demos.sh`; each take-out of this round (A's end on the worker's path; A's
end after Save; the ask found again by selection; B; C; law 5's receipt before the next
ask; the click on a label), each failing on content; on hidden windows the reviewer's
four sequences and the two of law 5, each saved and the file read.
**Not yours:** the app's whole crate and the volumes (the architect's, on another
machine; the run of your head merged with `main` is going now, and its result will be
sent to you if it shows anything).

## The app, as before

The binary has no `--help`; start it only hidden with `--remote`, a file path and private
`SOLID_DATA_DIR`/`SOLID_LOCK_DIR`; end it with the remote client's `quit`, never `kill`;
never Open, Import STEP, Save As, Export STL or Export STEP. Read values whole
(`json=1`), typed text read back before Return.

## Hand back

Your last message is the report, in full: the head and commits; the ask's one place and
one end, with the enum's reasons and where each is reached; where Size's text goes and
what a person sees; the four sentences' numbers; law 5 by target; the table's size and
red count; each take-out; the windows' readings; the demos' diff if it changed (it
should not); each run's command, passed, failed, ignored, seconds; what you did not run;
the tree clean, every hidden window ended with `quit` and seen gone, nothing of yours
running.
