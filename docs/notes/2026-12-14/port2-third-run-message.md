# port2, third run: take `main`, then the whole runs (to the engineer of `port2`), 2026-12-14

Both stages are accepted as handed back at `a8ed0fd7` (decision N-336 in
`/Users/edwardtan/git/solid-new/docs/DECISIONS.md`; I read the branch's changes outside
tests myself: they are what N-325 ruled and nothing else). Before a reviewer reads it,
the branch takes `main`, which has moved. Same branch (`port2`), same worktree
(`.worktrees/new/port1`), same report folder, same rules; nothing more under `vendor/`.

## 1. The merge

`main` took four branches since your base: `chamferend1` (two lines of the facade's
`tess.rs`, a model table), `relzero1` (the model, the engine and the app), `barfit2` and
`barfit3` (the app's status bar). I made the merge as a trial: only `CHANGELOG.md`
conflicted and it keeps both sides. Take it as it is:

    git merge --ff-only 877cd941        # branch `trial/port2`; parents a8ed0fd7 and main's 2ff45769

(The changelog's paragraph of the port stays where it is for now; it moves under the
version after v0.34.5 when the port really merges, and that is mine to do.)

## 2. The other side: `relzero1` (decision N-331)

On the tag, Release Reference on a converted edge of a part that had changed made the
dimension drive the line back at its old length (45 mm where 100 was shown), and Replace
Reference left it reading 45; `relzero1` repaired both on purpose: the release now takes
the solved pose's points, curves and constraints (`Sketch::take_part_pose` in
`crates/model/src/document/sketch/references.rs`), `sketch_miss` skips a sketch that
follows a part, the engine measures a radius or a diameter on an arc and carries the
projection's miss to the mesh, and Properties says "volume unavailable" where it said
"volume 0 mm3". Its table is `crates/model/tests/release_reference.rs` (128 cells).

Several rows of your `follows_as_tag` are exactly that ground: a part widened to 50, then
the reference released, with the released file compared with the tag's bytes. I expect
some of them to differ now, by `relzero1`'s design. **The rule (N-336):**

- **The port's reference is `main` built on the old platform.** The tag stood for it only
  while `main` had not moved. A row whose answer `main` has changed on purpose takes
  `main`'s answer, made by running that same row on `main` on the old platform:
  `/Users/edwardtan/git/solid-new/.worktrees/v015` is yours again for that (detach it at
  `main`'s head, build and run there only what makes those answers, leave it clean). No
  expected value is taken from the port's own output.
- Each such row is listed: the tag's value, `main`'s, and the piece of `main` that moved
  it (name the decision). Its test says in a comment that it holds `main`'s answer and why.
- **A row where the port's merged tree and old-platform `main` differ is a finding: stop
  and report it** with both values. So is a test of `main`'s that passes there and fails
  here (but for the two cone cells, N-327).

## 3. The runs on the merged head

Serial, release, offline, four threads, each output in a file with `date` before and
after; go on to the next whatever the last showed:

1. the app and the remote client build;
2. `solver_bits`, and the engine's whole crate;
3. the model's whole crate, plain (not the comparison run);
4. **the app's whole crate** (`cargo test --release --offline -p solid --no-fail-fast`;
   about an hour and a half). It has never been run on this platform for `port2`, and
   the app's text is measured by tests (`refresh::tests::bar_fit`, `bar_history`): a
   failure there may be the platform's fonts or layout, and is reported with the cell and
   the two values, not repaired;
5. the facade's crate **by package**: `cargo test --release --offline -p makepad-csg-brep-model --no-fail-fast`.
   My brief gave you `--manifest-path`, which was wrong (it finds the outer workspace);
   say whether the package form runs in this worktree, so that the copy in your report
   folder is not the only way the suite has been run;
6. `tools/gate/volumes.sh` and `tools/gate/demos.sh` (all 34).

For a failure: its name and lines; once more alone; then the same test on `main` in
`.worktrees/v015` before any search for a cause.

## 4. Two sentences for the reviewer

What `SOLID_SKETCH_COMPARE=1` compares with what (your 106,114 comparisons), and one
way it can be made to fail.

## The hand-back

`report.md` continued under a heading for the third run, and its substance as your last
message, at most 400 words: the head; the rows that moved (tag, `main`, the piece); any
finding; the runs with counts and seconds beside `main`'s counts from
`docs/notes/2026-12-14/whole1-report-codex.md` where they can be compared; what you did
not run; both worktrees clean, every hidden window ended with the remote client's `quit`
and seen gone, nothing of yours running.
