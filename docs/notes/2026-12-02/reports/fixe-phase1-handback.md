# The repairs for review E, first phase: hand-back of branch `fixe` (2026-12-02, about 14:50)

By a Claude engineer (Opus). This is the architect's record of the engineer's report, which
was delivered as a message. The brief is `rulings/fixe-brief.md`.

**Phase 1 can be merged: Yes.** Seven commits, `26d6124..232fb3d`. On a release build all
thirty demo scripts passed and the whole suite passed (79 suites). No demo script changed.

1. **A copy that changes nothing leaves the part as it was (S3).** The fault was already in
   v0.30.5: a probe in a scratch worktree of v0.30.5 failed the same way, with the kernel's
   "mirror: topology::edgeuse::p2". It is a failure of the kernel, not of the allowance on
   volumes. The Through All cutter stands 0.00012 mm out past the underside, so it and its
   mirror image overlap by a sliver, and the kernel cannot join the two into one cutter. When
   that join fails, the exact build now tries again by combining the part with each copy in
   turn; every acceptance check still runs. The bracket's Cut 1 mirrored about the underside:
   exact, 94,200.39849 mm3, the same as before the mirror (it was approximate at 94,204.050).
   Tests in `crates/model/tests/patterns.rs`. Neighbours on the bracket, all exact: a mirror
   about a plane, about a picked underside or top face, patterns through either face. On a
   box, all exact: contact along an edge, a boss inside the part, a boss flush on another. A
   slot's copy that meets the first slot along a line still cannot be verified and stays
   approximate with its reason.
2. **"Pieces that do not touch" only of pieces the repeat made (S1).** The engine warns only
   when the result has more pieces than the stock had. Tests: one in the engine's `tests.rs`,
   the reviewer's probe in `app/src/patterns/tests.rs`, and a case with a loose copy.
   Combine's "The bodies do not touch" follows the same rule.
3. **A step too small is refused (S5).** A Sketch Row, a Linear and a Circular Pattern refuse a
   step below 0.000001 mm (or 0.000001 degrees between copies), in words, when a pattern is
   made or edited. Files that already have one still open. A Sketch Ring needs no check: it
   always spreads its copies over the full turn.
4. **A sketch is shown while its feature has failed or waits (S4),** including the Cut or the
   Union that Extrude makes, and is hidden again when the feature builds. Test in
   `app/src/features.rs`.
5. **Test clocks (F1) in the files other than `main.rs`,** and the viewport's warning: done.

Files changed: engine (`exact.rs`, `exact/recipe.rs`, `exact/names.rs`, `combination.rs`,
`mesh_engine.rs`, `lib.rs`, `sketch/solver/accuracy.rs`, `tests.rs`), model
(`document/patterns.rs`, `sketch/copies/pattern.rs`, two test files), app (`features.rs`,
`patterns.rs`, three test files, `field_choices.rs`, `disk/window_tests.rs`),
`crates/viewport/src/view.rs`, `CHANGELOG.md`.

Not done: a check of S3 on the hidden window. Left for phase 2: the waits in the tests that
were in `main.rs` and the test that reads the sources; rulings 6 and 7; the `recent_worker`
warning. A hold of 4 s in `working_files/tests.rs:577` is not on the review's list and needs
repairing or a place on that test's list of allowed places.
