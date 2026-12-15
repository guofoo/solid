# chainsay1 on the merged tree: the short run (message to its engineer, 2026-12-14)

Your branch `chainsay1` (`043147d8`) was read clean by review BJ (decision N-351), and the
port to the updated platform is merged into `main` (`0ff26606`, decision N-354). Your
branch's whole run of the app's crate was made on `main` of the old platform, so before it
merges it takes `main` in a trial on the new one and runs a short set there (decision
N-353, point 2). I made that trial. You run it.

## Where

- Worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/reviewP` (a worktree under
  `.worktrees/new/` builds against the platform as updated on 2026-12-10). Work there,
  not in `.worktrees/fixhist`.
- Branch `trial/chainsay1-port`, commit `d04536fa`: `main` after the port with
  `chainsay1` merged. The merge was automatic. The one place both sides had touched is
  `crates/engine/src/exact/recipe.rs` (the `FinishRun` pushed in `lower`, now with your
  `length`). Outside the changelog the trial's change against `main` is your 18 files.
- The changelog: your piece now stands under "v0.34.6 (in work, untagged)". I changed
  three sentences as review BJ's section 8 asks
  (`docs/notes/2026-12-14/review-bj-chainsay1.md`) and listed two of its notes as still
  open. Read the piece and tell me if any sentence is untrue of the build.

## What to run

Every cargo command and both scripts with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`,
offline, from that worktree.

1. `cargo build --release --offline -p solid -p solid-remote-client`
2. Your own tables and the tests you changed, by the names you used at stage 2: the 96
   cells of `finish::reach_table`, `edge_edit`, `bar_fit` in the app's crate, and the
   model's `fillet_runs_on`.
3. The guards that read the sources:
   `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
4. `tools/gate/volumes.sh` (39 bodies, all as recorded).
5. `tools/gate/demos.sh` (all 34).
6. One replay by hand on a hidden window of the built binary: the lug, one vertical edge
   picked for Fillet. The panel before Return (7 edges, 141.115 mm in all), the receipt
   after it, the row, and the volume in Properties (17344.726 mm³).

Do not run the app's whole crate: the whole workspace runs once on the merged tree
before the next tag (N-353, point 3).

## If something fails

No source change is expected. If a step fails, find which side it comes from (your
change, the port, or the two together) and stop there: report it with the output. The
one exception is a change needed only for the trial to compile against the port's code;
make that as a commit of its own on `trial/chainsay1-port` and say so. Nothing else is
committed, and `main` and `chainsay1` are not touched.

## Rules

`.worktrees/keep/common-rules.md` holds as before: the app is started only hidden
(`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, private `SOLID_DATA_DIR` and
`SOLID_LOCK_DIR`) and stopped with the remote client's `quit`; the binary has no
`--help` and any unknown flag opens a real window; no short bare word as a command
(the shell has about 550 aliases); a run of more than a minute is started as a task you
can stop.

## Hand back

For each step: the command, passed, failed and ignored (or the script's last line), the
seconds; the commit it ran on; the words and figures of step 6; whatever you did not run.
