# The split of `app/src/main.rs` (N-079): hand-back of branch `splitmain` (2026-12-02, about 14:25)

By a Claude engineer (Opus). This is the architect's record of the engineer's report, which
was delivered as a message.

**Can this be merged: Yes.** Thirteen commits, `fbff0a7..f9bfe22`, changing only `app/src`.

## The files now (lines)

`main.rs` 334 (no tests; `handle_event`, 148 lines, stays there because the map gave it no
home), `layout.rs` 395, `state.rs` 573, `fields.rs` 316, `refresh.rs` 469, `replies.rs` 371,
`picks.rs` 164, `file_commands.rs` 407, `commands.rs` 414, `actions.rs` 518. Tests: state 247,
fields 62, refresh 19, replies 57, picks 124, file_commands 603, commands 308, actions 186,
`tests.rs` 73, `tests/window.rs` 92.

Tests: 611 listed before and after, with the same names (607 run, 4 ignored).

## Step 1: moves

Moves, with `mod`, `use` and visibility lines only. A line-by-line check against the old
`main.rs` finds only these differences: `self::script_mod` became `layout::script_mod`; two
`include_bytes!("../../samples/flange.solid")` paths gained one `../`; new `finish_at_shutdown`
and `apply_actions` hold the bodies of `handle_shutdown` and `handle_actions`; `pub(crate)` on
every moved item, field and method, and one-line `//!` docs.

## Step 2: the three longest functions

Done for all three, in the same order: `take_built` calls five helpers (the glue that reads
`changed` and `scene_changed` stays in it); `execute_command` dispatches to five group
functions, each ending in a new `unreachable!` arm; `apply_actions` calls five helpers (its
early returns stay in it).

## Where the map was wrong

The free functions had no place: `show_number` went to `fields`; `launch_path` and
`dialog_destination` to `file_commands`; the workers and `view_mesh` to `replies`; `title_of`
to `refresh`; `shortcut` to `commands`; `SWATCHES` to `actions`. `deep_history_opens…` must
stay in `tests::`, because it runs itself by that path.

## Wrong or tangled, not touched, most worth repairing first

1. Tests that run themselves with `--exact <path>` pass silently, with no test run, if they
   are moved or renamed.
2. `wait_for_file` has a deadline of twenty seconds by the clock, against N-078.
3. `App` has about 25 pending fields, written from every area.
4. `take_built` still threads flags through 150 lines.
5. `App` has a duplicated `#[rust]` attribute.

## Checks

Each commit built and passed `cargo test -p solid` with no new warnings. All thirty demo
scripts passed on the final release build (a run after step 1 passed 28, with v0.27 and v0.29
skipped). `cargo test --release --offline --no-fail-fast`: 1,561 passed, 0 failed.
