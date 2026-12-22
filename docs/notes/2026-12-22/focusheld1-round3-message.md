# `focusheld1` round 3: the message to the engineer (Opus, by a resume), 2026-12-22

focusheld1 round 3: review DC found round 2 not clean on two things; all five findings of review CX are gone.

It is now 2026-12-22. The reviewer's report is `docs/notes/2026-12-22/review-dc-focusheld1-report.md` on `main` (`git -C /Users/edwardtan/git/solid-new show main:docs/notes/2026-12-22/review-dc-focusheld1-report.md`). Its folder with every window's log and its scripts, to read and copy from: `/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dc/`. Your worktree is as you left it: `/Users/edwardtan/git/solid-new/.worktrees/new/trialB`, branch `focusheld1`, head `5af3020c`, clean.

## What held

- The five findings of review CX, each replayed in hidden windows: gone.
- Eight take-outs red, each alone, on the test named for it.
- Every place in `app/src/` that opens a list is in your two lists and held by `lists.rs`.
- The twelve known rows in 36 windows: no stray key reached the part. Nothing is swallowed that should act.
- `tests::focus_held::` 13, `field_choices::` 7, the 25 guard filters 138: none failed.

## The findings, and what is ruled

**1. An existing test is red.** `visit::tests::menus::every_row_and_face_menu_command_runs_on_its_menu_target_after_leaving_each_tool`: 78 failures in 2,997 cells (`app/src/visit/tests/menus.rs:54`), in two groups.

- 60 cells, `Rename` then `Delete`, from all 20 states. `visit::tests::key()` now draws the frame the asked field waits for, so `name` has the keys with its text selected and `Delete` empties the field. That is the branch's law. The test's `agree` compares the field's text with the item's name and knows nothing of a draft.
- 18 cells, Revolve and Revolve Cut with the axis list open, a view command from the right-click menu on empty space, then `Delete`. In the window the space menu takes the list's place, the view command leaves no list open, and `Delete` says "Select something to delete. Revolve cancelled", as on `main`. The test's expected path runs the view command without the menu, keeps the axis list open, and law A swallows the `Delete`.

Ruled:

- **The test moves by reason and holds what it held**: every command of a row's or a face's menu runs on its menu's target after each tool is left. Say for each group what a cell asserted before and what it asserts now. No cell is dropped.
- For the 18: the expected path does what the window does. Then say whether a person can still give Revolve its axis once the space menu has taken the list's place. If not, report it and leave it.
- **A helper you change, you run.** Round 2 changed `visit::tests::key()` and ran `savehand` alone. Every test that calls a helper you touch is run: here `visit::tests::`, whole.

**2. Law D stops at the form fields.** In the Properties panel and the section bar a refused entry still sends the keys to the view, and the next Backspace or Delete removes the body or the feature (Cmd+Z brings it back). Four windows:

| Field | Typed, then Return | Then |
|---|---|---|
| Box 1's Width (`param0`) | "abc"; "-5" | Backspace, Delete: "Deleted Part 1 (Box 1)" |
| The Width label's `driving_value` | "abc" | Backspace: "Deleted Part 1 (Box 1)", with the row still open |
| Circular Pattern's Count (`param5`) | "1" | Backspace: "Removed Circular Pattern 1" |
| The section's Offset (`section_offset`) | "abc" | Backspace: "Deleted Part 1 (Box 1)" |

The reviewer's cause: `commit_fields` (`app/src/commands.rs:116`) and `section_actions` (`app/src/inspect_view.rs:362`) give the view the keys on Return before the text is read and refused, and neither goes through `answer_fields(..., Answer::Refused)`.

Ruled:

- **The class is every text field of the window that can refuse what is typed.** List them from the layout, not from the reviewer's four. A field that cannot refuse is in the list with why.
- **On a refusal by Return or by the field's own button the field keeps the keys.** What the field shows after the refusal stays as it is today; where it goes back to the old value, that text is selected whole, so the next typing replaces it.
- A refusal on the way out by Tab or by a click elsewhere takes the keys where the person sent them. Say what happens there for each kind of field, and that no key reaches the part by it.
- **The table that holds it** is generated from that list: every field, every way it refuses, by Return and by its button; the keys stay on the field; Backspace and Delete after it change the field and not the document. Red on `5af3020c`: the count of rows red and one panic line. The reviewer's four windows are rows, and are replayed in hidden windows.
- Add the rows the reviewer found missing: a field left on purpose after a refusal (a click on the view, a click on another field) and entered again.

**3. One more, first to be placed.** With a choice list open (`section_plane`), a click on another field (`section_offset`) only closes the list: no widget has the keys, and a Backspace then removes Box 1 (the reviewer's `p3b_click_other_field`). The person clicked a field to type in it.

- Say whose this is. If the app can give the field under that click the keys, do it, and hold it by rows in the lists' table. If it is the platform's click-away, report it with what it would take, and leave it: the platform is read-only.

## The changelog

Draft it; I word it at the merge. "A field that refuses what you typed keeps the keys" must be true of every field or say which. The toolbar's Tab stops go into the still-open list, as round 2's message said.

## First, the merge with `main`

`git merge main`: a merge commit, no rebase. `main` moved at 03:23 today (rounds 1 and 2 of `shelldrop1`, round 3 of `shellwalls1`). No conflict is expected. Say which files merged by themselves on both sides and what you checked. Round 3 is built on the merged head.

## Runs

Each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one cargo command at a time. The count before any run of the app's tests, read in a call of its own:

```sh
ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'
```

Start a run of the app's tests only on a count of 0 or 1; a refusal is waited out.

- Owed: `visit::tests::` whole; `tests::focus_held::`; `field_choices::`; `refresh::tests::field_numbers::`; `dimension_edit::`; `edit_gate::`; all 25 filters of `docs/notes/2026-12-20/app-source-guards.txt`; every module whose helper or product code you touch.
- Each take-out alone: red, restored, green. Round 2's eight once more on the new head.
- Windows only hidden: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of your own; stopped with the remote client's `quit`, never with a signal. `solid --help`, `solid` alone and any unknown flag open a window on the owner's screen: never run them. Never press Open, Import STEP, Save As, Export STL or Export STEP.
- Not owed: the app's whole crate, the engine's and the model's crates and the demos. They run on another machine.

This is the third round on this class. If its review is not clean, the next round goes to a fresh engineer, briefed from that report.

## The hand-back

Your last message, as before. First anything you found yourself. Then: how you resolved the merge; finding 1's two groups, cell by cell kind, before and after; the list of text fields with what each does on a refusal; the table's rows with the count red on `5af3020c`; item 3 and whose it is; the changelog's draft; each take-out with its panic line; every run with its start from `date`, exit, counts and seconds; what you did not run; `git log --oneline 5af3020c..HEAD`; `git status --short`; and that nothing of yours is still running.
