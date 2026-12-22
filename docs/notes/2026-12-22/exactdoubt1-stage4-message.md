# `exactdoubt1`, stage 4, the build: the message to its engineer (2026-12-22, decisions N-655, N-656, N-657)

Stage 4 of exactdoubt1, the build: an exact body's volume counts `4ε × reach` times its area, on top of round 4 of `shellwalls1`.

It is now 2026-12-22. Your stage 3b is ruled on (decision N-657): **the distance for an exact body is `4ε × reach`**, reach the largest absolute coordinate of its double-precision box, times the body's whole area, with the kernel's sum at nought and without the diagonal. Your own rows gave that: every miss covered, the worst at 30% of its allowance, and the two-digit pins standing. The form along each face's normal is not built; it is queued as `placenormal1`.

## Where you build

Your worktree `runE` is on a new branch, `exactdoubt1-s4`, cut from `fc361e7e`: round 4 of `shellwalls1`, handed back and in review, not merged. `exactdoubt1` stays at `e883bdb0` as a record and is not merged. Nothing under `vendor/` changes in this stage.

Round 4 changed the files you will be in. Read `git show --stat fc361e7e`, then these:

- `crates/engine/src/finish_spread.rs`, `rounding_at(reach, size)`: how far a corner can stand from where a construction asks it to be, `√3/2 ε reach + 4ε size`. It is what a body built from triangles now counts (`Mesh::standing`, `digits.rs:276`).
- `crates/engine/src/exact.rs`, `moved_through`: for an exact body whose recipe moves it (Place, Mirror), that distance at the places it went through. It lands in `fitted.standing` and is charged on the volume (`digits.rs:309`), the area, the size and the centre. It is nought when nothing moves the body.
- `crates/engine/src/shell/direct/mod.rs:61`, `rounding`: `4ε (reach + diagonal)`, now only the edge of the refusal.

## The law

Yours is another cause than round 4's. The kernel sums an exact body's volume from numbers as large as the place it stands at, also when no step ever moved it: a rectangle sketched 20 m out and extruded.

1. `Mesh::volume_error` gains `4ε × reach × |area|`, reach from `Mesh::bounds()`.
2. It is added to `fitted.standing × area` and does not replace it: a body that was moved has both causes.
3. One function gives the distance. `rounding` of `shell/direct/mod.rs` becomes a function of the reach and the span in `finish_spread.rs`, beside `rounding_at`. The refusal's edge calls it with the diagonal, the exact volume with nought. Its comment says what each caller means by it and what you measured: a least factor of 1.83 spacings, and the margin on the worst row.
4. The centre takes the volume's doubt as it does today. The area is not touched: it was inside its stated error on every row of yours.

## First, your rows on this head

Before any change, score your rows again on `fc361e7e` as it builds. Round 4 already charges a moved body, so some of your 1,231 raw and 365 written misses are covered by it alone. Report which, and which are left. Then with the law in: none left and none newly out, by group, as in your stage 3b table.

If both terms together cost a body of up to 1 m near the origin a digit, report the row. Do not change the law to avoid it; there is no stop on what you find.

## The table that holds the law

A generated test, built of real bodies and asserting on the written figure: for each row, the volume as written is within its step of the reference, and the step is the one the law gives.

- Its rows are generated from the lists that define the class: your families, by the bands of place and of size. Choose them so the test runs in minutes at four threads, and say how you chose. Every family and every band is in it, and so is every row where the baseline wrote a wrong digit and the law writes a right one.
- Say how each reference figure is got.
- It is red with the term taken out. Give the count of rows red and one panic line.

## Tests that move by reason

- `crates/engine/tests/crossing_bores.rs:82`, `flat_stock_keeps_its_three_decimals`, asks a step of 0.001 on plates up to 35 m wide. Each plate now asserts the step the law gives it and its figure against the product of its sides. The name and the comment say what is true now.
- Line 49 of that file and `app/src/mass_properties.rs:748` allow two digits and must stand as they are. If either does not, report it and leave it.
- The centre of the far cube (`cube-50000-2-15` in your stage 3b) belongs to `centretiny1`. If a test goes red on that alone, report it and leave it.
- Every raw figure that moves is searched through the whole repository: `git grep -n -F '<figure>'` over `app/`, `demos/`, `crates/`, `tools/`, `README.md` and `CHANGELOG.md`. List every hit. Change a hit only where this law is the reason, and say so beside it. A hit under `app/` or `demos/` you list and do not change; another hand runs those.

## Runs

Each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one cargo command at a time, in the foreground. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. A program you write to measure keeps to four threads.

- Owed: the engine's whole crate; the model's `shell_documents` and `shell_walls`, and every model test crate that holds a figure that moves; `tools/gate/volumes.sh`, all 39 as recorded; `cargo test --release --offline -p solid --no-run`, so that the app's tests still compile.
- Each take-out alone: red, restored, green.
- Not yours: the app's tests and the demos. The app's `mass_properties::` and `export::` modules and its source guards are run on your head by another hand, and the whole run on another machine.

Your sandbox is on, as before: a refused step is reported and not tried another way.

## The hand-back

Your last message, and the same text as `report4.md` in your folder. First what the law costs and covers: the score table by group before and after, who pays by size, the worst row's share of its allowance. Then the rows round 4 alone covered; the table's rows and how they were chosen; each test moved, with its old and new assertion; the list of figures searched with their hits; each take-out with its panic line; every run with its start from `date`, exit, counts and seconds; what you did not run; `git log --oneline fc361e7e..HEAD`; `git status --short`; and that nothing of yours is still running.
