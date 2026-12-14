# editwait1, round 2 (to the engineer of the branch), 2026-12-14

Review BH is not clean. The read is `docs/notes/2026-12-14/review-bh-editwait1.md`, its
scripts, outputs and two parts in `review-bh-evidence/` beside it (the reviewer's whole
folder is `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-editwait1/`).
Decision N-343 in `/Users/edwardtan/git/solid-new/docs/DECISIONS.md` is the ruling. Same
branch (`editwait1`, head `24f4b5cc`), same worktree (`.worktrees/v016`), same rules.

What held, so that you do not spend time on it: the seven lines on three starts, with 15
refused saves byte for byte and the tag still wrong (5, 20, 1620); older answers of the
worker refused; ten lines drawn without one refusal; no refusal that lasts for ever; the
whole gate out 82 cells, law 3 out 8, law 4 out 6; eight of the nine doors fail cells
when taken out; the app's whole crate on the trial merge, 1,357 passed, with two failures
that are `main`'s and not yours (at the end).

## 1. A refused key eats the draft (new on this branch; a loss of work)

Edit Sketch, a dimension changed, Line, three corners in free space, Undo, Return while
the check runs: the Return is refused with the sentence, and the three corners are gone;
Return again says "A line outline needs at least three corners". The saved sketch has six
curves for nine and the body 3600 mm³ for 3675; after Redo 4200 for 4275. The same with
Line Escape, Path Return and the numpad's Enter. `main` and the tag keep the work.
`sketch_key` (`app/src/sketch_ui.rs`) gives the key to the tool (`drawing.escape`,
`close_with`: `complete` and `finish_path` move the live gesture to `completed` and put an
empty one in its place) before `apply_drawing_effect` asks the gate (about 644 to 652);
the refusal then drops the effect.

**The rule (N-343, 1): a refusal changes nothing, and what is in hand is part of that.**
The gate is asked before an input is given to the tool, not after the tool has turned it
into an effect. After a refusal the live chain, a typed field, the picks and the tool are
as they were, and the same input after the check does what it would have done.

Held as a class, not as these four keys: for every input of the table that can end,
commit or drop what is in hand (take the list from the code), a state "a draft in hand":
a Line of three corners and a Path of two segments, each made before an Undo and before a
Redo. Closed: refused, the draft there. Then the check ends and the same input is given
again: the draft is committed, and the cell asserts the saved curves (nine against six)
and the built volume by hand: the corners (-33,45), (-28,41), (-18,43) enclose 25 mm²,
3 mm deep, so 3600 + 75 = 3675, and 4200 + 75 = 4275 after Redo.

Not refused, by rule, as on the tag, and said in the changelog: Backspace taking one
corner back (a taking back, like Undo); Finish Sketch, a row of the tree and Save, which
commit the chain in hand (they are exits; every corner in the chain was taken while the
gate was open, and the reviewer found the file the same as the checked control's).

## 2. A rolled-back sketch takes the stored pose (`main`'s and the tag's fault, through your door)

The reviewer's `rollback-input.solid.unchecked`: Roll Back before Cut 2, Edit Sketch on
"Sketch 3 (rolled back)", Dimension on Point 2: 5 mm is written where the part gives
22.5, and Cut 2 builds 76023.806 mm³ for 75269.425. A rolled row never enters the
request, `BuildList::mark_pending` does not mark it, `support_unchecked` answers false,
and `display_geometry` falls back to the file's pose. No answer will come for that row
while it is rolled back.

**The rule (N-343, 2): the gate is open only on a checked answer in hand for this sketch
on the document as it is. "Nothing was asked" is not "checked".** Where no answer is
coming (the sketch is rolled back and follows an edge of the part), the editor says so
and names the way out, at the opening and at each refused input, in one sentence of your
wording, of the kind "Roll forward to change Sketch 3: its support edges are checked when
it is built". Its figures are masked as they are during a check (law 3). A rolled-back
sketch that follows no edge of the part is edited as before. Where the checked answer for
the document as it is happens to be in hand (the reviewer's case of a sketch checked
before the Roll Back), the gate may be open only if your state can say that truthfully;
if it cannot, closed.

In the table: a sixth state, "rolled back, never checked", for every input: refused with
that sentence, the saved file byte for byte. And the reviewer's case end to end: after
Roll Forward and the same edit, 22.5 and 75269.425.

If this needs the engine to be asked for a rolled row, stop and tell me with what you
found: that is not this round.

## 3. The ninth door holds no cell

`start_dimension_edit` taken out fails 0 of 205. The reviewer reached it on a hidden
window with the large sketch (64 curves; `heavyfield.out`): 12 changed to 14 by Return and
by leaving the field was accepted during the check, and the file kept x about -5 and the
reference at 45 where the checked ones are 22.5 and 100. A cell that reaches that door
and fails with it out.

## Smaller: in this round only if it is a few lines, else a line of the changelog

- Leaving a refused field: the refusal's sentence is replaced at once by the selection's
  line. The refusal is what should stay said.

## The changelog's piece

It says the editor changes nothing and nothing is lost: true after this round, the draft
included. Say also what is not refused during a check (the exits above; a rename; picks,
views, tools, Undo and Redo); that the hint of the check can be on the toolbar alone while
the bar gives the tool's line; and the rolled-back sketch with its sentence.

## Not yours

- Two tests of the app are red on `main`: the guard `tests::seam::the_window_asks_the_engine_for_pick_meaning`
  (a range read as a field at `app/src/refresh.rs:93`) and
  `refresh::tests::approx1::table_enclosure_fillet` (a recorded line). They are repaired on
  `mainred1` (N-342). Do not repair them; merge `main` before your last runs, and if they
  are still red there, report them as `main`'s.
- The receipt test that failed once for you
  (`edge_edit::tests::a_failed_edges_receipt_keeps_the_rest_of_its_parts_sentence`) passed
  40 times of 40 for the reviewer on both heads. It stays unexplained and watched.

## Runs on the final head (release, offline, four threads, each long one a task you can stop)

- `edit_gate`'s tests; the put-backs: rule 1's repair out, rule 2's out, the ninth door
  out, each alone, failing on content, with the counts.
- Hidden windows: the reviewer's loss case (Undo and Redo; Line Return, Line Escape, Path
  Return, the numpad's Enter) and the rolled-back case.
- The guards that read the sources:
  `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- The app's whole crate once (`cargo test --release --offline -p solid --no-fail-fast`,
  some two and a half hours at four threads).
- `tools/gate/demos.sh`, all of it, as it stands.
- Not run: the model's and the engine's crates and the volumes, unless you touch them.

Hand back in at most 450 words: the commits; each rule as built and where the gate is now
asked; the table's size and what failed before the repair; the put-backs with counts; the
window runs; the runs with counts and seconds; what was not run; the tree clean and
nothing of yours running.
