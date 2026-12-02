Can this be merged: Yes. `fixwaits` has six commits on `main` at 0e9e241. Against today's `main`, only CHANGELOG.md conflicts: both sides added an entry at the top. Keep both, with the fix-release heading first.

**Quit during a Save.** A Quit or Close during a Save is now held. The status says "Saving ... Solid will close when the file is written. Quit again to close without waiting". Solid closes once the write is confirmed. A failed Save stays open and says so. At shutdown, the wait for a Save ends only on a confirmed write or a writer that has ended, not after 3 s. A second request ends Solid at once and keeps the recovery copy.
Test: `final_shutdown_waits_for_an_unacknowledged_save`. Holding the writer for 4 s made it fail against the old wait.

**Recent.** An update now waits for the lock off the UI thread, while the holder lives. A list that can't be written at all is reported once.
Tests: `an_update_waits_while_another_writer_holds_the_list_and_is_applied` (it failed with WouldBlock first) and `a_recent_list_that_cannot_be_written…`.

**Also repaired, each with a test that failed first:**
- the 2 s wait for the registry gate (Open and Save);
- the 3 s wait for the recovery worker at shutdown;
- the 150 ms wait in Open Recovered.

**Reported, not changed:**
- the latency probe drops its mark after 3 s (`sketch_timing.rs:53`);
- the 50 ms remote `crash` timer;
- a dead recovery worker is only noticed on the 3 s tick.

**Checks, on a release build:**
- `demos/v0.29.sh`, `v0.19.sh` and `v0.1.1-checks.sh` passed.
- Suite: 1495 passed, 0 failed, 5 ignored.
- App test binary (under `target/release/build/solid/…/out/`, not `deps/`), four processes at once, three rounds: 12 of 12 passed at load up to 45. The tests make their own data and lock folders, so I set none.
- Hidden-window probes passed; every app exited.

**Files:** `app/src/{main,recent,recovery,disk,working_files}.rs`, two test files, `CHANGELOG.md`.

**To know:**
- A stuck live copy holding the gate now holds up Open and Save with no time limit, as N-078 asks.
- Shutdown waits for the recovery worker without a message.
- Quit during an Open is still refused, not held.

Logs: `waits/` in the scratch folder.
