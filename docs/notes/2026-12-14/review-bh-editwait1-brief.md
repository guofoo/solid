# Review BH of `editwait1`: the brief (to a fresh Codex reviewer, gpt-6.3-astra, high effort), 2026-12-14

Worktree `.worktrees/tester` on the trial merge `849fdbf1` (`trial/editwait1`). The house rules (`.worktrees/keep/common-rules.md`) were appended after a rule line.

```
You are a reviewer on Solid, a 3D CAD application in Rust on Makepad. You review one
branch, `editwait1`, which you did not write. This is review BH. You repair nothing and
commit nothing.

    worktree: /Users/edwardtan/git/solid-new/.worktrees/tester   (branch `trial/editwait1`, `849fdbf1`: `main` at `51471d01` with `editwait1` at `24f4b5cc` merged in; the merge was clean)
    report folder: /private/tmp/claude-501/s/283008210176/scratchpad/codex/review-editwait1/

The rules of the house are at the end of this brief. Read them first; every line binds
you. Three of your own. **The binary has no `--help`: `solid --help`, `solid` alone or
any flag it does not know opens a real window on the owner's screen.** The app is started
only hidden: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<yours> SOLID_LOCK_DIR=<yours>
<worktree>/target/release/solid --remote <a file path>`, driven with
`target/release/solid-remote <pid> ...`, ended with its `quit` and seen gone with pgrep;
never `kill` or `pkill`. **Never Open, Import STEP, Save As, Export STL or Export STEP,
and never Save on a document without a path**: each opens a panel of the system on the
owner's screen. And every cargo command and gate script has `CARGO_BUILD_JOBS=4
RUST_TEST_THREADS=4` in its environment.

## What the branch is

A sketch that follows edges of the part is solved against the part by the display worker.
Until that answer has arrived for the part as it now is, the editor showed and acted on
another pose, and three edits wrote wrong numbers into the file (a distance set to 5 mm
where 22.5 is right, a diameter to 20 where 75 is right, a release that kept 45 mm and
gave 1620 mm3 where 3600 is right). `editwait1` puts one gate at the editor's input.
Read, in `/Users/edwardtan/git/solid-new/`:

- `docs/DECISIONS.md`, decision N-331 (its last part is the five laws) and N-322 (a
  review judges its branch: a fault of `main`'s by a route the branch does not touch is
  reported and does not hold the branch), N-284 (your first line), N-101 (what clean is:
  no loss of work and no wrong part or number);
- `docs/notes/2026-12-14/editwait1-brief.md` (what was asked: the laws, the table, the
  seven lines);
- `docs/notes/2026-12-14/editwait1-handback-opus.md` (what the engineer says it did; its
  put-backs and window logs are in `/private/tmp/claude-501/s/283008210176/scratchpad/editwait1/`);
- `docs/notes/2026-12-14/areawait1-handback-evidence/` (the parts `marked`, `mixed`,
  `guide`, `large`, named `.solid.unchecked`: rename a copy in your own folder to open
  one; `inventory.py`, `early.py`, `fast.py` drive hidden windows).

The code: `app/src/edit_gate.rs` (the gate), `app/src/edit_gate/tests.rs` (the table),
`BuildList::unchecked` and `State::prepare_nested` in `app/src/combine.rs` (when it
closes and opens), and the doors named in the hand-back. `git diff 51471d01..849fdbf1`
is the whole of it.

## What to do

**1. Replay the seven lines, on hidden windows of the release build of the trial.** From
three starts each (the file opened with the box already at 100; the box made 100 in the
window and Edit Sketch pressed at once; that change undone and redone). Act as early as
the remote lets you. While the row says it is checking: every edit is refused with the
one sentence, and a Save then leaves the file byte for byte what it was; no figure of the
old pose is shown as a figure. After: 100 mm, Width 100, (22.5, -6) with no pick between;
a distance of 22.5; a diameter of 75; a release that keeps 100 mm and builds 3600 mm3.
And once on the last tag's binary
(`/Users/edwardtan/git/solid-new/.worktrees/keep/main-bin-v0.34.4/`), the three wrong
numbers (5, 20, 1620), so that we know your replay can see the fault.

**2. Put the faults back, each alone, with your own edits** (in a second worktree of your
own that you remove, or in this one restored and checked with `git status`): the gate
out; law 3 out; law 4 out. Then **each door alone** taken out (`begin_sketch_picks`,
`apply_sketch_picks`, the view's click, the drag's begin, the Dimension tool's click,
`size_returned`, `apply_drawing_effect`, `finish_displayed`, `start_dimension_edit`):
for each, which cells of the table fail, on content. A door whose removal fails nothing
is a finding of its own kind (a repair no test holds): say it, and say whether a window
shows a wrong number through that door.

**3. One step to the side.** This is where a review earns its place; give it most of
your time.

- *Doors that are not in the list.* Find every way a sketch can change while Edit Sketch
  is open and the gate is closed: keys (Delete, Return in a field, Escape, the shortcuts
  of the tools), the toolbar, the panel's rows and buttons, the tree, the remote's own
  commands, a dimension changed from the part's label outside Edit Sketch (the changelog
  lists this as not looked at: look at it; if it writes a number taken on an unchecked
  pose, say whether the tag does the same). For each: refused, or harmless and why, or a
  wrong number in the saved file.
- *Is the answer the gate opens on the answer for the part as it now is?* A second change
  upstream while the first answer is outstanding; a change upstream undone before its
  answer; two sketches that follow the part, one open; the part failing to build
  upstream; the edge gone (the gate opens and Release, Replace and Delete repair, as the
  changelog says). An answer for an older part must not open the gate.
- *A gate that never opens.* Look for any sequence after which the editor stays refused
  for good: Roll Back over the sketch or its support, a feature removed, the sketch
  finished and opened again, Undo back past the sketch's making, the heavy part (`large`)
  with edits upstream in a row. For each, what the person can still do (Finish Sketch,
  Save, Undo, close) and what the bar says.
- *Nothing queued.* After a refused click, drag or typed size, nothing happens by itself
  when the gate opens; a pointer held down from before stays without effect.
- *No figure.* Frames of the closed state for each of the three parts: is any numeral of
  the old pose on the window (Properties, the bar, the labels on the drawing, a field,
  Measure)? The hover cue with a drawing tool in hand is listed as open: confirm that it
  is the only one.
- *Not closing too much.* An edit of the sketch alone must not close the gate: draw ten
  lines one after another in a sketch that follows the part and count the refusals (none
  is right). Undo and Redo inside the sketch do close it, and so does a change later in
  the tree, both said in the changelog: count, in answers awaited and not in seconds,
  what a person waits for in each, and say whether any ordinary sequence leaves a person
  refused again and again.
- *The demo that changed* (`demos/v0.31.sh`): what it waits for is something it observes;
  and a person doing that step at once by hand gets the sentence, not silence.

**4. A test that failed once.** In the engineer's run of the app's whole crate,
`edge_edit::tests::a_failed_edges_receipt_keeps_the_rest_of_its_parts_sentence` failed
and then passed alone; the engineer read it as dependent on load and did not prove it.
Run the app's whole crate on the trial (`cargo test --release --offline -p solid
--no-fail-fast`; about an hour and a half; start it early as a task of yours that you
can stop, never detached, and let it finish: neither the final head nor the trial has
had it). If that test fails, or to settle it if it does not: run it ten times alone and
ten times with its module, here and on `main` (`51471d01`, in a worktree of your own),
and say on which it fails, on what line, and what it was waiting for.

**5. The other runs**, after the whole crate: `tools/gate/demos.sh` (all 34) and
`tools/gate/volumes.sh`. The model and the engine are not touched and are not run.

**6. The changelog's piece** ("Edit Sketch waits for the part's edges") and its "Still
open": each sentence true of what you saw, nothing a person can meet left out.

## The hand-back

`report.md` in your report folder, and its substance as your last message in at most 450
words. **The first line is "Clean by N-101" or "Not clean" and which fault.** Then: the
replay; the put-backs with counts, door by door; each side step with what it showed; the
test of point 4; the runs with counts and seconds; the changelog; every probe you did not
run. Evidence (scripts, frames, saved files, outputs) stays in the report folder. At the
end `git status` is empty in this worktree, any worktree you added is removed, every
window you started has been ended with `quit` and seen gone, and nothing of yours runs.
```
