# Review DP: `propsrows1` (`f94407c4`) on today's `main`: the Properties panel's first frame, and the tables that hold every reason. The brief (Opus), 2026-12-22 (decisions N-650, N-676, N-680, N-684, N-101, N-696, N-697)

You review code you did not write. You change no product code and commit nothing: you write probes, tables and a report. Your first line is the verdict, "Clean" or "Not clean". A review is clean when it confirms no loss of work and no wrong part or number. A fault that `main` has too, the same, is listed apart and is not a finding against this branch.

Two hours. Do the items in their order; what the time does not reach is listed at the end as not run.

## What it is

The Properties panel's readouts (volume, mass, the note under them and the build's state with its Rebuild button) are laid out by `ReadoutBox` (`app/src/readouts.rs`). Four laws hold for it on `main`: (1) where a text fits its slot the panel is as before, to the pixel; (2) a slot grows only when its text does not fit, and by whole rows; (3) a settle moves nothing for a body whose texts fit; (4) for a body whose texts do not fit, a slot does not shrink while the same item stays selected, so a settle only grows the panel, once.

Two reviews of that work left five things, none a loss of work or a wrong number, and this branch repairs them. It is two commits on `main`'s code, in four files of `app/` alone (`readouts.rs`, `mass_properties/settle.rs`, `mass_properties/wrap.rs`, `tests/sources.rs`):

1. **The first frame is the settled one.** The Rebuild button was taken as 64 wide before it was drawn and is 58.2; the box's insets started at 3 and are 0 once drawn. The first reason shown beside Rebuild in a session took five rows where four do, and kept them. Now the button is measured from its text and padding, and the insets start as drawn.
2. **Every reason the engine can hand the panel is in the settle table** (`SETTLE_OUTCOMES`, 82 outcomes, 1,239 rows): the nine Shell reasons written in the facade (`vendor/csg_brep_model/src/ops.rs`, `ops/shell_check.rs`), the Chamfer chain's fourteen composed sentences (`chain_words` in `crates/engine/src/mesh_engine.rs`; the longest 381 characters), the display worker's four composed texts. The guard `every_engine_approximation_reason_is_in_the_settle_table` reads those sources as text, each file whole (it used to stop at the first `#[cfg(test)]`), and reads the composed sentences from their templates.
3. **Law 3's rows assert the place**, against a panel that never grew, and not only that nothing moved.
4. **The wrap guard** (`every_full_width_label_in_properties_is_in_the_table`) resolves a label's width through its templates.
5. **A table of the settles that still move a field**, for the changelog (section 5 of the report).

What the engineer was asked is `notes/propsrows1-brief.md`; its report is `notes/propsrows1-report-agy.md`, with its window script, parts and logs in `notes/propsrows1-evidence/`. The two earlier reviews are `notes/review-di-propswrap1-report.md` and `notes/review-dl-propswrap1-r3-report-opus.md`.

## Two trees

Your worktree is the trial, `5b7d8cb4`: today's `main` with the branch. The second worktree is `main`, `da7092df`. They differ in the four files above.

## Asked, in this order

1. **Law 1 against `main` built today.** The engineer compared four parts at one window size with frames an earlier review had kept. In hidden windows on both trees, the same document and the same clicks: at least eight parts of your own choosing (the samples, a demo fixture, a part with a Shell, one with a Chamfer, one with a Pattern, an imported body if a sample has one) at three window sizes, the row of each feature clicked in turn. Every frame pixel for pixel. A difference on a part whose texts fit is a finding; say what differs.
2. **The first frame.** On the trial, in a hidden window: the first Rebuild of a session beside a reason of several lines (the engineer's way: `SOLID_TEST_HANG_SECONDS=1`; `notes/propsrows1-evidence/run_windows.py` shows it). The rows on the first frame the reason is shown and after the settle, the button's rectangle, the place of the heading below. The same on `main` (five rows where four do, if the review before was right). Then three window sizes of your own and a panel dragged or sized narrower if the remote client can do it: is the first frame the settled one at each?
   - The button's width is now computed from its text and a padding of 12 written in `readouts.rs`. What holds that figure to the button's style? Change the padding or the font in the button's template in a copy and say which test goes red. If none does, that is a finding of the class "a figure written twice".
   - Take-outs 1a and 1b of the report, each alone: red, restored, green.
3. **The table against the sources, by your own reading.** Not the guard's: list, by reading `vendor/csg_brep_model/src/` and `crates/engine/src/`, every text that can reach the panel as an approximation's reason or a refusal, composed or literal, and set the list against `SETTLE_OUTCOMES`. A reason with a number in it (a wall's thickness, a size): what is the longest a person can make it, and does the table hold that length? A text the table does not hold is a finding only if a document makes it and the panel then breaks a law; otherwise it is listed.
4. **The guard, one step to the side.** The report's five take-outs (2a to 2d-ii), each alone. Then, each alone, in a copy:
   - a literal reason inside a `#[cfg(test)]` module (must not be flagged) and on the line after that module ends (must be);
   - a `#[cfg(test)]` on a function with nested braces, on a `use` line, and the characters `#[cfg(test)]` inside a string literal, each followed by a new reason (must be flagged, with the right line number);
   - a third link's sentence in `chain_words`; a new variant of the engine's approximation enum with a literal sentence; a reason composed by a new `format!` somewhere else in the engine.
   What the guard does not see is listed as the class it leaves open.
5. **Law 3 and the wrap guard.** Take-outs 3 and 4 of the report. Then for the wrap guard: a template two levels deep (`let A = Label{width: Fill …}`, `let B = A{}`, an instance of `B` in `property_scroll`: must be red); an instance that sets `width: Fit` over a template's `Fill` (must not be); a full-width text that is not a `Label`.
6. **Documents in windows.** On the trial: the report's two Shell documents (40 × 32 × 20 Box, Fillet 3, Shell 4 with the bottom open: one row more; 80 × 30 × 80 Box, Fillet 1, Shell 1.2: three rows more), the shaft with its Linear Pattern's spacing typed to 5, and two of the rows of the report's section 5 that are made by app commands. For each: the rows before and after the settle against the table's figure, and that nothing below moves a second time. One ordinary part: five features clicked in turn, the fields' places unchanged throughout.
7. **Runs.** On the trial: the app's `mass_properties::` module whole (the engineer ran it before its last commit, which changes one test's panic text), `refresh::`, and the 25 filters of `notes/app-source-guards.txt`.

## Runs

The rules of `notes/common-rules.md` hold. Each cargo command with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time, in the foreground. A program you write keeps to four threads and every loop in it has a bound.

The count before any run of the app's tests, read in a call of its own:

```sh
ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'
```

Start one only on a count of 0 or 1; otherwise wait and count again.

The app is started only hidden: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, and `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of your own. It is stopped with the remote client's `quit`, never with a signal: no `kill` and no `pkill` in any form. `solid --help`, `solid` alone and any unknown flag open a window on the owner's screen: never run them. Never press Open, Import STEP, Save As, Export STL or Export STEP, and never Save a document without a path. `patch` is an alias that fetches from the network in this shell: use `git apply`. A test takes its folder from `TempPlace`. A saved document is named `.solid.unchecked`.

Not owed: the engine's, the model's and the kernel's crates, the app's whole crate, the volumes and the demos. They run on another machine.

## The report

Your last message is the report, whole: it is the only copy. The verdict first. Then each finding with the recipe that shows it and what both trees show. Then items 1 to 7 in order, each take-out with its panic line, every run with its start from `date`, exit, counts and seconds, every window with how it was ended, every probe you did not run and why, `git status --short` of both worktrees, and that nothing of yours is still running.
