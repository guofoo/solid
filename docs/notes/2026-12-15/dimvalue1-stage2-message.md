# dimvalue1, stage 2: Dimension asks for its value (message to the same Opus engineer), 2026-12-15

Your measurement of 2026-12-14 was ruled in decision **N-357**, and the two branches it
waited for are merged. Build it now. Read first, in the main checkout
(`/Users/edwardtan/git/solid-new/docs/DECISIONS.md`): **N-357** (the eight laws as
ruled: eight of your ten, some changed), then N-352 (the two sentences of a typed value:
reached and said, or unchanged with the value it stays at and what holds it), N-362
(`rectsize1` as merged), N-369 (`barfit4`: the status bar's closing and the life of a
readout), N-373 and N-378 (`editwait1` as merged: the gate of Edit Sketch).

## Where

    /Users/edwardtan/git/solid-new/.worktrees/new/trialC     branch `dimvalue1`, at `main` (`0faf32d3`)

Not the worktree of your measurement (another branch has it). Your folder is the one you
had: `/private/tmp/claude-501/s/283008210176/scratchpad/dimvalue1/` (put this stage
under `stage2/`). The rules of your brief hold, with the last rule of
`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md` (decision N-364: read a
value from the window whole with the node's `json=1` form).

## The eight laws, as ruled (N-357 is the text; this is the short form)

1. **Every placement of a driving dimension asks:** by the tool, by picks and then the
   command, by a double click on a label. The dimension is selected alone, Value holds
   the focus with the whole value selected, and the bar says what it is and what the
   keys do ("Length 1 = 10 mm. Type its value and press Return, or Escape to keep 10.",
   then the freedoms as now). **Not** Sketch Fillet, and not a size typed while drawing.
2. **No key is lost:** what arrives between the placing click and the focus is held and
   goes to the ask; while an ask is open a number entered in the bar's Size field goes
   to it.
3. **Return or Tab:** reached and said, focus back to the canvas with the tool in hand;
   or nothing changes, the bar says the value it stays at and what holds it, through
   the same function as `rectsize1`'s fields, and the ask stays open, text selected.
4. **Escape steps back once:** the first ends the ask at the placed value, the next puts
   the tool down.
5. **A click elsewhere is never eaten and never silent:** it takes the typed text first,
   the bar's answer begins with what became of it, then the click does what a click
   there does. (Not a click refused until the value is settled.)
6. **Save during an ask** takes the typed text first under the same two sentences; with
   nothing typed it is a plain Save.
7. **A reference dimension asks nothing;** digits or Return after it say that it
   measures the part.
8. **One function decides the kind from the picks for both routes:** two parallel lines
   picked first measure their gap.
Not taken: Undo stays two steps, each with its receipt; one dimension too many is
refused as it is now on each route; a driven dimension goes to Later.

## What stands on `main` now that did not when you measured

- **`rectsize1`:** `Document::edit_sketch_checked`, `fields::stays` and the two
  sentences. Law 3 uses them; it does not make a second way to say a refusal.
- **`barfit4`:** the bar's answers are published through one place, a readout has a
  life that the next input ends, and a closing sentence points at marked rows. The
  ask's sentence and each law's receipt live under those rules: say for each sentence
  of yours which input ends it. Its tables (`bar_answers::`, `bar_fit::`,
  `bar_history::`, `finish::reach_table::`) stay green unchanged.
- **`editwait1`, the gate:** while the part's edges are being checked, presses and keys
  into a sketch's fields are refused with the check's sentence, and guards in
  `app/src/tests/sources.rs` hold a table of every way into a field
  (`commit_fields`, `start_field_edit`, `enter_field`, `finish_displayed`,
  `hold_field_exits`). **The gate's own code does not change (N-373).** Your ask goes in
  by the existing doors, each new caller gets its row with a true reason, and you say
  what an ask does in the three orders: a placement pressed while the check runs (no
  ask opens on a refused press); the check starting under an open ask (after an Undo):
  Return, Tab, a click elsewhere and Save follow the gate, the typed text stays, and
  when the check answers the ask is still open with its text; keys held by law 2 that
  the gate would refuse. If a law cannot be built without changing the gate, stop and
  say which.

## In work beside you (not merged; expect to merge with them)

- `finishsay1` changes the sentences of `app/src/deferred_input.rs`: each sentence of a
  held input says what was really waited for. Your new wait (the focus moving to Value)
  is a wait of its own with a sentence of its own by that rule; keep your change to
  that file small and in one place.
- `toolwrap1` keeps the Size field's caption "Size" and puts what the field takes in
  its grey hint (`sync_size_hint` in `sketch_ui.rs`). Do not build on it; keep your
  change to `sync_sketch_tools` small.
- `slotcorners1` adds checks inside `edit_sketch_checked` (model only).

## Done means, here

- **Red first:** the table of your proposal, generated from the lists: makers (the
  kinds by routes, with an axis, a part edge and a double click on a label) by states
  (free, last freedom, one too many, reference, unreachable) by keys (your nine, Escape
  twice, Save typed and untyped, digits before the frame, a number in Size while the
  ask is open, a click elsewhere with text typed). It enters through the window's event
  dispatch with real key and text events and the window's click path, and asserts on
  the saved value, the selection, the key focus, the sentence and the drawn label. The
  kinds and routes come from the program's own closed lists, and the table asserts its
  size. Say how many cells are red on `main`.
- **Each law's piece taken out alone** fails its cells on content.
- **On hidden windows:** the by-hand steps (a line of 10 set to 12 by three clicks and
  three keys), each law once, and the same in a sketch on a face, which you did not
  measure. The lost digits: your 2 of 13 runs, again, on this build.
- **The demos pass unchanged:** `git diff main -- demos` stays empty. If a demo's steps
  meet an ask they did not expect, stop and say which step; do not edit the demo.
- **The changelog** gains its piece under "v0.34.6 (in work, untagged)", in a person's
  words, with what is still open (your "Listed" of N-357 among it).

## Runs, at your final head

Merge `main` first if it has moved. Each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`,
offline, as tasks you can stop, and **wait for each to end before you hand back**: the
build; your table; `dimensions::`, `dimension_edit::`, `fields::`, `sketch_ui::`,
`sketch_tools::`, `edit_gate::`; the bar's tables; the guards that read the sources
(`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
`tools/gate/demos.sh`. If you change a file of the model or the engine, its whole crate
and `tools/gate/volumes.sh` as well.
**Not yours: the app's whole crate.** The architect runs it once at your final head on
another machine (decisions N-342, N-377).

## Hand back

Your last message is the report, in full: the head and commits; each law with where it
is built and its cells; the table's lists, its size and its red count on `main`; each
take-out; what an ask does under the gate, in the three orders; the door-table rows you
added; every sentence the bar can now say and which input ends it; each run's command,
passed, failed, ignored, seconds; pictures of an open ask in a sketch and in a sketch on
a face; what you did not run; the tree clean, every hidden window ended with `quit` and
seen gone, nothing of yours running.
