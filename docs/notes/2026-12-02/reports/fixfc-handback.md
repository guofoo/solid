# The held Quit, the table of volumes' comparison, and a self-running test (review F): hand-back of branch `fixfc` (2026-12-02, about 18:04)

By a Claude engineer (Opus). This is the architect's record of the engineer's report, which
was delivered as a message. The brief is `rulings/fixfc-brief.md`.

**Can this be merged: Yes.** Commits `de6067d`, `92ab9d9`, `0426caf`. On a release build all
31 demo scripts pass, the whole suite passes (1,641 passed, 0 failed, 6 ignored), and
`tools/gate/volumes.sh` twice gives "32 bodies compared, 0 not compared, all as recorded".

- **The table of volumes (finding 10).** The comparison is a function of its own. Any line
  that changed is a difference. The only body left out is one recorded as "ran out of time"
  that still runs out. Thirteen `comparator::*` tests in `crates/model/tests/volumes.rs`;
  five of the cases failed first. The table was not written anew.
- **The self-running test (finding 11).** `sketch_parity.rs` uses the child-run helper; the
  probe is kept as `the_child_check_fails_when_the_child_runs_nothing`. Every other caller
  of `current_exe` already uses the helper, or starts a child that holds a lock and fails
  if it ends early.
- **The held Quit (finding 1).** The probe and nine neighbours are in
  `working_files/tests.rs`; both window cases were checked on the real window. What a person
  reads at a held Quit:
  - the copy written: "Saving ... Solid will close when the file is written. Your changes
    are in the recovery copy. Quit again to close without waiting";
  - the copy failed: "... Could not write the recovery copy: Permission denied (os error
    13). Quitting now loses the changes since the last Save. Quit again to close without
    waiting" (the ending becomes "since the last recovery copy" or "this document, which has
    never been saved" where that is true);
  - the copy not written yet: "Writing the recovery copy ...". A second Quit then waits for
    that one write; if it fails, Solid stays open and shows the failure.
- "Saved", "Exported" and "competing file was kept" are each shown only after a confirmed
  write; nothing else needed changing.

Files: `volumes.rs`, `volumes.sh`, `sketch_parity.rs`, `working_files.rs` and its tests,
`file_commands.rs` and its tests, `refresh.rs`, `state.rs`, `recovery.rs`, `CHANGELOG.md`.

Not done: a full disk was not tried. The case where the recovery writer stops is tested with
a stand-in thread, not a real crash.
