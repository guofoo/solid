Merged, nothing dropped (one name on `main` is missing at the merged head. It is not a drop: `finishsay1` renamed that test itself, in e7dbeefc, before this merge. Details under "Tests").

finishsay1 merge (Opus engineer). Started Fri Dec 18 19:06:45 PST 2026, ended about 19:47 PST (times from `date`).
Worktree `/Users/edwardtan/git/solid-new/.worktrees/new/port1`, branch `finishsay1`. It was clean at `bf063ea3` before the merge.
I merged `main` at `7effdab5`, its head when I started (after `d17e3259`). Since then `main` has moved to `8e1ce532` (N-453, N-454). Those two commits change only `docs/notes/` and `docs/DECISIONS.md`, no code, so I did not merge them.
The tool refused the write of `report.md` (subagents may not write report files), so this message is the only copy of the report.

(Saved by the architect from the engineer's final message, 2026-12-18.)

## Conflicts (only the two the brief names; every other file merged on its own)

1. `app/src/refresh/tests/bar_answers.rs`, the helper `click`. Resolved as the brief says, with `finishsay1`'s visibility and `main`'s first line:
   ```rust
   pub(super) fn click(app: &mut App, cx: &mut Cx, id: ItemId, heading: bool, shift: bool, taps: u32) {
       if taps == 2 { click(app, cx, id, heading, shift, 1); }
   ```
2. `app/src/tests/sources.rs`. All three functions are kept whole, in this order:
   - `one_place_hands_events_to_the_widgets` (from `finishsay1`), closed with its own `}` and followed by a blank line;
   - `only_checked_entry_makes_an_editor` (from `main`, with its N-382 doc comment);
   - `every_reader_of_a_tap_count_is_known` (from `main`, with its N-403 doc comment and its table unchanged).
   The only text I removed was the conflict markers.

## Checks of the source

None went red. In the guards run on the merged tree:
- `tests::sources::every_reader_of_a_tap_count_is_known ... ok`. `main`'s table already matches the merged tree. `finishsay1`'s new test files (`bar_answers/hidden.rs`, `numbers.rs`, `support.rs`) contain none of the counted words, and `bar_answers/finish.rs` was already in `main`'s table.
- `tests::sources::only_checked_entry_makes_an_editor ... ok`
- `tests::sources::one_place_hands_events_to_the_widgets ... ok`

No table changed, so there is no table commit.

## The two name helpers

- `editor_entry::short_name(name, tail)` keeps the first 25 characters, then "…", then the last `tail` characters. It cuts only names longer than 26 + tail.
- `refresh::direction_name(name, room)` keeps the first `room - room*3/10` characters, then "…", then the last `room*3/10` characters. It cuts only names longer than room + 1.

At the one width they share for item names, 36 characters (`short_name(_, 10)` and `direction_name(_, 35)`), they give the same text for every name: both keep 25 + "…" + 10. A Python model of the two bodies agreed for all lengths from 1 to 79. Example: "Extrude-Boss-on-the-front-face-of-Plate-0123456789" (50 characters) becomes "Extrude-Boss-on-the-front…0123456789" from both.

At other widths they differ. At 47 characters, `direction_name(_, 46)` gives "Extrude-Boss-on-the-front-face-of…te-0123456789" (33 + 13). `short_name(_, 21)` gives "Extrude-Boss-on-the-front…e-of-Plate-0123456789" (25 + 21).

I kept both as they are.

## Tests (script `testnames.py` in the folder)

Functions under `#[test]` in `app/`, `crates/` and `tools/`, counted as (path, name):

| Tree | Tests |
| --- | --- |
| `main` | 2992 |
| `bf063ea3` | 2980 |
| merged head | 3023 |

On each tree, a raw count of `#[test]` gives one more than these figures. The extra hit is the string `"#[test]"` in `app/src/tests/seam.rs:36`, which is not a test.

- On `bf063ea3` but not on the merged head: none.
- On `main` but not on the merged head: one.
  - `app/src/fields/tests.rs` `a_measure_loses_only_the_solvers_noise_and_the_edit_field_shows_every_stored_digit`
  - `finishsay1` renamed it to `a_measure_loses_only_the_solvers_noise_and_the_edit_field_uses_six_places` in e7dbeefc ("Show six decimal places at most…", N-396), before this merge. Its asserts were changed to the six-place behaviour in the same commit. `main` has the old name only because it does not have that commit yet.
  - The renamed test is on the merged head at `app/src/fields/tests.rs:117` and passed in the `fields::` run.

Demos: 48 files under `demos/` on each of the three trees. None is missing on either side.

## The changelog (commit 289d4095), in the entry headed "Where to read the rest of the status"

- The heading now reads: `**Where to read the rest of the status** (decisions N-355, N-450)`
- The paragraph now reads: "… If you undo the typing in the field or erase what you added to get back to the original text, the stored value stays as it was, as long as you have not left the field in between. Backspace at the start and Delete at the end with nothing selected leave it alone too. Escape cancels the edit."
- Two items added at the end of its **Still open** list:
  - "A field’s own Undo (Cmd-Z in the field) used after you have left the field once brings back the rounded text the field showed before, and leaving the field again writes it. A Circular Pattern’s Angle of 359.9999996, changed to 11 and undone that way, is saved as 360 and the pattern closes: the reviewers’ part goes from 48000 to 72000 mm³. The bar says “(full circle)” when it happens."
  - "Messages about creating a feature shorten names to their first 14 and last 6 characters even when the whole name would fit, and the cut can fall inside an emoji."
- **I left out the sentence "Undo in the toolbar takes the change back."** The report (`review-bv-finishsay1-report.md`, section "Listed apart: `main` does the same", line 23) does not show the toolbar's Undo. What it shows is: "If Cmd+Z is pressed without clicking back into the field, it goes to the document's Undo ("Undo edit to Circular Pattern 1"). The file then keeps 359.9999996 on both builds." If you want a sentence there, that line supports "Cmd-Z pressed outside the field takes the change back."
- Quotes are typographic, as in the rest of this entry.

## Runs

All runs used `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, release. T means `cargo test --release --offline -p solid --`. Each figure comes from the command's own output; seconds are `time -p` real.

| Command | Exit | Passed | Failed | Ignored | Seconds |
| --- | --- | --- | --- | --- | --- |
| `cargo build --release --offline -p solid -p solid-remote-client` | 0 | – | – | – | 34.01 |
| T `tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 0 | 42 | 0 | 0 | 139.56 (tests 90.41) |
| T `bar_answers:: bar_fit:: bar_history:: finish::reach_table:: tests::toolbar_wrap::` | 0 | 61 | 0 | 0 | 1194.10 (tests 1193.52) |
| T `field_numbers:: fields::` | 0 | 63 | 0 | 0 | 938.91 (tests 937.77) |
| `cargo test --release --offline -p solid-viewport` | 0 | 142 | 0 | 0 | 8.00 |

- The build and the guards ran on the staged merge tree before the merge commit. That tree is identical to 5191ce72.
- The changelog commit came after the guards and part of the bar run. No test reads `CHANGELOG.md` (`git grep CHANGELOG -- app crates tools` is empty).
- The build's three warnings are the platform's `unexpected cfg makepad_os` from `app_main!`, not from the merge.
- Logs are in the folder: `build.txt`, `guards.txt`, `bar.txt`, `fields.txt`, `viewport.txt`, `testnames.txt`, `log-range.txt`.

## Not run

- `cargo test -p solid-model -p solid-engine`: no file under `crates/model` or `crates/engine` was changed by both sides. Files changed on both sides are 15 under `app/src/` plus `CHANGELOG.md`.
- `editor_entry::` and `edit_gate::`, the app's whole crate, the volumes and the demos: per the brief, these are for the node.
- The application was not started. Nothing of mine is still running.

## State

`git status --short`: empty.

`git log --oneline --first-parent bf063ea3..finishsay1`:
```
289d4095 Changelog for finishsay1: a field's undo stays only within one edit; two lines under Still open (the field's Undo after leaving it, the 14 + 6 cut in creation messages); N-450 in the heading
5191ce72 Merge main into finishsay1: Edit Sketch opens once, on a checked answer (gatefew1 stage 2, N-452)
```
The full `git log --oneline bf063ea3..finishsay1` has 104 lines, because it includes `main`'s commits up to 7effdab5. They are in `log-range.txt`.

Folder: `/private/tmp/claude-501/s/283008210176/scratchpad/opus/finishsay1-merge/`
