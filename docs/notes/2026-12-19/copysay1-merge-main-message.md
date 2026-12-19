# copysay1: round 6 is taken; merge `main` into the branch before the sixth read (message to the engineer), 2026-12-19 (decision N-488)

Round 6 (`cfb10d7c`) is taken as handed back: the withdrawal, the cause
found at the removal, the one addition N-454 allowed, three take-outs on
content, the model's whole crate. Thank you for the table of sides; it is
what the ruling asked for and it settled which branch of it applied.

## One more job before the sixth read: `main` has moved

Today at 00:16 `finishsay1` merged into `main` (`2e3a543d`, decision
N-484 in `docs/DECISIONS.md` of the main checkout,
`/Users/edwardtan/git/solid-new`, read only): the status bar's wording
and the Finish answers. `copysay1` no longer merges without conflict, and
the sixth read must be of the merged head. Merge `main` (as it stands
when you start) into `copysay1` in your worktree.

### The other side, described

`git merge main` shows two files in conflict, three places:
`app/src/patterns.rs` (1) and `app/src/patterns/tests.rs` (2). Four more
merge by themselves: `CHANGELOG.md`, `app/src/combine.rs`,
`crates/engine/tests/exact.rs`,
`crates/model/src/document/sketch/references.rs` (which your round 6
changed): read what git did in each.

What `main`'s side is, as I read the three places (its author's words:
`docs/notes/2026-12-18/finishsay1-stage2-handback-codex.md`,
`finishsay1-stage2b-handback-codex.md`, and its changelog entry):

- In `patterns.rs`, the sentences for a copy that is left out were
  rebuilt around `main`'s own maker of a copy's name, `copy_words` (the
  function your branch deleted under N-395): a copy that lands in an
  earlier entry's cut names that entry through a new `entry_name` ("the
  seed by its own name, a copy as `copy_words` names it"), and a Hole's
  copy with a point description reads "At <the copy>, <the drill>
  <the reason>".
- In `patterns/tests.rs`, the receipt's own words changed ("5 copies of
  Hole 1 (full circle)") where yours changed the copies' names in the
  same assertion ("Copy 2 lands where ..." for "The copy turned 60°
  lands where ..."); and `main` added helpers for the creation sentences
  of N-428 (`cylinder_spacing_words`, `sweep_receipts`) where yours has
  other lines.

### The ruling

1. **N-395 stands: one maker names a copy in every sentence the program
   says about one.** `main`'s `copy_words` does not come back. Its new
   callers (`entry_name`, the "At ..." sentence, anything else that came
   with `main`) take the copy's name from the one maker. No demo and no
   line of the README says "the copy turned"; I looked.
2. **Everything else in `main`'s sentences is `main`'s and stays
   whole:** "(full circle)" and the other words of the receipts, the
   sentence for a copy in an earlier entry's cut, the drill's words, the
   creation sentences of N-428, and their helpers.
3. **An expectation where the two meet is written by hand with both**
   (the receipt as `main` has it, the copy named by the one maker), and
   each is named in the hand-back with its law. No test dropped (N-069).
4. Your guard that reads for the word and not one spelling
   (`tests::sources::copy_words::`) must hold on the merged tree
   unchanged; if `main` brought a new place that makes a copy's name,
   it is repaired by rule 1, not entered as an exception.
5. **If a table of `main`'s and a table of yours cannot both be green
   under 1 to 4, stop and report** the cell, the side it fails on and
   what would pass it.

### No test dropped

The names of every function under `#[test]` in `app/`, `crates/` and
`tools/` on `main`, on `cfb10d7c` and on your merged head: every name on
either side is on the merged head. The three counts and any missing name
in the hand-back.

### Runs (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`; offline; release; one heavy run at a time)

- `cargo test --release --offline -p solid -- patterns:: dimensions:: finish:: combine::tests:: history:: edge_edit:: tests::sources:: refresh:: file_commands:: working_files:: visit::`
  (your modules and `main`'s side's);
- the seven guards
  (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
- `cargo test --release --offline -p solid-engine --test exact`, and the
  engine's tests of the maker;
- `cargo test --release --offline -p solid-model --test copykept`, and
  the model's tests that read `sketch/references.rs` (name them);
- `cargo build --release --offline -p solid -p solid-remote-client`,
  `tools/gate/demos.sh`;
- your 30 final window readings (`measure.py final`) again, on the
  merged head.

Not yours: the model's and the app's whole crates on the merged tree and
the volumes (mine, on the node, after the read).

### Hand back

`report-merge-main.md` in your folder and your last message the same
text: the three places with what stands in each and under which rule;
what git merged by itself that you changed, if anything; each changed
expectation with before, after and its law; the three counts of test
names; the runs (exit, passed, failed, ignored, seconds); the 30
readings; anything you stopped on; what you did not run;
`git status --short` (empty). Times from `date`.

As before: the app's binary has no `--help` (a bare `solid`,
`solid --help` or an unknown flag opens a real window on the owner's
screen); hidden private windows only, each ended with the remote
client's `quit`; never Save As or an export; never a bare `patch`; never
`kill` or `pkill` a window; commit on your branch; write nowhere outside
your worktree and your folder.
