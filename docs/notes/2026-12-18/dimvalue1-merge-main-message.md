# dimvalue1: round 8 is taken; merge `main` into the branch before the eighth read (message to the engineer), 2026-12-18

Round 8 (`c79188c7`) is taken as handed back
(`docs/notes/2026-12-18/dimvalue1-round8-handback-codex.md` in the main
checkout, `/Users/edwardtan/git/solid-new`, read only; decision N-453). The
senders' table found what the seventh read could not: three of the five
calls were unprotected, not one (Save 420 of 420, a held exit replayed 140 of
140, a reply 140 of 140). The one place is the repair.

**The held key (your reading, item 6): listed, not changed.** A key pressed
inside the wait and held past the answer: the first press is refused, the
repeats after the answer type into the field (12 becomes 5, then 55, and
Save writes 55). Law S (b) ends at the answer, the field shows what is typed
and the finger is on the key. It goes into the changelog's still-open list
in your words; no code changes for it.

## One more job before the eighth read: `main` has moved

At 19:04 `gatefew1` stage 2 merged into `main` (`d17e3259`, decision N-452):
Edit Sketch opens once, on a checked answer, with the part on screen until
then. It changes the same door of the window that your filter stands at, and
`dimvalue1` no longer merges without conflict. The eighth read must be of the
merged head. Merge `main` (as it stands when you start, at or after
`d17e3259`) into `dimvalue1` in your worktree.

### The other side, described

`git merge main` shows two files in conflict.

1. `app/src/main.rs`
   - the `mod` list: yours adds `mod ask_input;`, `main` adds
     `mod editor_entry;`. Both.
   - `handle_event`, the window's door. Yours: `filter_ask_input` first (stop
     or replace), then `ask_check`, `hold_toolbar_rows`, `hold_window_event`,
     then `input_scope(… dispatch_on_window)`. `main`'s:
     `self.entry_press.observe(event)` first; then, if an entry's end
     sentence stands (`entry_end`), new input retires it (`clear_entry_end`;
     a release, a key's repeat and a reply are not new input); then
     `hold_toolbar_rows`, `hold_window_event`; then `input_scope` with
     Escape going to `escape_entry` while an Edit Sketch request waits
     (`app.s.entry`), else `dispatch_window_event`. `main` kept the name
     `dispatch_window_event`; yours renamed it `dispatch_on_window`.
   - What `main`'s pieces are for (read `app/src/editor_entry.rs` and its
     tests under `app/src/editor_entry/tests/`): `entry_press` remembers
     where a press began, so that a click begun in the part stays the part's
     when the sketch opens under it; `entry_end` is "Edit Sketch cancelled",
     kept on the bar until the next new input; `s.entry` is an Edit Sketch
     request waiting in the part for its checked answer.
2. `app/src/tests/sources.rs`: both sides added source checks at one place.
   Yours: `the_window_leaves_finger_state_to_makepad`,
   `the_ask_filter_precedes_the_solve_queue_and_never_enqueues_input`,
   `pub(crate) mod senders;`. `main`'s: `only_checked_entry_makes_an_editor`,
   `every_reader_of_a_tap_count_is_known`. All of them, whole.

### The ruling for the door (N-453): the order, and why

1. **`entry_press.observe(event)` sees every event as it arrived, first.** It
   is a record of what the hand did, not a taker of input; if the filter
   stopped an event before it, the record would miss a press or its release
   and a later click would be given to the wrong mode.
2. **Then your filter.** An event it refuses goes no further: it retires
   nothing, is not held and is not dispatched (law S (b): the window takes
   nothing). An event it replaces goes on in its replaced form.
3. Then `main`'s retiring of the entry's end on new input, your `ask_check`,
   the toolbar rows, `hold_window_event`, and the scope with `main`'s Escape
   branch around the dispatch. One name for the dispatch function: `main`'s
   (`dispatch_window_event`), so the next merge finds it.

If the two tables cannot both be green in this order, **stop and report**
which cell on which side fails and what order would pass it; do not choose
another order yourself.

### The two waits do not meet: show it by tests

As I read both sides, an ask's wait exists only inside a sketch and an Edit
Sketch request only in the part, so no event can belong to both. Show it, in
a test file of your own under `dimensions/ask_ends/wait/`:

