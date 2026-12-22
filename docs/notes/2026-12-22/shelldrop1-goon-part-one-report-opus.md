# `shelldrop1`, the go-on of 2026-12-22, part one (the two export tests): the engineer's report (Opus), 2026-12-22

The file the engineer wrote at 02:41 before going on to part two, verbatim. Saved by the
architect at 02:48.

---

# shelldrop1, go-on part one (the two export tests): done

Worktree /Users/edwardtan/git/solid-new/.worktrees/new/agyD, branch shelldrop1.
Part one began 02:24:58 on 2026-12-22 and was finished 02:41:11 (times from `date`).

## The commit

    107f9081 export: the drilled neck Shell is exact since shelldrop1; the approximate row keeps an approximate body

It touches `app/src/export.rs` (one comment inside `mod tests`) and `app/src/export/step.rs`
(two `#[cfg(test)]` test functions and the `#[cfg(test)] mod left_out`). No other file, and
nothing outside `#[cfg(test)]` items.

## What changed

1. **New test `export::step::step_writes_the_drilled_neck_shell_exact`.** It builds the old
   document: the neck outline, Extrude 10, Hole 2 at (7, 7), its Mirror across YZ, then
   Shell 2 open at the top. It asserts that:
   - history builds the body exact;
   - the STEP file is written with 1 body, alike from the command line (`encode_step`) and
     the window (`prepare_step`), with the same records after `DATA;`;
   - the words contain no "without" and no "Left out";
   - the file reads back (`import_step`) as one body whose volume is within 1e-6 mm³ of the
     hand figure.
2. **`step_explains_an_approximate_surviving_shell_the_same_way_in_the_window_and_cli` and
   the row "an approximate body" of `left_out::WAYS`** keep an approximate body, with a Hole
   and its Mirror kept in the tree.
   - **What I chose:** the Shell first, on the plain neck stock (top picked at (12, 7)).
     Then Hole 2 down through the left chamber's floor at (7, 7, 2). Then its Mirror across
     YZ, which lands at x = -7, off the part, and is not a failure.
   - **Why it stays approximate:** the Shell is built on an all-flat stock. The kernel's
     route for that is the mitred offset (`needs_planar_mitres`), and the mitred offset
     fails on this neck. The Hole and Mirror come after the Shell, so they cannot change
     the Shell's route. Only a curved face in the stock *before* the Shell (the bore)
     switches it to the rolling offset that ad86991e makes exact.
   - Probe (model-level, `MeshEngine::build_within` with 120 s):
     - Shell then Hole then Mirror: triangles, 4097.725 mm³, reason "the exact kernel could
       not offset the shell walls inward by 2 mm", nothing omitted from history.
     - The same with the Hole from below at (7, 7, 0): identical result.
     - No Hole at all: 4104.000 mm³, triangles.
     - Hole, Mirror, then Shell: exact, 4296.001879089 mm³.
   - The words still name Part 1 and contain no "Mirror 1" and no "Shell 1". `SHELL`'s
     words are unchanged; its comment now says why the body is approximate.

## Hand figure (worked before I read the reviewer's)

- Stock section: A = 820 − π. The outline is two 20 × 20 squares plus the 10 × 2 neck, less
  the bore of radius 1. Its perimeter is P = 176 + 2π.
- Cavity: 8 deep over a floor at z = 2. Its section is B = 2·256 − 9π + 2E: each square is
  inset by 2 to 16 × 16, and the bore's wall of radius 3 is taken out.
- E is the extra area at each mouth of the neck. A wall of 2 closes the neck, and at each
  mouth the cavity reaches out to the points 2 mm from the neck's two corners. That is two
  arcs of radius 2 meeting on the centreline, 2 − √3 past the inset:
  E = 2∫₀¹(2 − √(4 − u²)) du = 4 − √3 − 2π/3 = 0.173554.
- V = 10A − 8B = **4296.001879082 mm³**.
- S = 2A + 10P + 8Q, with Q = 128 + 6π + 2(2π/3 − 2), gives 4632.855437 mm².
- Built: 4296.001879089. Read back from STEP in the test: 4296.001879087.

## Take-outs, each alone (red, then restored and green)

- **T1.** The window-and-CLI test with the Hole and Mirror put back before the Shell (the
  old premise). Count 0. Panic: `app/src/export/step.rs:505:72: called Option::unwrap() on
  a None value` — `encode_step(...).err()` is None, i.e. the STEP was written, not refused.
- **T2.** `left_out`'s row with the Hole and Mirror put back before the Shell. Count 0.
  Panic: `app/src/export.rs:435:9: 2 of 18 cells differ: an approximate body, 1 part(s): 0 |
  Exported 1 body to <place>/way4-1.step | Some(["way4-1"])`.
- **T3.** The exact test with the kernel's ad86991e reverted (`git show ad86991e | git apply
  -R`, re-applied after). Count 0. Panic: `app/src/export/step.rs:562:66: called
  Result::unwrap() on an Err value: "No exact bodies to export. Left out Part 1: approximate:
  the exact kernel could not offset the shell walls inward by 2 mm"`.
- **T4.** The exact test's hand figure with square mouths (E = 0). Count 0. Panic:
  `app/src/export/step.rs:584:9: read back 4296.001879086893 mm3, the hand figure
  4298.778744522568`.

After each, `cmp` against the saved file printed RESTORED. `git status --short` was clean
before the commit, apart from the two edited files.

## Runs (CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4, --release --offline)

| Run | Start | Count read | Exit | Passed | Failed | Ignored | Seconds |
|---|---|---|---|---|---|---|---|
| Model probe of the four candidate documents (temporary test file, removed) | 02:26:20 | – | 0 | 1 | 0 | 0 | 4 |
| App `export::` (before the commit) | 02:27:39 | 0 | 0 | 26 | 0 | 0 | 65 |
| App `export::` + `mass_properties::` on 107f9081 | 02:31:39 | 0 | 0 | 65 (26 export, 39 mass_properties) | 0 | 0 | 572 |

The take-out runs are listed above; each was a single filtered app test, at count 0.

Not run in part one: the app's whole crate, the guards (they come with part two's runs) and
the demos. No window was opened. Nothing of mine is running.
