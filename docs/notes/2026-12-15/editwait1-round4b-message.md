# editwait1, round 4 finished: the merge with `main`, and the takers of a field's text you did not probe (message to the same Opus engineer), 2026-12-15

Round 4 is taken: decision N-366, the last row of
`/Users/edwardtan/git/solid-new/docs/DECISIONS.md` (main checkout). Two things before the
fourth read, both yours because both have substance.

## 1. The merge with `main` is in progress in your worktree

    /Users/edwardtan/git/solid-new/.worktrees/new/trialC     branch `trial/editwait1-port`

I ran `git merge --no-ff --no-commit main` there. **It is not committed: do not abort
it.** One conflict, `CHANGELOG.md`, is resolved and staged (main's piece first, then
yours, both under "v0.34.6 (in work, untagged)"; a copy is at
`/private/tmp/claude-501/s/283008210176/scratchpad/editwait3/round4/CHANGELOG.merged-by-architect.md`).
Everything else merged without a conflict and is staged. If the merge is ever lost, make
it again with the same command and take the changelog from that copy.

**The other side.** Since your trial was cut, `main` took `rectsize1` (decisions N-352,
N-358, N-361, N-362; changelog piece "Typing a size in a sketch keeps its constraints").
A typed Width, Height, Diameter, U, V or Corners in a sketch's Properties now either
reaches the value with every constraint and dimension kept, or changes nothing and the
bar says the value it stays at and what holds it. It changes `app/src/fields.rs` (a new
`stays`), `app/src/features.rs`, `app/src/dimension_edit.rs`, `app/src/sketch_ui.rs`, the
model's `crates/model/src/document/sketch.rs`, `sketch/fields.rs` (new), `sketch/loops.rs`,
and adds a grid of 216 cells, `app/src/fields/tests/size.rs` with `size/documents.rs`,
whose exits go through `commit_fields(cx, Some(&actions))`.

**What does not hold together yet:**
- `rectsize1`'s tests assert on the yes or no that `commit_fields` gave before your
  verdict: `app/src/fields/tests/size.rs` at lines 226, 659 and 680, and
  `app/src/dimension_edit.rs` at line 373. The merged tests do not compile.
- Your guard's table does not know those callers.
- **The meaning, which is the substance:** a refusal of `rectsize1`'s kind (the value
  cannot be reached; the field shows its value again and the bar says why) is, as I read
  it, `Taken`: the exit was applied, and the input that brought it goes on. `Refused`
  stays the gate's alone. Confirm that from the code, or tell me where it is otherwise;
  do not change `rectsize1`'s behaviour to make it so.
- **The two together:** during the check, a typed Width, Height, U, V, Diameter and
  Corners on a rectangle that has constraints (that grid's kind of document) is refused
  by the gate first, its text and focus kept; after the answer it does what `main` does.
  Say whether your sweep's field rows reach these fields on such a document, and add the
  rows if they do not.

Finish it and commit the merge as one merge commit.

## 2. One door, by the guard: every place that applies a field's exit

Your hand-back names two takers of a field's text you did not probe:
`commit_reply_field` (`app/src/replies.rs`), which makes a `FieldExit::Blur` from a
field's text and applies it without asking `commit_fields`, and `apply_deferred_field`
(`app/src/deferred_input.rs`). Closure A (N-360) says a typed field has one door. A guard
over the callers of `commit_fields` cannot see a second door, and if the fourth read
finds a route through one, N-360's trigger falls: no fifth round, the gate is cut to what
holds. So, before that read:

- **Widen the guard to every place that applies a field's exit**: the callers of
  `finish_displayed` and of `start_field_edit` (and any other applier you find:
  `save_hand.rs`, `field_choices.rs`, `inspect_view.rs`, `panel_text.rs`,
  `extrusion_ends/pick.rs` make or read exits too). Each is in the table as one of: the
  door itself; reached only behind the door (say which caller); or its own route, with
  what it does while the check runs. An applier not in the table fails the guard.
- **Each "own route" is a row of the doors table, red first if it is red:** with the 14
  typed and the check running, Save (and Save with a tool in hand), a file dialog's
  answer where one can arrive, a feature's reply that arrives, a held field exit replayed
  by `apply_deferred_field`. The row asserts what the others assert: nothing written,
  the typed text and its focus kept, the bar's sentence, and after the answer the same
  file as the waited control.
- A route that loses the text or writes is closed by asking the door's verdict first,
  not by a new door. If closing one would take more than this short round, stop and say
  so, with the route's steps: that is then a finding for a ruling, not for a patch.

## Runs

Each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, as tasks you can stop, at
your final head: the build; `edit_gate::` and `tests::sources::`; the size grid
(`fields::tests::size`) and `dimension_edit::`; `sketch_tools:: savehand dimensions::
file_commands::`; the viewport's crate; the guards that read the sources. **Not the app's
whole crate again:** the fourth read runs it once on this merged trial (N-342). No
hidden windows unless a new row needs one to be believed.

## Hand back

Short: the head and commits (the merge commit named); what a `rectsize1` refusal answers
and why; the guard's widened table as it stands; each new row, red or green before, and
what closed it; each run's command, passed, failed, ignored, seconds; what you did not
run; the tree clean and nothing of yours running. The rules of your first brief hold
(`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`, which has one new
rule at its end: read a field's value whole with `json=1`, never from the compact tree).