- during an ask's wait, each way of asking for Edit Sketch that can be
  reached from inside a sketch (a double click on another sketch's row or
  name, the row's menu, the toolbar if it is there) is refused by your
  filter: no request (`s.entry` stays none), nothing queued, the file's
  bytes by hand;
- while an Edit Sketch request waits in the part there is no ask and
  `waiting_for_ask()` is false: your filter passes every one of the 19 window
  inputs through untouched (`editor_entry`'s own tables then say what each
  does: run them, do not copy them);
- "Edit Sketch cancelled" standing on the bar when a sketch is entered and
  an ask sends: say whether it can happen at all; if it can, a refused input
  leaves the sentence where it is.

If you find a state where both waits are live, **stop and report** it with
the steps; that is a ruling, not a merge.

### Source checks that may go red

- `every_reader_of_a_tap_count_is_known` (from `main`) holds a table of
  files and counts of the words `tap_count`, `taps`, `second_on` and the
  like. Your files may add hits. A hit that is a made-up count in a test or a
  call of a test helper is entered with its count, and you say what each is.
  **A hit that reads Makepad's tap count in production code outside the
  places the check's comment names is not entered: stop and report.**
- `only_checked_entry_makes_an_editor` (from `main`): if your code makes it
  red, stop and report; do not change the check.
- Your own `the_ask_filter_precedes_the_solve_queue_and_never_enqueues_input`
  and the senders' inventory must hold on the merged tree unchanged; if the
  inventory finds a new caller that came with `main`, list it and cross it
  as the others are.

### The changelog

Your entry and `main`'s both stand. Add the held key to your still-open
list. Nothing of `main`'s entry changes.

### No test dropped

List the names of every function under `#[test]` in `app/`, `crates/` and
`tools/` on `main`, on `c79188c7` and on your merged head: every name on
either side is on the merged head. Put the three counts and any missing name
in the hand-back.

## Runs (yours)

`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` first; offline; release.
T means `cargo test --release --offline -p solid --`.

- `cargo build --release --offline -p solid -p solid-remote-client`
- T `tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- T `dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: deferred_input::`
- T `replies:: visit:: worker_failures:: working_files:: save_hand:: close_prompt:: panel_text::`
- T `actions::tests:: refresh::tests::drafts:: sections::tests::`
- T `bar_answers:: bar_fit:: bar_history:: finish::reach_table:: tests::toolbar_wrap::`
- T `editor_entry:: edit_gate::` (`main`'s tables of the entry; about an hour
  and a half here at four threads: start it so that you can stop it, and run
  it once, last)
- `cargo test --release --offline -p solid-viewport`
- your eight windows of round 8 once more on the merged build
  (`r8-windows.py`), hidden, remote, private folders, ended with `quit`.

The `solid` binary has no `--help`: `solid --help`, a bare `solid` or an
unknown flag opens a real window on the owner's screen. Never press Open,
Import STEP, Save As, Export STL or Export STEP, and never Save a document
that has no path.

Not yours: the app's whole crate, the volumes and every demo on the merged
head (another machine runs them when you hand back).

## Commits

The merge commit ("Merge main into dimvalue1: Edit Sketch opens once, on a
checked answer (gatefew1 stage 2, N-452)"); a commit for the tests that show
the two waits do not meet; a commit for a source check's table if one had
to change; the changelog's. `git add` by path. Nothing is pushed.

## Hand back (`report-merge.md` in your folder, and your last message)

First line: "Merged, nothing dropped" or "Stopped:" with the reason. Then:
each conflict and its resolution with the lines of `handle_event` as they
now read; the tests of the two waits with their counts; every source check
that went red and what you did; the three counts of tests; the runs as a
table (command, exit, passed, failed, ignored, seconds, from the commands'
own output); what you did not run; `git status --short` (empty) and
`git log --oneline c79188c7..dimvalue1`. Times from `date`.

Another branch (`finishsay1`) is about to merge into `main` too; it changes
the four places in `main.rs` that hand an event to the widgets into calls of
one function. That merge is a later message with its own description: do
not wait for it and do not merge anything but `main`.
