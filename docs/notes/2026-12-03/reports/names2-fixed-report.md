Can this be merged: Yes

- **Status:** “Sketch fixed where the face is now. The face has no lasting name because its body is built from triangles. It will not follow the part. Use Replace Reference when the face can be named.” For indistinguishable pieces, the reason is “this piece cannot be told from another”.
- **Panel:** “Parallel to Top, 5 mm from it; fixed, does not follow the part”. Inclined planes show their angle and distance from the origin.
- **Tree:** “Sketch 1 (fixed)”.

The original v0.22 checks are restored: create the sketch, refuse Convert with an explanation, finish and save without a part reference. The demo also draws a circle, reopens with exact geometry, verifies the sketch remains fixed, and attaches that same sketch with **Replace Reference**. Fixed sketches use file version 37. Tests cover both Loft and Sweep ends, the bent Rib cap and both indistinguishable pieces.

All release targets built. **1,870 tests passed, 0 failed, 8 ignored.** All 37 demo runs passed, including v0.15 and v0.22 three times each. All 38 recorded volumes matched. A pre-merge file-lease test hit a temporary-file collision and passed on the merged tree.

---

Architect's note (2026-12-03, 03:06). Merged as v0.33.5 without conflict; every target
compiled, tests included; nothing under `vendor/`. `demos/v0.22.sh` checks again what it
checked before the first hand-back (a sketch is made on a triangle-only body, Convert
explains its refusal, no reference is saved) and now also the words of a fixed sketch and
Replace Reference after the body is exact.

The test that failed once before the engineer's last merge,
`disk::open_tests::independent_test_processes_can_claim_the_same_document`, failed with
"File exists" in `app/src/working_files/tests.rs` (`Temp::new`): the folder is named by
the process id and a counter, a process id had come round again, and an earlier run had
left its folder behind. It is not this branch's fault and not a matter of timing. About
forty tests name a temporary folder by process id alone, and the temporary directory held
2,431 `solid-*` entries at 03:05. Given to an engineer as a repair of its own.
