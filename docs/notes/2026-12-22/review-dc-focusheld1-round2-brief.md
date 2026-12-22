# Review DC: `focusheld1` round 2, an open list and a refused field keep the keys from the part (brief, 2026-12-22, decision N-659)

You are a reviewer on a Rust CAD application (`solid`, on Makepad). You wrote none of this
code and you start without its author's context. You change nothing on the branch: what you
take out to see a test fail you put back, and the tree is clean when you end.

## What is reviewed

Your worktree is the trial `7378f9ab`: `main` with the branch `focusheld1` at `5af3020c`.
Round 2 is the four commits `5d213415`, `ad240c48`, `d9ac32eb` and `5af3020c` on round 1's
head `d7f0fcaa` (`git diff d7f0fcaa 5af3020c`: 26 files, all under `app/` but the changelog).

The branch's promise: a key a person types never reaches the part while a field is asking
for it or a list is open. A key that reaches the part can delete a body.

Three notes are in `notes/` of your folder. Read them in this order:

1. `review-cx-focusheld1-report.md` and `review-cx-focusheld1-windows.md`: round 1 read in a
   hundred hidden windows, not clean on five findings.
2. `focusheld1-round2-message.md`: what was asked of round 2, as four laws A to D and a list
   of test harnesses.
3. `focusheld1-round2-report-opus.md`: what the engineer says it did. Read it last and
   believe none of it until you have seen it.

The first reviewer's scripts and saved parts are in the folder `review-cx` named above your
brief (to read and copy from). The engineer's logs are in the folder `focusheld1`.

## What to do, in this order

1. **The five findings, replayed.** In hidden windows on the trial, by the first reviewer's
   own steps. Each must be gone. The engineer reproduced the Sketch Row's Direction case
   only in part (its click did not pick Circle 1): do it with the circle picked.
2. **Each law by its take-out,** alone, red on a named test, restored, green:
   A (the check on an open list in `dispatch_window_event`, `app/src/main.rs`),
   B (`end_list_turn` and `close_list_of_ended_command`, `app/src/tree_menu.rs`),
   C (`LIST_BUTTONS` cut back to the Mirror's button),
   D (the give-back in `answer_fields` and its one-field rule, `app/src/panel_text.rs`),
   and the frame in the savehand harness's `Case::start`. The take-out of both savehand
   frames waits fifteen minutes for its red: do it last.
3. **One step to the side of each law.**
   - A. Cmd+S passes while a list is open and the keys are the view's. List every command
     that `shortcut(key, modifiers, true)` (`app/src/commands.rs:8`) answers and try each
     with a list open: does one change the part or lose work? Do not press Cmd+O: it opens
     the system's dialog on the owner's screen; read its path instead. Then with the keys on
     the object tree and a list open: arrows, Backspace, Return. No test drives that.
   - B. A list after Escape in its field, after a click on another field, after a click on
     the view, after a selection made in the tree, after Undo by the toolbar's button, and
     two lists opened in turn. No list is open afterwards, and no key reaches the part
     before it has closed.
   - C. The test finds the ▾ buttons by the glyph in `layout.rs`. Find every place that
     opens a list (the callers that show the tree menu) and show that each is held by a row;
     a button that opens a list without the glyph would be missed.
   - D. A refusal in a property panel's number field ("abc"), a Size refused in a sketch, a
     count refused in a pattern, the copy's name: after each, where the keys are, and that
     Backspace and Delete edit the field and not the part. The engineer ran no property
     panel refusal in a window.
   - **A guard whose expectation the round changed.** `law_u_g_a_refused_entry`
     (`app/src/refresh/tests/field_numbers/intent/operations/visits/unheld.rs:622`) went
     from `if kept ||` to `if !kept ||`. Read what law U (g) was for (`notes/DECISIONS.md`,
     search "law U") and say whether the new expectation is law D, or whether something
     that (g) held is no longer held by any test.
   - **The harness helper.** `tests::frame_for_asked_field` (`app/src/tests.rs:49`) draws
     the asked widget and takes the platform's turn so that a test can settle. A helper
     like that can hide a fault of the product. Is there a path in the real window on which
     a field asks for the keys and no frame comes (a panel hidden, a panel scrolled away, a
     window too short)? Try it in a window and say where a typed Backspace goes.
4. **Nothing swallowed, nothing lost.** The first reviewer's twelve known rows again. Every
   deletion you make comes back with Cmd+Z.
5. **The words.** The `focusheld1` entry of the changelog on the trial, sentence by sentence
   against the build. Quote any that is false.
6. **Two tests a whole run of round 1 found red** on another machine:
   `dimension_edit::tests::a_queued_whole_field_replacement_follows_the_pick_and_uses_the_new_field_width`
   and
   `visit::tests::menus::every_row_and_face_menu_command_runs_on_its_menu_target_after_leaving_each_tool`.
   Run both by name on the trial: green or not, and in how many seconds.

## Runs

Each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one cargo command at a
time, in the foreground of your run. Before any run of the app's tests, the count:

```sh
n=$(ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'); if [ "$n" -le 1 ]; then <run>; else echo "refused: $n runs"; fi
```

A refusal is waited out; it is not worked around. Do not end your turn while a run or a
timer of yours is still going.

- `tests::focus_held::` and `field_choices::`, whole.
- All 25 filters of `notes/app-source-guards.txt`, with the count of each.
- Not owed: the app's whole crate, the model's, the engine's, the demos. They run on
  another machine.

The other rules are in `notes/common-rules.md`. In this shell `patch` is an alias that
fetches from the network: use `git apply` or `/usr/bin/patch`.

## Windows

Only hidden: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, and a private `SOLID_DATA_DIR`
and `SOLID_LOCK_DIR` for each. The `solid` binary has no `--help`: `solid --help`, `solid`
alone or any unknown flag opens a real window on the owner's screen. End each window with
the remote client's `quit`, never with `kill` or `pkill` in any form, and never run one
under `timeout`. Never press Open, Import STEP, Save As, Export STL or Export STEP, and
never Save a document that has no path.

## The report

`report.md` in your folder, and the same text as your last message. Its first line is
`Clean` or `Not clean`. It is clean when no key reached the part with a list open or a
field asking, nothing was swallowed and no work was lost. Then: your findings first, each
with the steps that show it; items 1 to 6 with what you saw; every take-out with its panic
line; the windows with what each showed; every run with its start from `date`, exit, counts
and seconds; every probe you did not run; `git status --short`; and that nothing of yours
is still running.
