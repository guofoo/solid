# Split `app/src/main.rs` (decision N-079)

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the Makepad
framework. Read /Users/edwardtan/git/solid-new/AGENTS.md and
/Users/edwardtan/git/solid-new/docs/ARCHITECTURE.md first.

## Why

`app/src/main.rs` is 5,523 lines. Eight branches were merged today and every merge round with
a conflict of substance was in this file; the architect's grade lost points for it ("no file
is too tangled to change"). Right now no branch is open, which is the only time a file like
this can be split without costing every other engineer a merge. That window is about two
hours: fixes from a review and a by-hand session start when you hand back, on top of your
split.

## What the file holds today

| Lines | What |
| --- | --- |
| 1 to 66 | the module list, `app_main!` |
| 67 to 471 | the `script_mod!` layout |
| 472 to 1040 | small types (`BuiltBody`, `DragStart`, `Asked`, `Discard`, `Closing`, `Interaction`, `Command`, `FileResult`, `Elsewhere`, `PendingFile`, `FileOperation`) and `State` with its `impl` and `Default` |
| 1041 to 1113 | the `App` struct |
| 1114 to 1476 | `Field`, `FieldExit`, `EditStatus` |
| 1477 to 3080 | `impl App`, about sixty functions |
| 3081 to 3605 | `impl MatchEvent for App`; `handle_actions` alone is about 475 lines |
| 3606 to 3773 | `impl AppMain for App` |
| 3774 to 5523 | tests |

## The map to split it to

This is the interface; keep to it unless the code shows it to be wrong, and then say where
and why.

- `main.rs`: the module list, `app_main!`, the `App` struct, `impl AppMain` and
  `impl MatchEvent`, each handler a short dispatch to a function that lives elsewhere.
  Under 500 lines, and no test in it.
- `layout.rs`: the `script_mod!` layout. `object_list.rs` and `tree_menu.rs` already have
  script modules of their own: do it as they do, registered from `script_mod`.
- `state.rs`: `State`, its `impl` and `Default`, and the small types listed above.
- `fields.rs`: `Field`, `FieldExit`, `EditStatus`.
- `App`'s functions, each file with an `impl App` block of its own, by what they serve:
  - `refresh.rs`, what the window shows: `status`, `hole_status_ready`, `build_status`,
    `show_status`, `document_changed`, `refresh_document`, `show_scene`,
    `refresh_scene_selection`, `show_field`, `refresh_pick_labels`, `refresh_part_ready`,
    `refresh_panels`, `refresh_selection_panels`, `refresh_face_placement`, `refresh_title`,
    `refresh_measure`.
  - `replies.rs`, what comes back from the worker: `commit_reply_field`, `ready_for_reply`,
    `apply_feature_reply`, `finish_hole_notice`, `stale_feature_reply`, `take_built`.
  - `picks.rs`, edits and picks: `add`, `undo`, `redo`, `set_tool`, `pick_tree_row`,
    `pick_row`, `pick`, `pick_item`, `drag_move`, `drag_rotate`, `drag_end`.
  - `file_commands.rs`, files: `allow_close`, `new_document`, `ask_open`, `ask_save`,
    `ask_export`, `show_export_dialog_when_ready`, `export_to`, `save`, `save_to`,
    `open_from`, `read_document`, `answer_open_elsewhere`, `start_file`,
    `note_missing_lease`, `acknowledge_file_save`, `finish_file`, `apply_file_result`, and
    what `handle_shutdown` does.
  - `commands.rs`: `commit_fields`, `input_interaction`, `command`, `execute_command`.
  - `actions.rs`: the body of `handle_actions`.
- Tests move with the code they test: a test of file handling beside `file_commands.rs`
  (as `file_commands/tests.rs` or a `tests` module, the way the other modules of `app/src`
  do it), and so on. A test that crosses several areas goes to `app/src/tests/`.

If one of the names above is already taken in `app/src`, choose the nearest free one and say
so.

## Two steps, in this order, in separate commits

**Step 1: moves only.** Every item goes to its new file unchanged: the same code, the same
order inside a function, the same words on the window. The only edits are `mod` and `use`
lines and visibility (`pub(crate)` or `pub(super)` where a move needs it; nothing becomes
`pub` outside the crate). One commit per file created, each of which builds and passes
`cargo test --release --offline -p solid`. This step is the task: it must be finished.

**Step 2: the three longest functions, along the seams they already have.**
`handle_actions` (475 lines), `execute_command` (230) and `take_built` (230) are each a
long run of cases. Break each into named functions, one per group of cases that belong
together (file actions, panel fields, tree and menus, view actions and so on), called in the
order the cases stand in today, so that what happens for any one action is exactly what
happens now. One commit per function. Do this step only when step 1 is done and checked, and
stop it wherever a case reads or writes something set a few cases earlier in a way you
cannot keep exactly: leave that function whole and say which.

## What must not change

- Behaviour, in any way. No fix, no clean-up, no renamed function, no reworded text, no
  reordered case, even where you see something wrong: write it in the hand-back instead.
  (Two compiler warnings exist today, an unused `primary` in the viewport and a
  `recent_worker` field that is never read: leave them.)
- No test is deleted, weakened, ignored or rewritten; a test only moves. The count of tests
  that `cargo test --release --offline -p solid` runs is the same before and after: take it
  before you start and put both numbers in the hand-back.
- No file under `demos/`, `crates/`, `vendor/`, `tools/` or `docs/`, and not `CHANGELOG.md`,
  `README.md` or `AGENTS.md`.

## Where you work

- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/v016 , on branch `splitmain`, cut
  from `main`. Work only there. The main checkout and every other folder under
  /Users/edwardtan/git/solid-new/.worktrees/ belong to others: never write there.
  ../mp/makepad, ../mp/relax and ../solid are read-only (the Makepad checkout is where to
  look for how a script module is registered).
- Your scratch folder, the only other place you write:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/split

## Rules that are not negotiable

- Builds are offline: `CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`,
  `cargo test --release --offline ...`. No network, no installs, no new crates.
- The demo scripts start the app themselves, hidden and with private folders. If you start
  it by hand: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<scratch>/data SOLID_LOCK_DIR=<scratch>/locks ./target/release/solid --remote <file>`;
  stop it with `./target/release/solid-remote N quit` and confirm with pgrep that it has
  gone. Never use kill or pkill. Never press Open, Import STEP, Save As or an Export button
  on a window, and never Save a document that has no path.
- Commit on `splitmain` only, with plain `git commit` (no identity overrides). Never touch
  `main`, never push, never rewrite history.
- Before you hand back, on a release build of the branch: every `demos/*.sh` once (thirty of
  them: they are the proof that nothing changed) and
  `cargo test --release --offline --no-fail-fast`. Report honestly: a failure is a failure,
  a skipped check is skipped.

## What to hand back

Your final message, at most 300 words, leading with "Can this be merged: Yes" or "No" (and
if No, exactly what stands in the way). Then: the files as they are now with their line
counts; the count of tests before and after; which parts of step 2 you did and which
function you left whole and why; where the map above was wrong; what you saw that is wrong
or tangled and did not touch (shared state that several areas write, a function that still
does three things), most worth repairing first; the checks you ran with their results.
