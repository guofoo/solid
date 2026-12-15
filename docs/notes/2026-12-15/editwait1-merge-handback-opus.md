# editwait1: the merge preparation (N-373), hand-back of the Opus engineer, 2026-12-15, 13:01

Kept as it came. The architect merged the branch into `main` at 13:03 (`6e8eefe3`);
`main`'s code then equals `fc58dc42`, the head these runs were made at.

---

## editwait1: merge preparation, hand-back sent again (Opus engineer)

**The branch is merged with main and every run you asked for passed at the head below.** Nothing failed and no test was changed to pass. When your re-send request arrived the app's whole crate was still running (about 60% done). I let that run, then the demos and volumes, finish before replying, and started no new run.

**Head:** `fc58dc42` on `trial/editwait1-port`, in `/Users/edwardtan/git/solid-new/.worktrees/new/trialC`.

**Commits since 84242704:**
- `aea4e438`: the merge, "Merge branch 'main' into trial/editwait1-port". Its parents are 84242704 and main's 12b62585.
- `fc58dc42`: the changelog lines and the corrected guard notes. Comments, table text and changelog only.

Per N-373, none of the fourth read's three findings was repaired, and the gate's code is unchanged.

### The merge of main
- **Conflicts:** `git merge main` (with `--no-edit`) ran without a textual conflict. No file needed a resolution by hand.
- **Where barfit4 meets this branch:** main changed 20 files under `app/`. None of them adds a caller of `commit_fields`, `start_field_edit`, `enter_field`, `finish_displayed` or `hold_field_exits`. A grep of the diff confirms it, and both guards pass with their tables unchanged.
- **The status bar:** barfit4's changes to it (`end_sketch_answer`, `publish_answer`, the readout in `refresh.rs` and `main.rs`) don't change what a refusal writes. The gate's tables and the doors rows still pass on the merged tree, and so do barfit4's bar tables.
- **Tests:** nothing on either side was dropped, weakened or edited by the merge.

### Changelog lines added (CHANGELOG.md, v0.34.6, editwait1's piece)
Before this, the piece's list was headed only "**Still open**". I renamed it so the heading you named sits under v0.34.6; the older heading of that name is in v0.34.5. The one existing bullet (every Undo and Redo makes the sketch wait) and the rest of the list are unchanged, and no line of main's is changed (`git diff main -- CHANGELOG.md` removes nothing). Verbatim:

> This way of waiting, which refuses input while the check runs, is being replaced: the next
> design opens the sketch for editing only once the check has answered (decision N-373). Until
> then the gaps below stay as they are.
>
> **Still open in Edit Sketch while the part's edges are being checked**
>
> - A click or a key that is refused during the check can change which later click counts as
>   a double click. With Dimension in hand, a dimension's Value box can open on a single click
>   after the check, or need one click more than usual. Nothing is written until you type into
>   the box you see, so look at whether a Value box is open before you type.
> - Text put into a field by an accessibility "set value" (or the remote control's `ui type`)
>   just after Undo, while Undo still has the focus, can be replaced by the old value when the
>   check answers. Typing at the keyboard keeps it; read the field back before you press Return.

The first bullet covers findings 1 and 2 (a refused click, a refused key); the second covers finding 3.

### Corrections to the guard's notes (no behaviour changed)
- **`app/src/tests/sources.rs` line 245, `enter_save_field`:** it now says "`dispatch_command`'s Save (a key, a menu, the button) asks `refuse_field_in_hand` before `save_in_hand`, its one caller". The Save branch is in `dispatch_command` (`commands.rs` 147–238), not `execute_command`.
- **`app/src/tests/sources.rs` line 246, `choose_field_value`:** the false claim is replaced. It now says `open_field_choice` asks `commit_fields` about a draft already typed before the choices open. A sketch's Measure as (`AxisMeasure`) and Measure to (`RoundMeasure`) do have choices. The choice made is a new Return, which `finish_displayed`'s own check (N-323) holds while the edges are checked, writing nothing and saying the check.
- **`app/src/edit_gate/tests/doors.rs` line 87:** the comment on `Door::Save` names `dispatch_command` instead of `execute_command`.

### Runs at fc58dc42
Each ran in sequence with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline. Logs are in `/private/tmp/claude-501/s/283008210176/scratchpad/editwait3/merge/`.

| run | command | passed / failed / ignored | seconds | green |
|---|---|---|---|---|
| build | `cargo build --release --offline -p solid -p solid-remote-client` | ok | 1 | yes |
| gate and sources | `cargo test --release --offline -p solid --bin solid -- edit_gate:: tests::sources::` | 31 / 0 / 0 | 1161 | yes |
| bar tables | `… -- bar_answers:: bar_fit:: bar_history:: finish::reach_table::` | 32 / 0 / 0 | 283 | yes |
| sizes | `… -- fields::tests::size dimension_edit::` | 23 / 0 / 0 | 112 | yes |
| view's crate | `cargo test --release --offline -p solid-viewport` | 140 / 0 / 0 (doc-tests 0) | 2 | yes |
| source guards | `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 36 / 0 / 0 (the integration binaries matched nothing) | 124 | yes |
| app's whole crate | `cargo test --release --offline -p solid --no-fail-fast` | 1396 / 0 / 2; integration binaries 0/0/1, 2/0/1, 5/0/0 | 11514 | yes |
| demos | `tools/gate/demos.sh` | last line: `demos: 34 passed, 0 did not` | 723 | yes |
| volumes | `tools/gate/volumes.sh` | `volumes: 39 bodies compared, 0 not compared, all as recorded`; its last line: `volumes: 245.1 s of CPU (user and system, the whole test process)` | 74 | yes |

In the gate run the doors table had 16 rows and 0 faults, and the gate's table had 258 cells and 0 faults. The sizes run included the new 60-cell table, with 0 faults.

**Not run:** no hidden windows, which the message said this merge doesn't need.

**State:** the tree is clean (`git status --short` is empty) and nothing of mine is running. The `solid` and `demos.sh` processes still on the machine belong to the trialA and port1 worktrees.
