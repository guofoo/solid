# fieldundo1, round 5: the cells you listed as owed (message to the field-undo engineer), 2026-12-19 (decisions N-515, N-583)

Round 4 (`cb2f7644`) stands: its trial ran green on a node, and its
second read waits on this round. You wrote in your report that three
kinds of exit have no cell and that taking their answers out turns no
test red. A repair is done when its test fails with the repair out
(N-103), so those cells are owed before the branch is read again. This
round is tests only, unless a cell shows a fault.

Your worktree is as you left it:
`/Users/edwardtan/git/solid-new/.worktrees/new/runE`, branch
`fieldundo1` at `cb2f7644`, clean. Do not merge `main` in: the batch's
integration does that.

## 1. The cells

In the generated table of refusals (the 25 cells made from the forms by
their refusing exits, sent with the press's own change of focus), a
cell for each of these, made from the same lists so that a new exit of
the kind gets a cell without anyone remembering:

- **the edit gate's `Refused` answer** (it needs an unchecked sketch),
  on Row and Ring and on the sketch size;
- **`Closed`** in `close_save_choices` and in `cancel_sketch_pattern`;
- **the sketch size refused through `apply_sketch_picks` and through
  `sketch_command`** (a Fillet or a Copy with a size that makes
  nothing). The table's only sketch-size cell today is Return with
  "Q" through `size_returned`.

Each asserts law U as its neighbours do. After a refusal the draft is
the same visit and keeps its history: Cmd+Z in the field brings back
the entry before the refused text and nothing older than the visit
(U (e)). After `Closed` the text is forgotten and the history broken:
Undo reaches nothing typed before.

## 2. The take-outs

Each of those answers taken out, alone, turns its cell red: the panic
lines in the hand-back. If one stays green with its cell in place, say
so and why.

## 3. If a cell is red on the head

Nobody has yet said whether the behaviour at these exits is right. If
a cell fails on `cb2f7644` as it stands, report it with what a person
would see (the field's text before and after Cmd+Z, word for word, in
a hidden window). Repair it only if the repair is at the one door
(`answer_fields`) and a few lines; otherwise stop there and report.

## Runs and rules

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one run at
a time: the three runs of your round 4 table again, and the seven
guards
(`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`).
Not asked: the app's whole crate, the demos (the batch runs both).

The machine was overloaded today: one run of yours at a time, nothing
in the background beside it but a hidden window you are driving. The
app is started only hidden (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a
file path, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`) and ended
with the remote client's `quit`; never `kill` or `pkill` in any form;
never a window script under `timeout`. The `solid` binary has no
`--help`: `solid --help`, `solid` alone or an unknown flag opens a real
window on the owner's screen. Never Open, Import STEP, Save As, Export
STL or Export STEP on a window; never Save a document without a path.
`patch` in this shell fetches from the network: `git apply` or
`/usr/bin/patch`. Nothing is pushed.

## Hand back

Your last message is the report and its only copy: the cells by name
and how the lists make them; the take-outs with panic lines; anything
red on the head; `git diff --stat cb2f7644 HEAD`; the runs with exit,
passed, failed, ignored and seconds; times from `date`; what you did
not run.
