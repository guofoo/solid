# finishsay1: merge `main` into the branch, with no side's test dropped (brief for a fresh engineer), 2026-12-18

You are an engineer on a Rust CAD application (`solid`, on Makepad). You wrote
none of this code. The job is small and exact: one merge, two conflicts in
test files, the checks that show nothing was dropped, and three sentences in
the changelog. You change no production behaviour.

## Where

- Worktree (yours for this job): `/Users/edwardtan/git/solid-new/.worktrees/new/port1`,
  branch `finishsay1`, head `bf063ea3`, clean. Work only there.
- The main checkout `/Users/edwardtan/git/solid-new` is read only for you. You
  merge its branch `main` as it stands when you start (at or after `d17e3259`).
- Your folder for logs and your report:
  `/private/tmp/claude-501/s/283008210176/scratchpad/opus/finishsay1-merge/`.
- The rules for every worker: `/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.
  Read them before your first command.

## What happened

`finishsay1` (what the bar and the fields say about numbers and finishes) was
reviewed clean today (decision N-450; the report is
`docs/notes/2026-12-18/review-bv-finishsay1-report.md` in the main checkout).
Before it could merge, another branch merged into `main` at 19:04:
`gatefew1` stage 2 (`d17e3259`, decision N-452: Edit Sketch opens once, on a
checked answer, with the part on screen until then). The two now conflict in
two test files. `git merge main` in your worktree shows both.

## The two conflicts, and what each side wants

1. `app/src/refresh/tests/bar_answers.rs`, the helper `click`:
   - `main` (from `gatefew1`): the body gained a first line,
     `if taps == 2 { click(app, cx, id, heading, shift, 1); }`.
   - `finishsay1`: the function became `pub(super)`.
   - Both: `pub(super) fn click(…)` with `main`'s first line.
2. `app/src/tests/sources.rs`: both sides added source checks at one place.
   - `main`: `only_checked_entry_makes_an_editor` and
     `every_reader_of_a_tap_count_is_known`.
   - `finishsay1`: `one_place_hands_events_to_the_widgets`.
   - Both: all three, whole.

## What may go red after the merge, and what you do about each

These are checks of the source, and each side's code is new to the other's.

- `every_reader_of_a_tap_count_is_known` holds a table of files and counts of
  the words `tap_count`, `taps`, `second_on` and the like. `finishsay1`
  changes some of those files and adds test files that call `click(…, taps)`.
  If the table is red: read every new or changed hit. A hit that is a made-up
  count passed by a test, or a call of the test helper, is entered in the
  table with its count. **A hit that reads Makepad's tap count in production
  code outside the places the check's comment names is not entered: stop and
  report it.**
- `only_checked_entry_makes_an_editor` wants one maker of an `Editor` and
  three calls of `.make_editor(`. If `finishsay1`'s code makes it red, **stop
  and report**; do not change the check.
- `one_place_hands_events_to_the_widgets` wants `ui.handle_event(` in
  `app/src/panel_text.rs` `dispatch_panel_event` alone. If `main`'s code makes
  it red (a second place hands events to the widgets), **stop and report**
  with the place; do not widen the check and do not reroute the code.
- Two helpers shorten a name in its middle: `finishsay1`'s `direction_name`
  and `gatefew1`'s `short_name`. Keep both as they are. Say in the hand-back
  whether they can give different texts for one name at one width (read
  them; one example each way is enough). Do not unify them.
- Anything else that is red, or any conflict beyond the two above: **stop and
  report**. You repair nothing that is not a consequence of the merge, and a
  consequence that needs production code changed is reported, not made.

## The changelog (on the branch, a commit of its own after the merge)

In `finishsay1`'s entry in `CHANGELOG.md` (the paragraph that begins "Fields
show up to six decimal places"):

1. The sentence "If you undo the typing in the field or erase what you added
   to get back to the original text, the stored value stays as it was." is
   true only inside one edit. Make it say so: "… the stored value stays as it
   was, as long as you have not left the field in between."
2. Add to that entry's **Still open** list:
   - "A field's own Undo (Cmd-Z in the field) used after you have left the
     field once brings back the rounded text the field showed before, and
     leaving the field again writes it. A Circular Pattern's Angle of
     359.9999996, changed to 11 and undone that way, is saved as 360 and the
     pattern closes: the reviewers' part goes from 48000 to 72000 mm³. The bar
     says “(full circle)” when it happens. Undo in the toolbar takes the
     change back." Check the last sentence against the review's report
     (its section on what `main` does too) before you write it; if the report
     does not show it, leave that sentence out and say so.
   - "Messages about creating a feature shorten names to their first 14 and
     last 6 characters even when the whole name would fit, and the cut can
     fall inside an emoji."
3. Add `N-450` to the decision numbers the entry's heading lists, if it lists
   any.

Wording: plain, as the entry is written; typographic quotes as the file uses.

## Show that no test was dropped

After the merge, list the names of every function under `#[test]` in
`app/`, `crates/` and `tools/` on three trees: `main`, `bf063ea3`, and your
merged head. Every name on either side is on the merged head (a script of a
few lines in your folder; put its three counts and any missing name in the
hand-back). The same for the files under `demos/`.

## Runs (yours)

`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` before every cargo command;
offline; release. T means `cargo test --release --offline -p solid --`.

- `cargo build --release --offline -p solid -p solid-remote-client`
- T `tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- T `bar_answers:: bar_fit:: bar_history:: finish::reach_table:: tests::toolbar_wrap::`
- T `field_numbers:: fields::`
- `cargo test --release --offline -p solid-viewport`
- `cargo test --release --offline -p solid-model -p solid-engine` only if the
  merge touched a file under `crates/model` or `crates/engine` that both
  sides changed (say which).

Not yours: `editor_entry::` and `edit_gate::` (an hour and more here), the
app's whole crate, the volumes and the demos. They are run on another machine
on your merged head as soon as you hand back.

**Do not start the application.** The `solid` binary has no `--help`:
`solid --help`, a bare `solid` or an unknown flag opens a real window on the
owner's screen. This job needs no window.

This shell has many aliases: do not type short bare words as commands. Use
`git apply` or `/usr/bin/patch` (never a bare `patch`), `/bin/cp`, `/bin/mv`,
`/bin/rm`, `/bin/mkdir`, `/bin/cat`; inside a repository search with
`git grep`. Do not write a loop that waits on an output file; run a long
command so that you can stop it and wait for it to end.

## Commits

On `finishsay1`, in this order: the merge commit ("Merge main into
finishsay1: Edit Sketch opens once, on a checked answer (gatefew1 stage 2,
N-452)"); a commit for a table in a source check, if one had to change, saying
what each new entry is; the changelog's commit. Nothing else. `git add` by
path, never `-A`. Nothing is pushed.

## Hand back (your last message is the report; also write it as `report.md` in your folder if the tool lets you)

First line: "Merged, nothing dropped" or "Stopped:" with the reason. Then:
the conflicts and how each was resolved, with the lines; every check of the
source that went red and what you did; the two name helpers; the three
counts of tests and the missing names (none, or which); the changelog's
lines as they now read; the runs as a table (command, exit, passed, failed,
ignored, seconds, each figure from the command's own output); what you did
not run; `git status --short` (empty) and `git log --oneline bf063ea3..finishsay1`.
Times from `date`.
