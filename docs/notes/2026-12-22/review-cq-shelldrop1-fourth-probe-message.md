# Review CQ, a fourth and narrow probe: a real document that became exact with `shelldrop1`, and nobody has measured its body (2026-12-22, decision N-659)

A fourth, narrow probe: one real document became exact with `shelldrop1` rounds 1 and 2, two app tests that expect it approximate are red, and nobody has measured the body.

## What the whole run found

A whole run of the batch `ready8` (`main` with `shelldrop1` at `8ae1e6ec`, the head of your second read) on another machine ended with the engine, the model, the kernel, the facade, the table of volumes and all 34 demos green, and the app's crate at 1677 passed, 3 failed. One of the three is the walls table you read in `e50ebddd`. The other two passed on the tree before `shelldrop1` and fail on every batch that holds it:

- `export::step::step_explains_an_approximate_surviving_shell_the_same_way_in_the_window_and_cli`, at `app/src/export/step.rs:500`
- `export::tests::a_step_export_names_what_it_left_out_and_why_one_part_or_two`, at `app/src/export.rs:433`

Both build one document and expect its body approximate with the reason "the exact kernel could not offset the shell walls inward by 2 mm". The document is `app/src/export/step.rs:487–499` (the same again at lines 597–606):

- a sketch on XY, one closed path: (0,0) (20,0) (20,9) (30,9) (30,0) (50,0) (50,20) (30,20) (30,11) (20,11) (20,20) (0,20): two 20 × 20 chambers joined by a neck 10 long and 2 wide;
- Extrude 10;
- a Hole of 2 mm, through, entered at (7, 7, 10) on the top;
- `mirror_with_mode(hole, Plane3::Yz, 0., true, false)`: the Hole repeated across the YZ plane;
- Shell 2, opened at the top face, picked at (12, 7, 10).

At line 500 `encode_step(...)` now returns `Ok`. So on `ready8b` the body is exact, was written to STEP and read back as itself. That is all anyone knows about it.

The engine's own test of the same outline without the Hole, `crates/engine/tests/finish.rs:711` (opening picked at (5, 5, 10)), still asserts the body approximate with the volume 8200 − 2 · 16 · 16 · 8, and it passed in the same run.

## What I need, by measurement

1. **The body.** Build that document through the model, as the test does, on `ready8b` (`87a241f3`, your `reviewQm`) and on the trial (`2b67b30c`, your `reviewQ`), with `MeshEngine::build_within` and 120 s of CPU. For each: exact or not and the reason if not, volume, area, centre, the count of faces, the floors at z = 2 (how many, each one's area and place), and whether the Hole's own wall stands in the cavity.
2. **Your hand figure,** worked in the report before you compare: volume and area of the right Shell, and of each wrong body you can think of (a chamber left solid, the neck left in, the Hole's wall missing).
3. **One step to the side,** each against a hand figure, on `ready8b`:
   - without the Hole, the opening picked at (12, 7) and at (5, 5);
   - with the Hole and without the Mirror; the Hole in the other chamber; a Hole in each;
   - neck widths 1, 2, 3.9, 4, 4.1 and 6 at wall 2 (a neck of 4 closes exactly, 4.1 leaves a slot of 0.1), and wall 1 on the 2 mm neck;
   - three chambers in a row; a neck off the middle.
   For each: the route, the volume and area against the hand figure, and how many chambers are hollow.
4. **Why the Hole changes the route,** if a take-out shows it. I would look first at `ad86991e` (`vendor/csg_brep/src/offset/offset_executive/p2.rs`: "keep only cavity regions whose boundary stays at wall distance from stock"). The cause is second: hand back the measurement even if the cause is not found.

The first paragraph of the report answers two questions. Is any Shell among these exact and wrong: a chamber left solid, a neck left in, a wall that is not the wall asked? And is every exact one right to its written step?

## Runs

As before: release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one cargo command at a time, the engine and the model only. No app tests, no window. A saved document is named `.solid.unchecked`. No change is left in either tree: both `git status --short` are empty at the end.

## The report

`read4/report.md` in your folder, its tables beside it. Its first line is `Clean` if every exact body is right, or `Not clean`. Then the two answers, the table of item 3, every run with its start from `date`, exit, counts and seconds, and what you did not run. Your last message is the same text.
