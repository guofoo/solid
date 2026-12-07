# `refgone`: the old engineer's last hand-back (the chain's end on `6a63bd06`), 15:08

As received, the chain's line and then the hand-back:

refgone chain ended at 15:08 on 6a63bd06, clean tree, no process left. Model crate 852
passed, 0 failed, 4 ignored (opens_as_main 3/0, sketch_file_roundtrip 7/0). App crate 1037
passed, 0 failed, 4 ignored. Volumes: 39 bodies, all as recorded. Build green. Demos: 34
passed, 0 did not. Logs are in scratchpad/refgone/n176/f-*.txt.

**Can this be merged:** no. Review AG's fifth read of `6a63bd06` is not clean (F1 is N-176's
own clause, by its letter). Under N-180 the notice goes to a fresh engineer on `refgone2`,
cut from my head. I did not merge `main`.

**Commits** on `refgone`: 635406aa (N-171), 7f81a2c0 (changelog), 6a63bd06 (N-176).

**What N-176 changed**
- **F2 (the rule):** an end is held by its own face, or by another face of its feature when
  its own face is no longer made. The web made 40 wide now says "…no longer ends at the side
  of Extrude 1 along Line 1 and the side of Extrude 1 along Line 3…; it is rounded from end
  to end, 94.248 mm" (47089.110 mm³ by hand). The two rim cells say it again: "the edge is
  75.398 mm now" and "69.115 mm now". H1 and the notch cells stay silent.
- **F1 (the sketch's door):** the sketch row now says "Edit Sketch, click its line, press
  Replace Reference and click the same edge to keep it as it is now". The changelog also
  names Release Reference.
- **F4:** I kept `kept()`. A new test shows it is what stores the edge as it is now when the
  Fillet cannot be built.

**Rule-outs**
- Same-end clause out: the unit test, H1's cell and the 2 notch cells fail.
- N-171's filter put back: the unit test, the web's test and the 2 rim cells fail.
- Sketch door words out: the app's row test fails.
- `kept()` made `set()`: the new test fails, but by its 900 s wait running out, not at the
  name assertion. I did not find out why.

**Runs on 6a63bd06, clean tree:** model 852/0 (`opens_as_main` 3/0, `sketch_file_roundtrip`
7/0), app 1037/0, volumes 39 as recorded, demos 34/0.

**Slips:** I started two runs as detached scripts that could not be stopped. A rule-out edit
also got into the old chain's app build, so that run's result does not count.

## The architect's reading (15:10)

The engineer is released. Its branch `refgone` stays at `6a63bd06` as the base of
`refgone2`. One thing is passed on to `refgone2`'s engineer and to review AG: the test of
`kept()` fails, with `kept()` made `set()`, only by its 900-second wait running out and
not at the assertion on the name: a test that fails by a wait running out does not show
what it is meant to show, and why it waits is not known.
