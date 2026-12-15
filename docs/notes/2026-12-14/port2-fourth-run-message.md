# port2, the fourth run (to the engineer of the branch), 2026-12-14

You were right to stop. The ruling is decision N-347 in
`/Users/edwardtan/git/solid-new/docs/DECISIONS.md`. This run is short: take `main`, apply
the ruling, run what it touches, hand back. The whole runs are the review's this time.

    worktree: /Users/edwardtan/git/solid-new/.worktrees/new/port1   (branch `port2`, head `877cd941`)
    old-platform answers: /Users/edwardtan/git/solid-new/.worktrees/v015, lent as before (detach it at `main`'s head; leave it clean)
    report: the same `report.md`, a part headed "Fourth run"; files under `fourth/`

## The ruling (N-347)

**A figure that says "about" is held to its own law, not to the old platform's digits.**
A body of triangles is meshed by the platform, and the platform's update changed the
mesh. On both builds every such figure must be true to its last digit shown (the law of
`the_volume_the_window_writes_for_a_body_of_triangles_is_true_to_its_last_digit`, which
66 cells pass on both); on the port it may show fewer digits where the mesh gives a
wider error, and where the error leaves no digit it says "volume unavailable", which is
N-331's rule doing what it says. An exact body stays the same to the digit: the 39
volumes, the as-tag tables and the released bytes are not touched by this ruling, and a
difference there still stops the work.

So:
1. The cell "a cone shelled 0.3, x0.1" joins the kept faults of the platform's mesh, by
   name, held to what it is written as now (no figure: "volume unavailable"), so that a
   second cell losing its figure, or this one getting it back, fails the test. The test
   reads "unavailable" as an answer only where that list says so; it does not learn to
   pass a missing figure anywhere else. `KEPT_FAULTS` today pairs a name with a step:
   extend it as little as that needs, in the test and in the engine's twin table
   (`crates/engine/tests/common/facet_cases.rs`, `facet_table.rs`).
2. The other seven cells whose rounded figure differs (your `hollow.csv`: the cones and
   the ball shelled 1 and the torus shelled 2 at x10, the cones at x0.1 and x1) pass the
   law on both builds: nothing to change. If one of them is in `KEPT_FAULTS` or
   `KNOWN_COARSE` at a step that no longer matches, say so.
3. **Say what changed in the platform**, in a paragraph of the hand-back: which crate
   meshes a shelled cone here, and what in the owner's update of 2026-12-10 made its error
   three to nine times wider on cones (a tolerance, a count of segments, an algorithm), by
   reading the two checkouts' history. Read only: nothing under `../mp` or `.worktrees/mp*`
   is changed.
4. The changelog's paragraph of the port says what a person sees: on the updated platform
   the "about" figures of shelled cones, and of a few shelled balls and tori at large
   sizes, keep one digit fewer; one body of 0.29 mm³ reads "volume unavailable" where it
   read "about 0.3 mm3"; every figure shown is true to its last digit; exact bodies are
   the same to the digit.

## Take `main` first

`git merge main` (its head now holds `finishtie1`, which changes which edge a failed
finish names, in `crates/engine/src/exact/finish_width.rs` and `recipe.rs`; and
`mainred1`, tests only, which repairs the guard that failed for you and a recorded line
of `approx1`). In the changelog keep both sides, your paragraph at the top of the newest
entry as before. A conflict with substance in `recipe.rs` or `names.rs`: stop and tell me
with both sides.

`finishtie1` moved two cells of `crates/model/tests/refgone/cells.txt` on purpose and
added `crates/model/tests/finish_ties.rs`. Under N-336 an as-tag row that `main` moved on
purpose takes `main`'s answer, made on the old platform in `.worktrees/v015`, and is
listed with the tag's value, `main`'s and the piece. Say which rows, if any.

## Runs (release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, each long one a task you can stop)

- The app's `mass_properties` tests and the engine's `facet_table`; put-back: the kept
  cell taken off the list, the test fails as it did in your third run.
- The guards that read the sources:
  `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `cargo test --release --offline -p solid -- refresh::tests::approx1`
- The model's `builds_as_tag`, `follows_as_tag`, `read_as_tag`, `finish_ties`, `refgone`,
  `refsay`; the engine's whole crate; `solver_bits`.
- `tools/gate/volumes.sh`.
- **Not run by you this time:** the model's and the app's whole crates, the facade, the
  demos, the comparison. The review runs them on your head (decision N-342), so hand
  back as soon as the list above is green.

## The hand-back

At most 300 words, and the "Fourth run" part of `report.md`: the head; the merge (what
conflicted); the ruling as built (the list's new form, the put-back); the paragraph on
the platform's mesh; the rows that took `main`'s answer; the runs with counts and
seconds; what was not run; both trees clean and nothing of yours running. The house rules
bind you as before; two lines were added to them today
(`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`, at its end: the app's
source guards; the demo scripts run as they stand; and a third on this shell's aliases:
never a short bare word as a command or a helper's name).
