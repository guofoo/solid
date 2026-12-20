# Review CD, second read: fieldundo1 rounds 4, 5 and 6 (`c11e1b9d`) on the trial with today's `main` (message to the Codex reviewer), 2026-12-20 (decisions N-489, N-515, N-591, N-616)

Your report ("Not clean": a refused Apply Row loses the previous value
from the field's Undo) went back to the same engineer with two
rulings (N-489). Three rounds have come in since, and `main` has
gained the new dimension's ask, which the branch had to take in. This
read is of all three together, on the trial, in your own session.

**You run with your sandbox on this time** (the header says what that
means). You cannot open a window. Everything is judged through the
app's own test harness, which drives the real widgets inside the test
binary (`Win` in `app/src/dimensions/ask_table.rs`, and the tables
under `app/src/refresh/tests/field_numbers/`), by private tests of
your own in the trial's worktree. Each step you would have made in a
window, and cannot judge without one, goes into `needs-a-window.md`
in your folder as steps a tester can follow (the file, the clicks and
keys in order, what to read and what the hand answer is). A tester of
another kind makes them before anything merges.

## What is read

    trial/fieldundo1-main3 = 50916eb1
      parents: main 3b56fe51, fieldundo1 c11e1b9d

No conflict. Seven commits since the head you read (`91774552`):

- Round 4 (`9807a089`, `ef8fcb07`, `cb2f7644`; after a merge of
  `main`, `5e378b7d`): a refused draft outside the panel keeps its
  visit wherever the focus went (law U (e)); an Apply that finds
  nothing to change has taken the text (law U (b)); refusals sent as a
  person sends them, in a table made from the forms; the changelog
  made true.
- Round 5 (`2a89ce6f`, `0473945c`): the cells round 4 owed found two
  faults. A: a refused Apply Row, command first, under the edit gate
  left the refused text in Count's history (the gate answered for the
  size, not for the Row's fields). B, round 4's own: every field of a
  refused form was remembered as refused, so a field left earlier
  kept its earlier visit, and Cmd+Z in Spacing showed 14 where the
  entry was 10. Repaired at the door (`app/src/panel_text.rs`): only
  the field whose visit was opened last is answered.
- Round 6 (`b1869592`, the merge of `main` at `ac9886df`; `c11e1b9d`):
  both sides kept in `end_panel_input` (`app/src/panel_text.rs`) and
  in the sketch command (`app/src/sketch_ui.rs`); 336 new cells for
  the ask in `app/src/dimensions/ask_ends/undo.rs`; the source guard
  changed (below, item 4 d); one bullet in the changelog.

The engineer's three reports, the three messages it was given and its
tables are in your folder under `notes/`.

## The law you are judging against

- **U (e): a refused draft is the same visit and keeps its history**,
  in every field, the fields outside the panel included, wherever the
  focus went when the form refused. Cmd+Z back in the field brings the
  entry before the refused text, never anything older than the visit.
- **U (b): an Apply that finds nothing to change has taken the text;
  the visit ends there.** So does every exit that ends the field's
  use (a form closed, a command taking the size, the ask's ten ends).
- **U (a): another field's typing is not this field's history.**
- Your finding 3 of the first read (disabled placement fields take
  typing) is `main`'s and is queued by itself: not a finding here.
- **Ruled already, not a finding of this read (N-616):** inside the
  new dimension's ask, after it refuses a value, Cmd+Z in Value or
  Size brings nothing back (56 of the engineer's 64 cells; its test
  is kept, ignored). It needs the ask's own refusal changed and is
  queued. What I ask about it is item 3 b.

## Asked

1. **Your findings, by the harness.** Your three trials of the first
   read and Radius −1 by Return; your finding 2 (Count 4, then 3,
   Apply Row, away and back, Cmd+Z): as cells of your own on the
   trial. For each: what Cmd+Z brings back, and what the saved file
   holds. Where the same cell can be made in `main`'s tree, what
   `main` does.
2. **Each repair put back, alone, and restored**, with the test that
   goes red and its line:
   - round 4: the door's memory of a refused draft; one form's Refused
     answer; Unchanged turned to Took;
   - round 5: fault A's lines (`app/src/edit_gate.rs`,
     `app/src/sketch_ui/picking.rs`); fault B's repair at the door
     (answer every field of the refused form again, as round 4 did);
   - round 6: `break_history` in `end_panel_input` (the engineer has
     `visits::law_u_an_exit_with_the_focus_staying` red with 20
     faults of 48); the Took answer in the sketch command where the
     bar clears the text.
3. **One step to the side. These are asked; add your own.**
   - (a) **The other way round:** a refused draft must not keep a
     visit it should lose. After a refusal: the form closed and
     reopened; the field given another binding (another row
     selected); the text taken by a later Apply; Save or Cmd+S
     ("Entry not applied"); a second, different refusal on the same
     field; a refusal on one field and typing in another, in both
     orders and with three fields. In each, Cmd+Z reaches nothing
     from before the visit and nothing of another row or field.
     Fault B was of this kind and was found by a table, not by a
     reader: look for its neighbours.
   - (b) **The ask's refusal, which stays open.** Is anything lost or
     written there? After a refused 0 (and a refused "abc"), by each
     of the ask's ten ends and on both paths: the file holds what the
     end says by hand (10, or nothing), never the refused text and
     never a standing Size; after the end, Cmd+Z in Size and in Value
     reaches nothing typed or refused during the ask. And say whether
     `main` behaves the same inside the ask (it has the ask without
     the branch).
   - (c) **The record nobody can see.** The engineer kept `main`'s
     form in the sketch command: no Took while a dimension is being
     placed. It says a refused record for Size then stays after
     placing on a refused standing Size, and that no Cmd+Z can see
     it, because every path that gives Size the focus again has
     emptied its history first. Try to see it: the tool changed
     during an ask; the sketch left and entered again; a second ask
     opened straight after the first; Escape; the document's Undo
     while the ask is open; the worker path with the answer late. A
     text refused earlier that comes back by Cmd+Z and can then be
     applied or saved is the finding.
   - (d) **Input held before a field.** The engineer puts
     `deferred_input.rs` (`hold_for_value_focus`: keys queued until
     Value has the focus) and `ask_input.rs` (presses refused while
     the worker solves) in no list, because they refuse an input
     before it reaches a field. Check the first: when the queued keys
     are delivered, is what they typed one visit with the draft that
     stood, and does Cmd+Z stay inside it.
   - (e) **The panel's own fields:** what round 3 held (your 20
     rounded cases, a sample of eight) on the trial.
