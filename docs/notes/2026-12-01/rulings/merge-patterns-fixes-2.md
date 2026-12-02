Thank you: removing the retained recipe outright was the right way to do it, and the
reviewer's file opens. One step is left before I can merge `v011`: `main` has moved, and your
branch conflicts with it in `app/src/main.rs` and `app/src/finish/tests.rs`.

`main` now holds, on top of `v0.14`, the STL writer's two fixes and the view engineer's two
rounds. The view engineer's side, so that you know what you are merging with:

- **The properties panel holds still.** Sizes, mass properties and the build state have fixed
  rows of their own (widget ids `readouts`, `build_state`, `centre_slot`); "building",
  "updating...", "(checking exact geometry)" and a failure's reason go in the third row; the
  volume-reading demo scripts wait for that row to clear before they accept a value.
- **A measurement is worked out again** on the body that replaces the one it was taken on;
  **a click on a body between an edit and its next picture is kept** and applied when the
  picture arrives ("Picked on the displayed body. Updating the pick when the body rebuilds");
  Hole says "Hole needs a selected flat face. Click the face, then press Hole" for a body
  selected without a face; **Escape cancels a Move or Rotate drag** ("Move cancelled").
- **Only a person's action disarms a discard confirmation**: build and replacement failures,
  STL preparation and worker retries no longer clear it; a worker retry resumes the original
  command.
- **Selecting a Hole never scans its input on the UI thread**: cached and newly delivered
  inputs both get their face coordinates from the replacement worker; duplicate refreshes
  share a job; a reply for an old selection, revision or input mesh is ignored.

Please `git merge main` into `v011` and resolve, keeping both sides' behaviour (their tests
must pass unchanged, as must yours). Where both of you changed how a failed feature, a
pending command or the Hole panel is refreshed, keep one mechanism and say which. Then the
release build, the whole suite, and every script in `demos/` on the release build.

Two engineers, you among them, have now seen `demos/v0.6.sh` fail once and pass on the rerun
with the flange reading "about 77783 mm3". I take that to be the exact build running past its
five-second deadline while the machine was busy, and the kernel engineer will get it. If you
see it again, keep the app's log and the measure block's reason line and put them in your
report; do not rerun until it passes and call that a pass.

Report (final message): can `v011` be merged, yes or no; what conflicted and how you resolved
each; the test and demo results. Do not paste source.
