Your "No" is the right answer and the right reason. `fixes3` passed everything on the base I
gave you; `main` moved under it when v0.29 "Nothing lost" (recovery copies, Recent) landed.
The enclosure's timing settles the question I had: 2.84 s before the Shell's new checks and
2.69 s with them. Thank you.

## The fourth pass, on the same branch

Stay on `fixes3`.

1. `git merge main` (it is at `85cc4d5` or a little after: v0.29, and status lines). Two
   files conflict, as you found: `CHANGELOG.md` and `app/src/main.rs`. The ruling for Save
   during shutdown is the one you wrote, and I make it the rule: **a successful Save
   acknowledges the saved revision first, and only then is its recovery copy retired; a
   write that fails, a worker that panics and a reply that never comes each leave the
   recovery copy where it is.** The same for every path that retires a recovery copy (Save,
   Save As, a confirmed discard on New, Open, Import, Reload and Quit): none of them may
   retire it on anything but a confirmed outcome. v0.29's hand-back is in
   `DIR/handbacks/v029.md`; `fixworkers`' is there too. Tests for each of the three failures
   on the shutdown path, on the merged branch.
2. `git merge fixsketch`: its hand-back arrived five minutes after you looked, and is in
   `DIR/handbacks/fixsketch.md` (Trim leaves a converted edge whole; a sketch's cached state
   bound to the solver's inputs; a row along a line that folded at 127°; names of undo
   steps; a test that saves and reopens after every kind of sketch edit). It shares
   `crates/model/src/document/sketch.rs` and `crates/model/tests/part_references.rs` with
   your `fixes1`: keep the open-outline checks and both sides' tests.
3. Then each of these if and only if its hand-back file is in `DIR/handbacks/` when you get
   to it: `fixribs.md`, `fiximport.md`. Whatever is not there stays for a fifth pass.

The rule is the same: no test of either side deleted, weakened or ignored; two repairs that
cannot both hold come back to me.

## Then

- The changelog's v0.30.3 entry grown to cover what you merged, v0.29's entry kept below it
  in landing order.
- On a release build of `fixes3`: every `demos/*.sh` once (thirty now, with `v0.29.sh`),
  `cargo test --release --offline --no-fail-fast`, the model suite with
  `SOLID_SKETCH_COMPARE=1`. `CARGO_BUILD_JOBS=4`.
- Before you start the checks, look at `main` once more (`git log -1 main`); if it has
  moved again, merge it first, so that what you check is what I can merge.
- Hand back in your last message and in `DIR/report-fixes3b.md`, **leading with "Can this
  be merged: Yes" or "No"**, in the form of your others.

The environment rules are the ones you were given. Commit on `fixes3` only.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/fixdoc
