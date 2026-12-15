# editwait1: the merge (message to the same Opus engineer), 2026-12-15

Review BH's fourth read is in: **not clean, by the same class**, and decision **N-373**
(the last row of `/Users/edwardtan/git/solid-new/docs/DECISIONS.md` in the main
checkout) uses N-360's trigger. Read N-373 first, then the report:
`/Users/edwardtan/git/solid-new/docs/notes/2026-12-15/review-bh-editwait1-fourth-read-report.md`.

In short: everything you closed in rounds 4 and 4b held, byte for byte and under every
take-out. The read found two more pieces of state that a refusal does not put back (the
label the view remembers for a double click; `forget_tap` called for a refused key with
no press to forget) and one loss by the remote's `ui type` alone. **There is no fifth
round. Nothing in the gate's code changes again on this branch: do not repair the three
findings.** The branch merges as it stands, with the findings listed, because `main`
without it writes edits on a pose the part was not built from (N-323).

    work in:  /Users/edwardtan/git/solid-new/.worktrees/new/trialC   (branch `trial/editwait1-port`, head `84242704`)

## What to do

1. **Merge `main`** (`git merge main`). `main` now holds `barfit4` (the status bar's
   words: `app/src/main.rs`, `refresh.rs`, `fields.rs`, `sketch_ui.rs`, `picks.rs`,
   `selection.rs`, `state.rs`, `health.rs`, `object_list.rs`, new tables under
   `app/src/refresh/tests/` and `app/src/finish/`). `git merge-tree` shows no textual
   conflict; what may not compile or may go red is where `barfit4`'s code or tests meet
   yours: a caller of `commit_fields` written against its old `bool` (as `rectsize1`'s
   were in round 4b), a new caller that the guard's table does not list, a status that
   `barfit4` now keeps or ends at the next input where your refusal writes the bar.
   Resolve each so that **no side's test is dropped or weakened** (decision N-069), and
   say what you resolved and why. If a resolution would change what the gate refuses or
   what the bar says after a refusal, stop and report it before making it.
2. **The changelog.** The pieces of both sides stand under "v0.34.6 (in work,
   untagged)" and no line of `main` is lost. Under "Still open in Edit Sketch while the
   part's edges are being checked" add the three findings in plain words a person can
   act on, for example:
   - a click or a key that is refused during the check can change which later click
     counts as a double click: a dimension's Value box can open on a single click, or
     need one click more; nothing is written until you type into the box you see;
   - text put into a field by an accessibility "set value" while Undo has the focus can
     be replaced by the old value when the check answers; typing at the keyboard keeps
     it.
   And one line that the design is being replaced (decision N-373), in the changelog's
   own voice.
3. **The record in the source** (comments and the guard's table only, no behaviour):
   the guard's claim that no field with choices is a sketch's is false
   (`field_choices.rs`: a sketch's axis measure and round measure have choices; opening
   asks about an old draft and choosing makes a new Return that the inner check holds):
   say what is true. The table names `execute_command` for `enter_save_field`; it is
   reached from `dispatch_command`.
4. **Runs on the merged tree, at your final head.** Each with
   `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, as tasks you can stop:
   - the build (`cargo build --release --offline -p solid -p solid-remote-client`);
   - the gate's tests and the sources (`cargo test --release --offline -p solid --bin solid -- edit_gate:: tests::sources::`);
   - the bar's tables (`-- bar_answers:: bar_fit:: bar_history:: finish::reach_table::`);
   - sizes (`-- fields::tests::size dimension_edit::`);
   - the view's crate (`cargo test --release --offline -p solid-viewport`);
   - the source guards (`-- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
   - **the app's whole crate, once** (`cargo test --release --offline -p solid --no-fail-fast`): the run decision N-342 asks for before I merge;
   - `tools/gate/demos.sh` and `tools/gate/volumes.sh`.
   A red test is reported as red with its output; do not change a test to make it pass
   without saying which and why.

The rules of your brief hold (`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`;
its last rule is new since your round: read a value from the window whole with the
node's `json=1` form). No hidden window is needed for this merge; if you start one, it
is hidden, with a file path and private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`, and
ended with `quit`.

## Hand back

Your last message is the report, in full: the head and the commits (the merge named);
every place where the two sides met and what you did there; the changelog's new lines
as they read; each run's command, passed, failed, ignored, seconds; what you did not
run; the tree clean and nothing of yours running.
