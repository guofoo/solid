# toolwrap1: every toolbar button on the window at every width (to a fresh Opus engineer, high effort), 2026-12-14

You are an engineer on Solid, a 3D CAD application in Rust on Makepad (a SolidWorks-class
part modeller; read `AGENTS.md` first, then `docs/ARCHITECTURE.md`). This is a repair of
one finding of a by-hand session, small and on ground nobody else is working: the
toolbar's layout.

    worktree: /Users/edwardtan/git/solid-new/.worktrees/new/trialB   (branch `toolwrap1`, from `main`; you commit here)
    your folder: /private/tmp/claude-501/s/283008210176/scratchpad/toolwrap1/   (scripts, pictures, outputs)

A worktree under `.worktrees/new/` builds against the platform as it stands (the port is
merged, decision N-354 in `docs/DECISIONS.md`). Its `target/` is cold: the first build is
a full one.

**The rules of the house are in `/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.
Read them before anything else; every line binds you.** Three in my words again. **The
binary has no `--help`: `solid --help`, `solid` alone or any flag it does not know opens
a real window on the owner's screen.** The app is started only hidden:
`MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<yours> SOLID_LOCK_DIR=<yours>
<worktree>/target/release/solid --remote <a file path>`, driven with
`target/release/solid-remote <pid> ...`, ended with its `quit` and seen gone with pgrep;
never `kill` or `pkill`. **Never Open, Import STEP, Save As, Export STL or Export STEP,
and never Save on a document without a path.** Every cargo command has
`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in its environment and `--offline`, and a run
of more than a minute is started as a task you can stop. This shell has about 550
aliases: never a short bare word as a command or as a helper's name (`whence -w <word>`
tells). The platform (`/Users/edwardtan/git/mp`) is read-only: you read it, you never
edit it.

## The finding

The sixteenth by-hand session (`docs/notes/2026-12-14/by-hand-16-report.md`, finding 8,
and "reached for and did not find: a toolbar overflow"; decisions N-346 and N-357): **at
760 points wide the view buttons, Union, Cut, Intersect and Plane are off the window,
with nothing that says so and no way to reach them.** The window opens 1320 wide
(`app/src/layout.rs`, `window.inner_size`); the toolbars there are rows (`flow: Right`).

## The law

**At every width the window can take, every button of the toolbar in hand is on the
window and can be pressed.** Where one row does not hold them the toolbar takes another
row, in the same order, and the view gives the height. **At a width where one row holds
them nothing moves**: the frame at 1320 is the frame of `main`.

The platform's layout has a wrapping row (`Flow::Right { wrap: true, .. }` in
`makepad/draw/src/turtle.rs`; find how the script language writes it). Thin first: no
overflow menu, no smaller buttons, no hidden commands. If the window can be made
narrower than any wrapping can serve, say at what width that is and what the window
does there; a least width for the window, if the platform offers one, is yours to
propose and not to add without my word.

## What to do

1. **Measure first, on hidden windows of `main`'s build** (yours, before any change):
   every toolbar the window shows (the part's, a sketch's, what a tool in hand adds or
   swaps: take the lists from the code), at widths from the narrowest the window takes
   to 1400 in steps of 20: which buttons are whole on the window, cut, or off it. That
   table is your "before" and the repair's test is generated from the same lists.
2. **The repair**, in `app/src/layout.rs` and wherever the bars are sized. Whatever
   reads the toolbar's height (the view's rectangle, picks, the status bar's fit, the
   panels) must follow a second row: look for constants.
3. **The table**, generated from the code's lists of buttons by widths by which toolbar
   is in hand: each button's rectangle inside the window's and overlapping no other;
   and **entering where the window's inputs enter**: at 760 and at the narrowest width a
   real click at each button's centre does what that button does (the command's own
   answer on the bar, or the tool in hand). Asserted too: at 1320 and at 1000 (or
   wherever one row still holds them) every rectangle is where `main` has it; under a
   held pointer the view does not move (the law of decision N-330); a pick in the view
   at 760 lands on what is drawn there after the view has given the height.
4. **Taken out, the table fails on content:** show it (the wrap removed: which cells,
   which buttons).
5. **Pictures on the real GPU backend** at 760, 1000 and 1320, part and sketch, before
   and after, in your folder; look at them yourself and say what you see (a second row
   that reads as one toolbar; nothing clipped; the view's top edge).
6. **Runs before you hand back**, each at four threads as tasks you can stop: your
   table; the guards that read the sources
   (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
   **the app's whole crate once on the head you hand back**
   (`cargo test --release --offline -p solid --no-fail-fast`, about three hours; decision
   N-342); `tools/gate/demos.sh` (all 34); `tools/gate/volumes.sh`.
7. A changelog piece under "v0.34.6 (in work, untagged)" in plain words, and what stays
   open. Commits on `toolwrap1`; merge `main` first if it has moved. Nothing under
   `vendor/`, nothing in the engine or the model.

Other branches are in work in other worktrees and you touch none of them. One is in
the status bar (`barfit4`: `app/src/refresh.rs`, the bar's fit at 640 to 1320): if a
second toolbar row changes anything its tables assert (`refresh::tests::bar_fit`,
`bar_history`), say which cell and why, and do not change their expectations without
saying so.

## Hand back

Your last message is the report (I keep it word for word): the head; the table before
and after (counts by width, the buttons that were off); what changed and where; the
put-back's failing cells; what the pictures show; each run's command, passed, failed and
ignored, seconds; what you did not do; anything in the law that the code made untrue.
The tree clean, nothing of yours running.
