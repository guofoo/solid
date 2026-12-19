# finishsay1, round 4, second message: law N (c) (1) by construction (to the Codex engineer), 2026-12-16

Your round 4 (`93c32e43`) is in and read: the tables are the law's, the word is
kept at 483 points, nothing recorded changed. One thing I found by reading goes
back before the review, so that the review reads the head that can merge.
Decision N-437.

## What I read

Round 3 set the write on **any** `Changed` of a bound field
(`note_panel_changes`). Round 4 took that out, rightly, because a `Changed` can
be a deletion of nothing, and decides in `dispatch_panel_event`
(`app/src/panel_text.rs:246`), where the event that caused the change is known.
Every exit asks only the flag (`panel_text.edited(key)` in `commands.rs:76,87`,
`deferred_input.rs:806`, `save_hand.rs:74`, `replies.rs:64`, `edit_gate.rs:259`,
`inspect_view.rs:321,360`).

So law N (c) (1), "a field writes what it holds when its text is not the text it
was given", now holds only for a change that passed through that one function.
`app/src/main.rs` hands events to the widgets in **four** places and only the
last is the new function:

- `main.rs:315`: a key while the close prompt asks;
- `main.rs:320`: a key while the "open elsewhere" question stands;
- `main.rs:369`: Escape during an editor drag;
- `main.rs:424`: `dispatch_panel_event`.

A `KeyDown` that changes a field by the first two (Backspace, Delete, a cut, the
field's Undo or Redo) is not seen: the text differs from the given, the flag
says no, and an exit would not write it. Under round 3 the old rule covered
those places. I have not driven it; whether a bound field can hold the key focus
while either question stands is for you to establish. The direction is the one
that loses what a person did, so I do not leave it to a reviewer to find.

## Do

1. **Establish it first, as a test, red or green on `93c32e43`:** with a bound
   field holding the focus and showing a value, raise the close prompt (and,
   apart, the open-elsewhere question); send Backspace (a digit goes), then the
   prompt's Save; read the file. Then the same with the field's Undo after a
   typed digit. If a field cannot hold the focus there, show that by a test that
   asserts it, and say so.
2. **Close law (1) by construction, whatever step 1 shows:**
   - one function hands an event to the widgets: the three other places call it
     too, and a source check holds that non-test code calls `ui.handle_event` in
     one place;
   - and, where a bound field's `Changed` is collected by the ordinary handler,
     **a text that is not the given sets the write**, whatever event or caller
     delivered it. It never clears a write (a text back at the given by a road
     the door did not see keeps the last decision: that side only rounds what is
     shown). The door stays what decides case (2) and what clears.
3. **A table of the class:** the platform field's change sites that your
   inventory already lists × the hand-over places: each change is seen, or the
   general rule catches it; the exit writes what the field holds.
4. One take-out for each of the two parts of step 2, alone, failing on content.

Nothing else changes. No expectation should change: say so, or list any that
does. Commits on `finishsay1`, the tests first.

## Runs

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` exported first; offline, release.

- `cargo build --release --offline -p solid -p solid-remote-client`
- G, `field_numbers::` and A as you named them in your report
- `cargo test --release --offline -p solid -- panel_text:: fields:: close_prompt:: save_hand:: commands:: file_commands:: working_files:: actions:: deferred_input:: edit_gate:: inspect_view:: replies::`
- `tools/gate/demos.sh` (all)

The long group N is not run again for this; the whole crate is run on the
merged head after the review.

## Hand back

Short: the commits; what step 1 showed; the two parts as built; the table's
counts; the two take-outs with failing lines; the runs as a table (command,
exit, passed, failed, ignored, seconds); the tree clean, nothing of yours
running. The same text appended to `report6.md` under a heading of its own.
Times from `date`.

The rules are unchanged.