4. **The source check** (`app/src/tests/sources.rs`,
   `every_exit_of_a_field_outside_the_panel_answers_for_its_text`).
   - (a) A new reader of a field's text that neither answers nor is
     named, put into an app file: the check must fail.
   - (b) The functions it names as exempt (read the list, and the
     four new ones first: `commit_fields`, `open_ask`, `ask_exit`,
     `clear_size`): is each reason true of the code.
   - (c) A refusing exit that reads no field: the engineer says the
     check cannot see one. Does any exist besides the edit gate.
   - (d) **The check now leaves out modules declared for tests
     alone** (`#[cfg(test)] mod name;`), with every file under them.
     Put a reader into a file that is not under such a module but
     sits beside one, into a module declared both for tests and
     otherwise, and into a file reached by a `#[path]`: each must
     still be caught. Say whether any app code that is not a test
     can now hide from the check.
5. **The changelog on the trial:** the branch's entry (refused
   values, an Apply with nothing to change, unapplied text, the new
   bullet about the ask) and `main`'s entry for the new dimension,
   each sentence against the build.
6. **Runs, on the trial, one at a time:** the seven guards
   (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
   `cargo test --release --offline -p solid -- dimensions::ask_ends:: visits:: edit_gate:: sketch_copies::`,
   and the ignored test once by name with `--include-ignored` to see
   its count; your own cells. Not yours: the engineer's whole module
   run (707 passed and 1 ignored in two and a half hours; I recounted
   its log) and the app's whole crate, which is run on the trial
   merge before anything merges.

## The verdict

A review is clean when it confirms no loss of work and no wrong part
or number (N-101); a typed entry that a person must type again is a
loss of work. First line of `report2.md`: `Clean` or `Not clean — …`.
For each finding: the cell (steps, hand answer, what the trial does,
what `main` does) and whether a window is needed to be sure. Then
what held, the take-outs with their red lines, the side probes with
counts, `needs-a-window.md` named, the runs with exit, passed,
failed, ignored and seconds, the times from `date`, and every probe
you did not run.
