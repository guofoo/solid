# Review DE: `shellwalls1` round 4, a figure's doubt is counted where the body stands (brief, 2026-12-22, decision N-659)

You are a reviewer on a Rust CAD application (`solid`, on Makepad). You wrote none of this
code and you start without its author's context. You change nothing on the branch: what you
take out to see a test fail you put back, and the tree is clean when you end.

## What is reviewed

Your worktree is the trial `7085d662`: `main` with the branch `shellwalls1` at `fc361e7e`.
Round 4 is one commit, `fc361e7e`, on round 3's head `1806f58e` (`git show --stat fc361e7e`).
Nothing under `vendor/` changes.

The branch builds a Shell on a body with flat faces directly, and writes its volume, area,
size and centre with a stated doubt. What it must never do is write a figure finer than it
is right: "7678.602" at a step of 0.001 for a body that is 7678.6.

Three notes are in `notes/` of your folder. Read them in this order:

1. `review-cw-shellwalls1-report.md`: round 3 read by an earlier reviewer. Not clean on its
   finding 1 (a centre of mass written to 0.001 with a stated error of 0, far out) and its
   finding 2 (a Shell moved after it is built is outside its step from 3.35e8 mm).
2. `shellwalls1-round4-message.md`: what was asked of round 4, as two laws with their
   classes and one item on the table of places.
3. `shellwalls1-round4-report-opus.md`: what the engineer says it did. Read it last and
   believe none of it until you have seen it.

The earlier reviewer's probes, cases and hand figures are in the folder `review-cw` named
above your brief (`probe/`, `cases/`, `py/hand.py`): to read and copy from.

## What to do, in this order

1. **The two findings, replayed** by the earlier reviewer's own rows: its sweep G3 just
   above the edge of the refusal (the centre), its sweep G1 and its document (a 200 × 240 ×
   120 Box, wall 0.05, both Y ends open, moved to −334664010.6 on every axis and joined to
   a 1 mm Box 2 mm away: 7678.6 by hand). Each row is now refused or inside its step.
2. **Each repair by its take-out,** alone, red on a named test, restored, green: the size
   read in doubles (`digits.rs`), the exact route's term (`Fitted::standing`), the Placed
   and Mirror counting (`FinishSpread::moved`), the count at the final place, the join's
   noise, and the cells route's `occupied()` allowance. The engineer says the floor in
   `shown_centre` is held only together with the size: say whether a row of your own can
   hold it alone, or whether it is dead code.
3. **The new fault the engineer found.** An L 12 km out, at (12345.678, −2345.6, 777.7),
   lost a strip of its 0.057 mm wall on the cells route, on `main` too. Build it your own
   way on the trial against your hand figure, then one step to the side: other places that
   are no multiple of the size, other stocks, walls from 0.05 to 0.06, both engines.
4. **Code that was removed.** The round took out its counting for Pattern and for the
   Boolean's frame, on the reasoning that a Pattern's union always spans its copies and a
   Boolean works where its inputs already stand. Try to make a document that needs either:
   a Pattern of one copy far from its seed, a Pattern whose seed is suppressed or removed,
   a Combine of two bodies far apart, a Cut whose tool stands far from the stock, a Mirror
   of a Pattern. For each, the written figure against your hand figure.
5. **What it costs near the origin.** The engineer's probe has 211 written figures moved
   within 12 km, 190 of them right before and after at another step, plain bodies that are
   no Shell among them (a plain draft at 1e7: 141333333.33 became 141333333.3). Measure it
   yourself on ordinary parts: a Box, a drafted extrusion, a filleted block, a Shell, each
   at the origin, at 100 mm, 1 m, 10 m, 100 m, 1 km and 10 km, sketched there and moved
   there. For each: the figure `main` writes, the figure the trial writes, the hand figure.
   **A figure that was right on `main` and is coarser on the trial within 100 m of the
   origin is a finding**; beyond that, report the distance at which each digit goes.
6. **The other readers of the single-precision box.** The engineer lists ten places that
   read `Mesh::min`/`max` and repairs two. It leaves the default spacing that a Pattern
   proposes (`repeat.rs:111` and the app's `patterns.rs:125`) unrepaired. Show what a
   person sees there: a Pattern started on a body 1e7 mm and 1e8 mm out, in a hidden
   window: the spacing proposed, and whether accepting it builds what it says.
7. **The app.** `mass_properties::` whole on the trial. The engineer's first version broke
   `oblique_support_planes` and was changed: read that test and say whether the second
   version holds what the test is for.
8. **The words.** The changelog on the trial says of this branch what round 3 knew. List
   each sentence that round 4 makes false or out of date (the far limits, "after a move",
   the coarser far figures), quoted, with what is true now.

## Runs

Each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one cargo command at a
time, in the foreground of your run. An exact build is asked with
`MeshEngine::build_within` and 120 s of CPU. A program you write to measure keeps to four
threads. Before any run of the app's tests, the count:

```sh
n=$(ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'); if [ "$n" -le 1 ]; then <run>; else echo "refused: $n runs"; fi
```

A refusal is waited out; it is not worked around. Do not end your turn while a run or a
timer of yours is still going.

- Owed: the engine's `shell_flat`; the model's `shell_documents` and `shell_walls`; the
  app's `mass_properties::`.
- Not owed: the whole crates and the demos. They run on another machine.

The other rules are in `notes/common-rules.md`. In this shell `patch` is an alias that
fetches from the network: use `git apply` or `/usr/bin/patch`. A saved part of yours is
named `.solid.unchecked`.

## Windows

Only for item 6, and only hidden: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, and a
private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` for each. The `solid` binary has no `--help`:
`solid --help`, `solid` alone or any unknown flag opens a real window on the owner's
screen. End each window with the remote client's `quit`, never with `kill` or `pkill` in
any form, and never run one under `timeout`. Never press Open, Import STEP, Save As, Export
STL or Export STEP, and never Save a document that has no path.

## The report

`report.md` in your folder, and the same text as your last message. Its first line is
`Clean` or `Not clean`. It is clean when no figure is written outside its step, no body
that `main` builds right is lost, and no figure near the origin is coarser than on `main`.
Then: your findings first, each with the document that shows it; items 1 to 8 with their
tables beside the report; every take-out with its panic line; every run with its start from
`date`, exit, counts and seconds; every probe you did not run; `git status --short`; and
that nothing of yours is still running.
