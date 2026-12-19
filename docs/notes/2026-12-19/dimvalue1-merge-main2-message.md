# dimvalue1: `main` has the status bar's wording in it; the second merge and the ruled cell, one round (message to the engineer), 2026-12-19 (decisions N-463, N-484)

Your first merge (`69e10a22`) stopped, as told, on one cell; it is ruled
below. Since then `finishsay1` has merged into `main` (`2e3a543d`, today
at 00:16; decision N-484 in `docs/DECISIONS.md` of the main checkout,
`/Users/edwardtan/git/solid-new`, read only). `dimvalue1` no longer
merges without conflict. Merge `main` (as it stands when you start) into
`dimvalue1` in your worktree; the eighth read is of that head.

## The other side, described

`git merge main` shows nine files in conflict, fourteen places:
`app/src/commands.rs` (2), `deferred_input.rs` (1), `dimension_edit.rs`
(2), `dimensions.rs` (1), `field_choices.rs` (1), `panel_text.rs` (3),
`replies.rs` (1), `save_hand.rs` (2), `tests/sources.rs` (1). Nine more
files merge by themselves (`actions.rs`, `fields.rs`, `main.rs`,
`picks.rs`, `refresh.rs`, `dimensions/tests.rs`,
`refresh/tests/bar_fit.rs`, `visit/tests/savehand/cells.txt`, the
changelog): read what git did there too.

What `main`'s side is. Its author's own words are in
`docs/notes/2026-12-18/finishsay1-stage2-handback-codex.md`,
`finishsay1-stage2b-handback-codex.md` and `review-bo-finishsay1-report.md`
(in your worktree once `main` is in), and in its changelog entry. As I
read the fourteen places, three things of `main`'s meet yours:

1. **Whether a field was typed in is a record, not a comparison.**
   `main` binds the edit event to its panel control and takes it once, on
   exit or on Save (`PanelText::edited(key)`). With that it dropped
   `shown` from `start_field_edit`, `enter_field` and
   `FieldExit::finish_displayed`, ends the visit on every exit but
   Escape, and in `save_hand.rs` asks `!self.s.panel_text.edited(key)`
   where yours asks `text == shown`. Yours carries `shown` and the ask's
   `response` (`dimensions::ask::WorkerExit`) through the same three
   functions and ends the visit only when the text differs from what is
   shown.
2. **A value already solved is not sent again.** `main`'s
   `already_solved(owner, field, text)` stands at the place in
   `dimension_edit.rs` where your `EditPath` chooses between at once and
   the worker and where your `submitted` gains `response`.
3. **How a number is written in the Value row.** `main`:
   `crate::fields::field_number(v)`, which is the model's
   `solid_model::field_number`. Yours: `ask::value_text(v)`, "single
   formatting choice for the Value row and every sentence about it"
   (N-405).

## What is ruled

- **(i) One question, one answer.** "Did the person type in this field
  in this visit" is asked of `main`'s record, once. The merged code does
  not ask it a second time by comparing with `shown`. `shown` stays only
  where the ask's own law needs the value as shown (law A: Save takes
  the open ask's text; the ask's sentences). The ask's `response` is
  yours and is carried through the three functions.
- **(ii) Both.** A value already solved is not sent again; an edit that
  is the ask's is the ask's from the moment it starts, decided in the
  one place round 8 made. Neither side's check is dropped.
- **(iii) One formatter in the app.** Measure first: `merge2_numbers.tsv`
  in your folder, `field_number` against `value_text` over every number
  either side's tables use and these: 0, -0, 12, 12.5, 12.5000001,
  0.1 + 0.2, 1e-7, 1e-4, 999999.5, 1e9, 1e15, a negative of each.
  *If every row agrees,* `value_text` calls the model's `field_number`
  and the Value row uses yours by name. *If one row differs, stop with the table:*
  which text a person reads for a dimension's value is a ruling.
- **(iv) The door.** The order N-453 ruled stands (the press record
  first, then your filter, and what it refuses goes no further). `main`'s
  panel hand-overs are now one function, `dispatch_panel_event`
  (`app/src/panel_text.rs`); your filter stands before it as it stood
  before the four.
- **(v) Source checks:** both sides', whole. An inventory that finds a
  caller which came with `main` is extended by listing it; a hit in
  production code outside the places a check's comment names is not
  entered: stop and report.
- **If the two sides' tables cannot both be green under (i) to (iv),
  stop and report** the cell, on which side it fails and what would pass
  it. Do not choose between two laws yourself; you stopped rightly last
  time.

## The cell from your first merge (N-463)

`editor_entry::tests::transition::two_presses_in_the_document_view`,
`label same`. Ruled: `main`'s law in that table is that the second press
of a double click does what a double click does there and leaves the
entry's state alone; on `dimvalue1` a double click on a driving
dimension's label opens the value's ask, which is the branch's purpose.
The cell `(label, same)` gets its own expectation: the ask's sentence,
taken from where the ask's table takes it, and it asserts as well that
the ask is open once and that nothing was sent. The other label cells
stay as they are. A changed expectation named with its law; no test
dropped (N-069).

## No test dropped

The names of every function under `#[test]` in `app/`, `crates/` and
`tools/` on `main`, on `69e10a22` and on your merged head: every name on
either side is on the merged head. The three counts and any missing name
in the hand-back.

## Runs (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`; offline; release; one heavy run at a time)

- the seven guards:
  `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`;
- your side's modules, as at the first merge (your `merge-runs.sh`), with
  `editor_entry:: edit_gate::`;
- `main`'s side: `cargo test --release --offline -p solid -- refresh:: finish:: visit:: fields:: replies:: commands:: dimensions:: deferred_input::`;
- `cargo build --release --offline -p solid -p solid-remote-client`, then
  `tools/gate/demos.sh`;
- your eight hidden windows again, on the merged head: what each saved.

Not yours: the app's whole crate on the merged tree and the volumes (the
node's, after the eighth read).

## Hand back

`report-merge2.md` in your folder and your last message the same text:
each of the fourteen places with what stands there and under which of
(i) to (v); what git merged by itself that you changed, if anything; the
numbers' table and its verdict; the cell; the three counts of test
names; the runs (exit, passed, failed, ignored, seconds); the windows;
anything you stopped on; what you did not run; `git status --short`
(empty). Times from `date`.

## As before

The app's binary has no `--help`: a bare `solid`, `solid --help` or an
unknown flag opens a real window on the owner's screen. Hidden private
windows only (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path,
`SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of your own), each ended with the
remote client's `quit`; never Open, Import, Save As or an Export; never
Save on a document without a path. Never a bare `patch` (use
`git apply`); never `kill` or `pkill` a window. Commit on your branch;
write nowhere outside your worktree and your folder.
