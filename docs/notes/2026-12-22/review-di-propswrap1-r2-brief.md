# Review DI: `propswrap1` round 2 (`079fd486`), Properties' long figures whole and nothing moving at a settle. The brief, 2026-12-22

You review a branch you did not write: read it, run it, try to break it. You change nothing that stays.

## What it is

`propswrap1` makes every figure and note of the Properties panel show whole: a long volume, a long refusal, a long name were cut off at the panel's edge or hidden in a scrolling slot of two rows. Round 1 did that and was reviewed (review DB): every long figure was whole, and one regression: the fields under the readouts moved when a body settled from its preview. Round 2 answers that with four laws:

1. Where a text fits its slot on `main`, the panel is `main`'s to the pixel.
2. A slot grows only when its text does not fit, and by whole rows.
3. A settle moves nothing for a body whose texts fit.
4. For a body whose figures do not fit, a slot does not shrink while the same item stays selected: a settle can only grow the panel, once, and never makes it jump up.

- The rulings: decisions N-659 and N-662 (`notes/DECISIONS.md`). The message the engineer built from: `notes/propswrap1-round2-message.md`.
- The engineer's report (agy): `notes/propswrap1-round2-report-agy.md`. Its folder with logs, pictures and scripts is given to you to read and copy from.
- Round 1's review: `notes/review-db-propswrap1-report.md`. That reviewer's folder, with its window scripts, is given to you to read and copy from.

## The two trees, and what nobody has done yet

- Your worktree is the trial, `7bf4cfbd`: `main` with the branch's own five commits and nothing else. `git diff cac12ebf 7bf4cfbd` is the whole change: `app/src/layout.rs`, `main.rs`, `mass_properties.rs`, `refresh.rs` and three new files, `readouts.rs`, `mass_properties/settle.rs`, `mass_properties/wrap.rs`.
- The second worktree is `main`, `cac12ebf`: the before.
- **The branch was built on a batch that held a round of another branch (the focus keys) which has not merged.** The trial leaves that round out. The engineer built and ran everything with it in. So nobody has built this tree or run the branch's tests on it: that is your first step, and a failure there is your first finding.
- The engineer names two tests red on its base (`ordinary_shell_walls`, `save_with_work_in_hand`). Both belong to that old base. On the trial they must pass.

## What to do, in this order

**1. Build and run on the trial.** `mass_properties::settle::` (the engineer: 825 rows) and `mass_properties::wrap::` (108 cells), then `mass_properties::` whole. Counts, and the first lines of anything red.

**2. Review DB's finding, replayed.** `tools/gate/demos.sh demos/v0.14.sh` on the trial. In a hidden window on Loft 1: the seven fields under the readouts before and after the body settles. Then DB's other four: a reason of four rows; the 99999.999 mm Extrude when "checking exact geometry" clears; a readout changing between one row and two; an ordinary part's readouts against `main`'s.

**3. Law 1, by your own pictures.** The engineer compared four parts at one window size. You: six or more ordinary parts from `samples/` and `demos/fixtures/`, with a body's row, a feature's row and a sketch's row selected and with nothing selected, at widths 483, 1320 and 1600 and at two heights, on both trees. The Properties panel pixel for pixel. Any pixel moved where every text fits is a finding.

**4. Laws 2 to 4 in windows.** The bodies whose figures do not fit (a Block of 1e8 mm, the 99999.999 Extrude, the engineer's `box3`), each through a settle: the growth in whole rows, nothing jumping up. No text cut off and no scroll bar inside a readout at any step: that was the fault the branch exists for, and round 2 put the slots' scroll bars back in the layout.

Then what lets the hold go, and what does not. For each, what a person sees:

- another item selected and the first again; the panel's width changed and changed back;
- the same item made smaller by a field of its own, by Undo and by Redo, so that its figures fit again: does the slot stay tall, and until when;
- the item deleted; the rollback bar moved above it and back;
- a second document opened from the command line in a new hidden window, whose first item has the same number.

**5. The widget** (`app/src/readouts.rs`, `ReadoutBox`). It counts rows from the text's layout and sets the slots' heights, and it asks for a redraw from inside its own draw.

- Does a frame ever show a slot at the wrong height before the next corrects it? Grab the frame right after a text changes.
- Does it keep asking for redraws when nothing changes? Count the frames drawn while the window is idle, on both trees. A count, not a time.
- What it costs per frame in text layouts, as a count.
- The widths at which the Rebuild button shows and hides beside `build_state`.

**6. The settle table** (`mass_properties/settle.rs`). A repair's table is generated from the lists that define the class, built of real documents, and asserts on what was built.

- Its outcomes come from the engine's `enum Approximation` and its `explain` literals, held by a source guard: take one out and see it red (the engineer's take-out 4).
- Its texts are put into the labels by `set_text`, not written by a refresh of a real document. Say which rows are real and which are put in by hand. For five real documents or more, compare the row with what the window writes through the same settle.
- `App::refresh_measure` tells the widget the selected item (`refresh.rs`, about line 1293). Take that call out: does any test go red? If none does, law 4's wiring is held by nothing.
- The engineer's take-outs 1 to 3, each alone: red on the test it names, restored, green.

**7. The wrap table and its guard** (`mass_properties/wrap.rs`). The guard reads `layout.rs` for full-width labels of the panel. One step aside from the engineer's multi-line probe: a label that gets its width from a template it instances, and one nested two views deep.

**8. The settles that still move a field.** The engineer lists them: a watchdog's reason, a finish detail, a stuck build and long refusals, three to six rows down, once. For each a person can produce with app commands, replay it in a window and give the pixels. For the others say that they were put in by hand. I word the changelog from your list.

**9. The least window.** At the least height the last field and the Rebuild button can still be reached, with a body whose slots have grown.

## How a finding is weighed

Say for each finding whether a person reaches it with the app's commands or only a test's hand-made input does. The first holds the merge; the second is listed and repaired after (decision N-645). Not yours: the rollback bar's status line and the open-conflict text, which are queued on their own (`rollbackwrap1`, `conflictwrap1`).

## Runs and windows

- Every cargo command with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time, in the foreground.
- Before any run of the app's tests, in a call of its own:

  ```sh
  ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'
  ```

  Start only on a count of 0 or 1. A refusal is waited out in the foreground, then tried again.
- Owed: `mass_properties::` whole, `refresh::tests::bar_fit::`, `tests::sources::`, the 25 filters of `notes/app-source-guards.txt`, `tools/gate/demos.sh demos/v0.14.sh`. Not owed: the app's whole crate, the engine's and the model's crates, the other demos; they run on another machine.
- Windows only hidden: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of your own under your folder. Stop each with the remote client's `quit`, never with a signal: no `kill` and no `pkill` in any form. The `solid` binary has no `--help`: `solid --help`, `solid` alone and any unknown flag open a window on the owner's screen. Never press Open, Import STEP, Save As, Export STL or Export STEP, and never Save a document that has no path.
- A document you save is named `.solid.unchecked`. `patch` is an alias that fetches from the network in this shell: use `git apply` or `/usr/bin/patch`.
- Both trees are as you found them at the end: `git status --short` empty in both.

## The report

Its first line is `Clean` or `Not clean`: clean means no loss of work and no wrong part or number, and nothing a person sees that the four laws forbid. Then, first, anything you found that this brief did not ask for. Then each of the nine with what you ran and what it showed; every take-out with its panic line; every window with its start and its `quit`; every run with its start from `date`, exit, counts and seconds; every probe you did not run and why; `git status --short` of both worktrees; and that nothing of yours is still running.
