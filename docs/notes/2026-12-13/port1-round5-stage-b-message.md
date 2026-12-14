# The port, round 5, stage B: the ruling on stage A (decision N-317) and what is built

For the engineer of `port1r5`, on top of `183cda33`, same branch, same worktree
(/Users/edwardtan/git/solid-new/.worktrees/new/reviewP), same rules, same brief
(`port1-round5-brief.md`): its B1 to B4 stand as written. This message answers your two
questions and adds B5 and B6.

---

Stage A did what it was for: you stopped where the brief said to, with the calls counted
and the windows measured. Both answers are yes. Decision N-317 in
/Users/edwardtan/git/solid-new/docs/DECISIONS.md is the ruling; read it. The accepted
"hint" of round 4 was mine to have refused: it replaced a fact.

## The rule, in three sentences

1. **What is shown or said of a sketch as it stands is as read**: the count of its
   outlines, its area, its fill in the view and in the editor, its state, its row. The
   tag's words to the letter, the tag's picture.
2. **A sentence that says what a command will do is the door's sentence.** "Extrude makes
   a body from it" and "Extrude adds to the support body..." promise a command, and the
   door of this build judges at the zero (N-304, which stands). Where the door would
   refuse, the sentence gives the door's reason, as the head does now, and it is the
   reason the door gives when pressed. Where nothing is promised ("Its feature uses this
   sketch"; the selected sketch's readout), nothing is added.
3. **A solve with no gesture in it refuses a line at the zero only for what the solve
   made**, never for what the document already held (B6 below).

## B5. The class "Shown" is emptied

Every call of your class "Shown" asks as read: `combine.rs:18` and `:513`,
`features.rs:304`, `dimensions.rs:445-446`, `sketch_ui.rs:21` and `:144`,
`dimensions/display.rs:215-216`, and the draw route with B1. A promise sentence (rule 2)
keeps its judgment at the zero and moves to a class of its own in your guard, each entry
naming the door it speaks for. After this stage the guard asserts: "Shown" holds no call;
every call that judges at the zero is a gesture, a door, a promise or a definition.

**Held by** your own comparison, made into the test of the stage:
- On hidden windows of the frozen tag and of your head, the 56 parts, as `win.py` drives
  them: at open, 0 parts differ; a sketch row selected, 0 differ (bar and panel); Edit
  Sketch entered and left with nothing done, only promise lines differ, and for each of
  those the same window then presses the command: it is refused, in the same reason,
  and nothing is made. The fill: where the tag fills the sketch's outline in the view and
  in the editor, the head does (the area in the editor's readout, or a count of filled
  outlines the remote can read; say what you could read).
- A test that stays, in the app's crate, in process: the tag-made parts as fixtures, the
  tag's words recorded from the frozen build by your driver (the record is the tag's
  output, never the head's), asserting the readout and the summary of each. It fails
  with each kind of call put back at the zero (the readout, the summary, the state note,
  the fill): four rule-outs, shown.

## B6. The endpoint test where no gesture is made

Your class "Inspection": `ReferenceSketch::evaluate` (the follow of a referenced sketch
after the part changed, for the draw route and for the build alike), `sketch_state`, the
panel's inspection, the worker's inspection of a large sketch. Today such a solve calls a
line's two ends one place when it moved either end at all and they lie within the zero.
On the tag only `8 eps x the motion` counted. So a short side the document has held
since the tag is refused the day the follow moves it, and `evaluate`'s refusal fails the
feature: a body lost with no gesture on the sketch. Your corpus holds no instance (0 of
4,056); that is not proof (my error in N-310 was to take a table of what exists as a
statement of what can be). It is repaired here, not listed.

**The rule:** in a solve with no gesture, two ends are one place at the zero only if the
solve brought them there: further apart than the zero in the pose the document holds,
within it after. Ends the document already holds within the zero are judged by the tag's
test alone. "The pose the document holds" is the stored pose, not the seed after
`carry_profiles`. The tag's test alone for everything (as a file read has, N-280) is not
the rule: on this platform a true collapse stops at the solver's tolerance and not at the
last bit (N-189), and a sketch that cannot follow its edges must still say so.

**The gesture solves are not changed in this round** (the drags, the edit solves, the
typed dimension, the tie, the probe with a drag): what a gesture is judged by is `zero1`,
after the port. Say in the hand-back whether the same clause would lift the frozen
sketch there, by reading; do not build it.

**Held by:**
- *The instance, made on the frozen tag by construction.* A Box, a sketch on its face
  with a tab whose short side is under the zero, held to the part so that the follow must
  solve and not only carry: try at least three (the Box 40 to 50.1; the tab held to two
  opposite edges that move apart; a distance to an edge that changes). On the tag the
  boss follows. On `ee908578`: does the Extrude fail, and in which words? Each try
  recorded, whichever way it falls. One that fails on `ee908578` and follows on your head
  is a row of "follows as the tag" (B3).
- *An engine test* that puts such a geometry through `evaluate` and asserts the tag's
  answer, built so that the solve does move the short side's ends (the test proves that
  itself), failing with the repair out. This one is owed whether or not a document could
  be made.
- *The other side:* the tests that hold a true collapse on the follow ("cannot follow the
  changed part edges", and the like in `part_sketch`): name them, green. And once, in a
  private copy, the clause taken out altogether (the tag's test alone): which tests
  fail. I want to know whether N-189's reason shows in a test.
- The panel's state of the 56 parts on both builds, at rest: the same words.

## Runs (as the brief's, with these)

The engine's whole crate; the model's whole crate, plain and with
`SOLID_SKETCH_COMPARE=1`; `tools/gate/volumes.sh`; the app's `door_tests`, `close_tests`,
`part_sketch`, your new test and the source guards; the windows of B5. Four threads, one
heavy run at a time. Not the app's whole crate and not the demos: once, after the other
branches are in `main` and merged into the port.

## Hand back

As the brief says, at most 450 words, B1 to B6 each with what was built, the test that
holds it and its rule-out; the three tries of B6 with what each showed; the window
comparison's three counts and the promise lines by name; the guard's classes and counts;
what you did not run; the head; the tree clean and nothing of yours running. The detail
in `port1-round5-detail.txt`, continued.
