# `propswrap1` round 2: nothing in Properties moves when a body settles (message to its engineer, 2026-12-22, decisions N-659, N-662)

propswrap1 round 2: review DB found every long figure whole, and one regression: the fields of Properties move when a body settles from its preview.

It is now 2026-12-22. The reviewer's report is `notes/review-db-propswrap1-report.md` in your folder; read it whole before you change anything. Your worktree and branch are as you left them (`propswrap1`, head `6fcaaa63`).

## What held

Every figure of Properties is whole at widths 483, 1320 and 1600 on the three Blocks. Both lists went red with a label added. Texts longer than your table's wrapped whole: a heading of 146 characters, a refusal of 360, a selection note of 515. The last field and the Rebuild button are reachable at the least height. Switching between a long and a short part leaves nothing behind.

## The finding

`tools/gate/demos.sh demos/v0.14.sh` fails on the branch at "fixed field positions on loft" and passes with `app/src/layout.rs` put back. On Loft 1 the seven fields under the readouts drop 4.8 px when the body settles.

The reviewer's cause: a `PropertyNote` is `height: Fit` with the Label's own 3 + 3 px, so two rows of `measure` take 47.2 px where the slot was 42, one row of `body_mass` 28 where it was 26, two rows of `mass_note` 47.2 where it was 42. That leaves 61.6 px of the 184 for `build_state`, and a reason of three rows needs 66.4.

The same mechanism reaches further:

- a reason of four rows moves the fields 24 px, against the comment at `layout.rs:448`;
- a 99999.999 mm Extrude jumps its fields **up** 19.2 px when "checking exact geometry" clears;
- inside the readouts every change between one row and two shifts what is under it by 5.2 px;
- against `main`, an ordinary part's readouts stand 3 to 15 px lower with the branch than without it, though nothing in them is long.

## The law, ruled

1. **Where a text fits its slot on `main`, the panel is `main`'s to the pixel.** An ordinary part's Properties look the same with this branch and without it: every readout's top and ink, every field.
2. **A slot grows only when its text does not fit, and by whole rows.**
3. **A settle moves nothing** for a body whose texts fit: no field under the readouts and no readout's top, between the preview and the settled answer, whichever reason the settle brings. The comment at `layout.rs:448` is true again, or it says what is true.
4. **For a body whose figures do not fit** (the Blocks of 1e8 mm, the 99999.999 Extrude): while the same item stays selected a slot does not shrink. A settle can then only grow the panel, once, and never makes it jump up. Say in the hand-back which settles still move a field and by how much; I put it in the changelog.

How you build it is yours. The laws are what the tests hold.

## The table that holds it

A generated test over bodies and settles, asserting on the laid-out panel: the rectangle of every readout and every field in the preview and after the settle.

- Its rows come from the lists that define the class. The settles: the exact answer (the text clears), a refusal, and every reason the engine can settle with, as the app words it. Take that list from the source, not from memory, and have a guard that fails when a reason is added and not in the table.
- Against them: `measure` and `mass_note` of one, two and three or more rows, at widths 483, 1320 and 1600.
- Law 3's rows assert equality; law 4's assert growth only.
- It is red on round 1's layout. Give the count of rows red and one panic line.

Law 1 is shown in hidden windows: the reviewer's four ordinary parts (a 40 × 20 × 10 Box, `samples/flange.solid`, `samples/bracket.solid`, `demos/fixtures/v034-shaft.solid`) at 1320 × 820, the panel pixel by pixel against the build with `main`'s `layout.rs`: none moved.

Two notes of the reviewer's on your tests, both in this round:

- `every_full_width_label_in_properties_is_in_the_table` reads a declaration only when it stands on one line. It reads one over several lines; put such a label in to see it red.
- The table's `CASES` take the longer texts the reviewer made with commands of the app.

## Not in this round

`rollback_status` (queued as `rollbackwrap1`) and `open_conflict_text`, whose two buttons a long file name pushes off a narrow window (queued as `conflictwrap1`). Leave both.

## Runs

Each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one cargo command at a time, in the foreground of your run. Before any run of the app's tests, the count:

```sh
n=$(ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'); if [ "$n" -le 1 ]; then <run>; else echo "refused: $n runs"; fi
```

A refusal is waited out; it is not worked around. **Do not end your turn while a run or a timer of yours is still going.**

- Owed: the app's `mass_properties::` module whole; `refresh::tests::bar_fit::`; the filters of `notes/app-source-guards.txt`; `tools/gate/demos.sh demos/v0.14.sh`.
- Each take-out alone: red, restored, green.
- Not owed: the whole crates and the other demos. They run on another machine.

Windows are hidden only: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, and a private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` for each. The `solid` binary has no `--help`: `solid --help`, `solid` alone or any unknown flag opens a real window on the owner's screen. End each window with the remote client's `quit`, never with `kill` or `pkill` in any form, and never run one under `timeout`. Never press Open, Import STEP, Save As, Export STL or Export STEP, and never Save a document that has no path. The other rules are in `notes/common-rules.md`.

## The hand-back

`report2.md` in your folder, and the same text as your last message. First anything you found yourself. Then: how each law is built; the table's rows and the list they come from; law 1's four parts with the count of pixels moved; the settles that still move a field under law 4; each take-out with its panic line; every run with its start from `date`, exit, counts and seconds; what you did not run; `git log --oneline 6fcaaa63..HEAD`; `git status --short`; and that nothing of yours is still running.
