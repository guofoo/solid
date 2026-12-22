# `propsrows1`, the go-on after a stopped run: a probe that looped (message to the same engineer), 2026-12-22 (decisions N-683, N-691, N-693)

Your run was stopped by the architect at 13:55. Nothing of your branch is lost: there was no commit yet, and the working tree is as you left it.

## What happened

At about 11:50 you started a probe as a background task and went idle waiting for it: `readouts::probe_first_frame::measure_first_frame_geometry --nocapture`, a test you added at the end of `app/src/readouts.rs`. It ran for two hours on one core and would not have ended. Its last block is a `loop` with no bound: when the measured width is 219.5 or more it takes the last character off and puts a `.` on, so the text keeps its length and the width can stay above 219.5 for ever.

## The rules it broke, which hold from here

- Every command runs in the foreground and you wait for it in the same step. No background task, no timer.
- A loop in a probe has a bound on its turns and says what it was looking for when the bound runs out. A test waits for something it can observe, up to the seconds in `tools/gate/hang-seconds`.
- A probe is not committed. Take `probe_first_frame` out of `app/src/readouts.rs` before your first commit, or now if you have what you wanted from it. What it printed before the loop is lost with the run; if you need the three frames' rectangles, run it once more without the last block.

## Go on with the brief

From where you were: the baseline of `mass_properties::settle::` and `mass_properties::wrap::`, then the repair. Before any run of the app's tests, the count, in a call of its own:

```sh
ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'
```

Start one only on 0 or 1. Two such runs are on the machine at the moment, so you may have to wait and count again.

## Two things new since your brief

1. The batch you stand on (`31465347`) is on `main` unchanged. There is nothing to merge.
2. A note from another engineer for your tables: the sentences a chained Chamfer writes in Properties have no rows in `settle.rs` or in `wrap.rs`. The longest is 381 characters ("The exact body was not taken (…), so the Chamfer is cut at its size in triangles on the exact body before it." around the longest reason), where the longest row the tables hold is 198. Your tables are generated from the lists that define the class: these sentences belong to the list (`chain_words` and `CHAMFER_AS_BEFORE` in `crates/engine/src/mesh_engine.rs`, with every reason that can stand inside them).

## The report

As the brief says: `report.md` in your folder, written as you go, and your last message the same text. Add one line on the stopped run: what the probe was for and whether you needed it again.
