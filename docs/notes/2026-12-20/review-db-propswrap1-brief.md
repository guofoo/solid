# Review DB: `propswrap1`, every line Properties writes is shown whole (brief, 2026-12-20, decision N-657)

You are a reviewer on a Rust CAD application (`solid`, on Makepad). You wrote none of this code and you start without its author's context. You change nothing on the branch: what you take out to see a test fail you put back, and the tree is clean when you end.

Your first line is `Clean` or `Not clean`. A review is clean when it confirms no loss of work and no wrong part or number. A figure that a person cannot read whole is a wrong number. A finding on an input that no command of the app can make is listed apart and does not make the read not clean (decision N-645).

## What you read

- Your working directory is a git worktree, detached at the batch `ready11` (`9ac8118a`). **The change under review is three files against `61a7bfd5`**: `git diff 61a7bfd5 9ac8118a -- app/src/layout.rs app/src/mass_properties.rs app/src/mass_properties/wrap.rs` (32 lines of `layout.rs`, a new test file of 889 lines, two lines that name it). Everything else in the batch is other branches' work and is not yours to read.
- Your folder, for scripts, logs, pictures, scratch parts and the report: the one named at the top of this prompt. In it, `notes/` holds what your tree's `docs/` is too old to have: `DECISIONS.md` (today's; read rows N-650, N-656 and N-657), `propswrap1-brief.md` (what the engineer was asked), `propswrap1-report-agy.md` (its report), `review-cw-shellwalls1-report.md` (the review whose finding 3 this repairs), `app-source-guards.txt` and `common-rules.md`. Read `common-rules.md` first.
- The engineer's scratch folder and the earlier reviewer's part, to read and copy from, not to write in: the two other folders named at the top of this prompt (the engineer's window scripts, pictures and logs; `win/box3.solid`, the part on which the fault was found).
- Read no file outside your worktree and these three folders.

## The fault and the repair

The Properties panel wrote its figures into slots of a fixed height. A long figure wrapped onto more lines than the slot had, and the rest was cut off: on a hollowed box of 100000000 × 120000000 × 60000000 mm the volume's last line was not shown. The engineer found the same on parts a person can make on `main` today: an exact cube of 99999.999 mm lost its volume and its Z centre, and a large plain box read "Mass about" with no number.

The repair lets the readouts grow with their text, keeping the old heights as the least. A test lists the eighteen full-width labels of the panel from `layout.rs` and measures each with its longest text at three panel widths (99 cells), and four real documents at three window widths.

## Asked, in this order

1. **The fault, replayed in hidden windows.** `box3.solid`, the exact cube of 99999.999 mm and the large plain box, each at the least window width, at 1320 and at 1600: every figure of Properties is whole on the screen, read from the picture and not from the test. Then the same three with `app/src/layout.rs` put back to `61a7bfd5`'s (`git checkout 61a7bfd5 -- app/src/layout.rs`, build, look, restore): the cut is back.
2. **The put-back as a test.** With that file put back, `mass_properties::wrap::` is red on the tests the report names; restored, green.
3. **The two lists.**
   - The list of labels is held against `layout.rs`. Add a nineteenth full-width label inside `property_scroll` in your tree: is the test red? Take it out again.
   - The longest texts are "from the code that makes each". Choose four labels and try to make a longer text than the table's by commands of the app: a part's name as long as the app lets a name be, a refusal on a feature with such a name, a combination of several long-named bodies, the longest note you can find. Any that is cut is a finding.
4. **Nothing moves for an ordinary part.** Three ordinary parts (a 40 × 20 × 10 box and two of the demo parts): the Properties panel before and after, picture against picture. The report says the old heights are kept as the least; any pixel that moved in the panel is named.
5. **One step to the side.**
   - When the readouts grow, what is below them moves down. At the least window height, can a person still reach the last field of the panel by scrolling, and the Rebuild button, and does Rebuild still work when pressed there?
   - The panel after the selection changes from a part with long figures to one with short ones and back: does the panel shrink again, is the scroll position sane, is anything left drawn over?
   - Two bodies selected, a sketch selected, a feature being edited: each with a long-figured part.
   - The report names one label outside the panel that does not wrap (`rollback_status`, queued as `rollbackwrap1`). Confirm it, and look for a second such label anywhere a figure is written: the status bar, the feature list's notes, the prompts.
6. **The engineer's side claims.** The status bar grows to three lines and never cuts a number; the feature list's note wraps. One window each.

## Runs

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one cargo command at a time. Before any run of the app's tests, the count: `n=$(ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'); if [ "$n" -le 1 ]; then <run>; else echo "refused: $n runs"; fi`, and a refusal is waited out, not worked around.

Owed: `mass_properties::` whole, `refresh::tests::bar_fit::`, `tests::toolbar_wrap::` and every one of the 25 filters of `notes/app-source-guards.txt`, with the count of each. Not owed: the app's, the model's and the engine's whole crates and the demos. They run on another machine.

Windows: only with `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path and a private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`. The `solid` binary has no `--help`: `solid --help`, `solid` alone or any unknown flag opens a real window on the owner's screen. End each with the remote client's `quit`, never `kill` or `pkill` in any form, and never under `timeout`. Never press Open, Import STEP, Save As, Export STL or Export STEP, and never Save a document that has no path. Work on copies of parts in your folder.

## The hand-back

`report.md` in your folder, and your last message the same text. First line `Clean` or `Not clean`. Then findings, most serious first, each with the steps a person takes, what the window showed, what it should show; then each of the six with what you ran; every window with what it showed and that it ended by `quit`; every run with its start from `date`, exit, counts and seconds; the probes you did not run; `git status --short`; and that nothing of yours is still running.
