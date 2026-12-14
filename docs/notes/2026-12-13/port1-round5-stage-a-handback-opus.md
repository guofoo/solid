# The port, round 5, stage A: the fresh engineer's hand-back (Opus), 2026-12-13, 21:23 to 21:47; received by 21:52

Saved by the architect from the engineer's message. Its brief: `port1-round5-brief.md`
(decision N-314). Its detail: `port1-round5-stage-a-detail.txt`; its evidence:
`port1-round5-stage-a-evidence/` (the window comparison of 56 parts on the frozen tag and on
the head, its driver, the probe over 4,056 sketches). Head `183cda33` on `port1r5` (a source
guard only). What followed: decision N-317 and `port1-round5-stage-b-message.md`.

---

port1 round 5 (N-314). **I stopped after Stage A. Stage B was not started.** The brief's first stop condition is met: callers other than the draw route change what is shown and said about a document's own sketches when no gesture has been made. Per the brief, I did not change them.

**A1.** The code makes 84 calls (tests aside) to the functions on the brief's list. Each is now in a source guard, `app/src/tests/zero_callers.rs`, with its class:
- **Gesture, 24:** the gesture is refused and everything stays as it was.
- **Door, 6:** the command is refused and nothing is made.
- **Shown, 11:** these change what is shown or said with no gesture:
  - the draw route, `bindings/sketch.rs:50,76`;
  - the area line of a selected sketch, `combine.rs:18,513`;
  - Finish Sketch's summary, `features.rs:304`;
  - the state note, `dimensions.rs:445-446`;
  - the sketch's fill in the view, `sketch_ui.rs:21`;
  - the Finish note, `sketch_ui.rs:144`;
  - the editor's fill and area, `dimensions/display.rs:215-216`.
- **Inspection, 6, not a plain refusal:** the endpoint test at the zero runs on a stored pose in `ReferenceSketch::evaluate` (`part_reference/solve.rs:288,304`). That serves both the draw route and the build of a referenced feature, so a refusal there would fail the feature. It also runs in `Sketch::inspect` / `sketch_state` and `refresh.rs:505`.
- **Inner, 34; not at the zero, 3.**

The previous list was wrong in three places: it put the draw route among the gestures, it treated the hint as harmless, and it missed the Inspection class. A rule-out holds the guard: one new `o.validate()` call fails it.

**A2 (a).** I ran a probe on the 2,558 body-table inputs plus 56 tag-made parts: 4,056 sketches, 1,033 of them referenced. `profile` refuses and `built_profile` takes in 3 cases: review AQ's ref, ref2 and refmove. With `built_profile`, refmove's Point 3 comes to (-25,-10), as on the tag. No corpus part made for another purpose is among them, so the second stop is not met. `Sketch::inspect` fails on 0 sketches, and none of the draw-route errors comes from the endpoint test.

**A2 (b).** I opened 56 parts on hidden windows of both builds (112 windows, all exit 0, no file changed).
- **At open:** 3 parts differ (ref, ref2, refmove show "Sketch 1 (failed)"). The final answers of the parts' result rows are the same on all 56.
- **Sketch row selected:** 30 differ. In 27 the head shows the hint where the tag shows the area. Tab-500: the tag says "1 closed outline, area 50 mm2", the head says "Two sides of the outline overlap: Extrude will refuse this sketch". The other 3 are ref, ref2 and refmove.
- **Edit Sketch entered and left with nothing done:** 30 differ. The tag says "Its feature uses this sketch"; the head adds "...: Extrude will refuse this sketch".

**B1–B4:** not done (stopped).

**Runs, four threads, real/user/sys in seconds:**

| Run | Result | Seconds |
| --- | --- | --- |
| Guard alone | 2 passed | 19.42 / 28.26 / 2.74 |
| Source guards together | 25 passed | 4.85 / 3.68 / 1.11 |
| Guard rule-out | failed as meant | 4.68 real |
| A2 (a) probe as the head judges | ran | 107.74 / 106.85 / 0.67 |
| A2 (a) probe with `built_profile` | ran | 116.62 / 111.83 / 0.51 |
| Windows | 112 | 21:32 to 21:41 by `date`, in three chunks |

**Not run:** the engine's and model's whole crates, `SOLID_SKETCH_COMPARE`, `volumes.sh`, `door_tests`, `close_tests`, `part_sketch`. No code that ships was changed. The app's whole crate and the demos were not run, as the brief says.

**Head** is `183cda33` on `port1r5` (the guard only). The tree is clean and nothing of mine is running. The A2 (a) probe was copied into the tree only while it ran and taken out after.

**Needs your ruling** before Stage B:
1. Does the hint and fill class follow N-314? If so, which words replace the area line and Finish's summary on a sketch whose feature exists?
2. Is the endpoint test inside `evaluate` repaired with B1, or only listed?
