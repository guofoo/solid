# dimvalue1, round 8: the edit is the ask's from the moment it starts, whoever sends it (message to the engineer), 2026-12-18

Review BN's seventh read of your round 7 (`d4650ac1`) is in:
`docs/notes/2026-12-18/review-bn-dimvalue1-report7.md` in the main checkout
(`/Users/edwardtan/git/solid-new`, read only), its evidence in
`review-bn-evidence-seventh/`; decision N-450 in its `docs/DECISIONS.md`.

**What held: all of round 7.** Every input in the wait refused where it
arrives, on both fields, with Return and Tab as the sender; rounds 4, 5 and 6
by the reviewer's own steps; the ten changed files; the sixteen accessibility
actions; the notes at 1320, 760 and 483 points; five take-outs red on content.

**Not clean, on one finding: a wrong saved number.** When **Save** (its
button or Cmd-S) is what sends the ask's value, the wait is not the ask's at
all:

1. Pick, double-click Distance 1, type 44 in Value, click Save: "Solving
   sketch".
2. Double-click Diameter 1 and set Size to 16 by an accessibility
   `set_value`: handled, no refusal.
3. After the answer the first file holds [44, 2]; a second ask stands open on
   Diameter 1 with 16 in both fields; Save writes **[44, 16]**. The law gives
   [44, 2]. `main` keeps [44, 2] in the same case.

The reviewer read why, and I read the same on your head: `save_hand.rs:83`
starts the edit through `enter_field` (`panel_text.rs:230`, `:242`) and ends
the ask; the worker's edit is made with `ask: None`
(`dimension_edit.rs:205`); only one caller attaches the ask afterwards
(`commands.rs:113–114`). Four other calls start a field's edit and attach
nothing: `save_hand.rs:83`, `deferred_input.rs:877`, `field_choices.rs:176`,
`replies.rs:66`. `waiting_for_ask` (`ask_input.rs:48`) then says no.

## The ruling (N-450)

**Law S (b) is of the send, whoever makes it.** The edit is the ask's from the
moment it starts, and that is decided in **one place**: where the worker's
edit is made, from what the field is at that moment (an open ask owns it),
not attached by a caller after the fact. No caller sets the ask on the pending
edit. If the one place cannot know it without the caller, the caller passes it
**in**, as an argument the function cannot be called without.

**The senders are a list taken from the code**, not from memory: every call
that reaches the start of a dimension edit (today the five above; list them
again from your head by `git grep`). The table is that list by the input
tables you already have.

## Do

1. The one place, as ruled. `commands.rs`' attaching goes away or becomes it.
2. **A source guard**: nothing outside the one place writes the pending edit's
   ask; and the senders' table fails when a call that starts a dimension edit
   is added and not listed.
3. **The table by senders.** Each sender (Return, Tab, a press that blurs the
   field, Save's button, Cmd-S, the menu's Save, the close prompt's Save, a
   held exit replayed after an earlier solve, a choice field, a reply; say for
   each whether an ask's field can reach it, and show the ones that cannot by
   a test, not by a sentence) by your 19 window events and 16 accessibility
   actions, by 12 and 44, by Fit or not. Each cell: nothing queued, no second
   ask, the refusal's note, and **the file's bytes against numbers written by
   hand**.
4. **The reviewer's case as its own rows, by hand:** both Save routes by both
   sending fields: after the wait the file holds [44, 2]; no ask stands open
   on Diameter 1; Value and Size are what they were; the bar says the refusal;
   a second Cmd-S in the wait is refused and the first Save's write is kept
   whole.
5. **The changelog** says what is so: the wait is protected whatever sends the
   value. Listed there as still open, not repaired here: a refused Save's note
   speaks of typing; an unsupported accessibility action on Fit clears the
   note.
6. **One reading, no change:** a key pressed inside the wait and held until
   after the answer: what its repeats do once the answer is in (the field,
   the bar, the file). Report it; `main` replays its queue there.

## Not in this round

Nothing else changes: not the wording of the notes, not the ordinary wait
(`main`'s queue), not the tables' expectations of round 7 (if one must change,
say which and why before changing it).

## Stop and report, rather than decide, if

- a sender cannot be protected without changing what the ordinary wait does;
- an ask's field reaches the worker by a road that does not pass the one place;
- a round 7 expectation would change.

## Take-outs (show the failing lines)

With the one place's decision taken out for Save: the Save rows fail on the
file's bytes ([44, 16] for [44, 2]). With a sixth sender added and not listed:
the guard fails.

## The limit

N-434 said there is no eighth round on the wait by habit. This one is given
because the seventh read shows the rule holds on every input and names one
door left open with its hinge; it is the last. If the eighth read is not clean
on the wait, no ninth repair follows: the wait's design is read again by the
architect before any code, with another engineer.

## Runs (yours)

`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` before every cargo command and
gate script; offline; release. As in round 7:

- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `cargo test --release --offline -p solid -- dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: edit_gate:: editor_entry:: deferred_input::`
- `cargo test --release --offline -p solid -- replies:: visit:: worker_failures:: working_files:: save_hand:: close_prompt:: panel_text::`
- `cargo test --release --offline -p solid -- actions::tests:: refresh::tests::drafts:: sections::tests::`
- `cargo test --release --offline -p solid-viewport`
- `tools/gate/demos.sh` (all)

A window you start yourself is hidden, remote, with a file path and private
data and lock folders, and is ended with the remote's `quit`: the `solid`
binary has no `--help`, and `solid --help`, a bare `solid` or an unknown flag
opens a real window on the owner's screen. Never press Open, Import STEP, Save
As, Export STL or Export STEP, and never Save a document that has no path.

Not yours: the app's whole crate on the head merged with `main` (it goes to
another machine).

## Hand back (`report-round8.md` in your folder, and your last message)

What you changed, by file and commit; the senders' list as the code gives it
and what each can and cannot reach; the tables with what was red before; the
take-outs; the reading of item 6; the runs as a table (command, exit, passed,
failed, ignored, seconds), each figure from the command's own output; what you
did not run; `git status --short` (empty) and
`git log --oneline d4650ac1..dimvalue1`. Times from `date`.
