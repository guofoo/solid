Can this be merged: Yes. The only merge conflict with `main` is still CHANGELOG.md.

Commit 430a3cf moves Recent onto its own thread. Shutdown waits only for the recovery worker. A Recent update still waiting when Solid ends is dropped.

Both new tests use another process holding `recent.lock` for 20 s, and both failed on the old code first:
- `a_held_recent_list_does_not_delay_a_recovery_copy`: the copy still appears at once.
- `quit_of_a_saved_document_does_not_wait_for_a_held_recent_list`: Quit returns while the holder is still alive.

`shutdown_waits_for_the_last_recovery_copy…` now holds the recovery worker itself, with a 4 s Discard queued ahead of the final copy. It still fails against a 3 s wait.

Tests join the Recent thread before deleting their folders. The app never joins it.

`demos/v0.29.sh` passes. Full suite: 1497 passed, 0 failed.
