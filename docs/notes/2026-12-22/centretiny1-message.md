# `centretiny1`: the message to the engineer of `exactdoubt1` (Codex, by a resume), 2026-12-22

centretiny1: a centre coordinate under half a thousandth is written to the step its doubt gives, not to six decimals.

It is 2026-12-22. Your stage 4 (`02adaa7d`, handed back at 03:33) is saved as `docs/notes/2026-12-22/exactdoubt1-stage4-report-codex.md` on `main`. Another hand reviews it and runs the app's tests on it; its whole run is queued on another machine.

## Ruled (decision N-665)

Stage 4 merges together with this repair and not before it. Your own table says why: under the law 136 centre coordinates are written wrong in their last decimal where the base wrote 97, and 78 of them are new (`tiny_before4.tsv`, `tiny_after4.tsv`). A law that corrects 365 written volumes does not go in with 78 new wrong centres. This is the queue item `centretiny1` of N-656 (d), taken now.

## The cause, as I read it: check it, do not take it

- `Bounded::shown` goes through `rounded_within(value, error)` (`crates/engine/src/digits.rs`). When the step is the floor of 0.001 it returns the value as it is and leaves the three decimals to the writer.
- The app's writer (`app/src/fields.rs`, `show_number`, decision N-387) writes three decimals from 0.0005 up and six below.
- So a coordinate of −0.000002 whose doubt is 0.00009 is written "-0.000002". From 0.0005 up the three decimals cover the doubt. Below, nothing rounds.

If the cause is another, say so and repair that.

## The law

A value is never written finer than its doubt. Under half a thousandth the engine rounds it to the larger of `doubt_step(error)` and 0.000001. What rounds to nought is nought and is written "0", never "-0".

- One function, in `digits.rs`. `Bounded::readable`'s rule on the axis span stands.
- The app's writer is not changed. If your measurement says it must be, report that and leave it.
- What must not move: any written figure of 0.0005 and above; a tiny measure with no doubt (an edge of 0.0002 mm with an error of nought is still written 0.0002); every volume and area.

## The table that holds it

Generated, of real bodies, asserting on what is written:

- every centre coordinate of your exact rows, or a choice of them that runs in minutes at four threads and holds every family, every band of place and size, and all of the 136 and of the 58 that stay from before; say how you chose;
- each coordinate as the window writes it (replay the writer: six decimals under 0.0005, three from there up, trailing noughts cut) is within one unit of its last written decimal of the reference centre; say how each reference is got;
- red on `02adaa7d`: the count of coordinates red and one panic line.

Beside it, unit tests of the function at its edges: 0.00049 with a doubt of 1e-9, of 3e-6 and of 2e-4; 0.0005 itself; the same negative; an error that is not finite.

And one test in the app, which you write and compile and do not run: `fields::measure_text` on a `Bounded` of −0.000002 with an error of 0.00009 and a span of 50,000 gives "0", and on 0.0002 with an error of nought gives "0.0002". It is a pure function and needs no window. Mark it in the report as written, compiled and not run.

## Where you build

`git switch -c centretiny1` in your worktree `runE`, from `02adaa7d`. `exactdoubt1-s4` stays where it is. Nothing under `vendor/` changes.

## Runs

Each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one cargo command at a time, in the foreground. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU.

- Owed: the engine's whole crate; every model test crate that holds a written centre; `tools/gate/volumes.sh`, all 39 as recorded; `cargo test --release --offline -p solid --no-run`.
- The take-out alone: red, restored, green.
- Every written figure that moves is searched through the whole repository (`app/`, `demos/`, `crates/`, `tools/`, `README.md`, `CHANGELOG.md`). List every hit. A hit under `app/` or `demos/` you list and do not change.
- Not yours: the app's tests and the demos.

Your sandbox is on, as before: a refused step is reported and not tried another way.

## The hand-back

Your last message, and the same text as `report5.md` in your folder. First anything you found yourself. Then: the cause as you found it; the function; the table's rows, how they were chosen and the count red before; the edge tests; the app test; every figure that moved and its hits; the take-out with its panic line; every run with its start from `date`, exit, counts and seconds; what you did not run; `git log --oneline 02adaa7d..HEAD`; `git status --short`; and that nothing of yours is still running.
