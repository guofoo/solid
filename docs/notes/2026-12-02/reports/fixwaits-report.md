Can this be merged: Yes. `main` is merged into `fixwaits` in merge commit 8da6502, and `fixwaits` now merges into `main` without conflicts.

`app/src/main.rs`: kept both new `App` fields. A window close during a Save now waits for the write and says so. Their close prompt sent it through a check that refused it with "Saving ...". After the Save, a Close goes back through their prompt check; a Quit through the old one. No test was changed.
- Close prompt, Do Not Save: a discard, as before.
- Close prompt, Save: closes once the write is confirmed, as before.
- Quit during a Save: held with my message.
- Second Quit: ends at once and keeps the recovery copy.

`CHANGELOG.md`: my two bullets are under v0.30.6. The separate "Fix release" heading is removed.

Release build: `demos/v0.29.sh`, `v0.19.sh` and `v0.1.1-checks.sh` passed. Full suite: 1525 passed, 0 failed. Four processes at once, three rounds: 12 of 12 passed.

## The merge with the close prompt (about 12:25), from the engineer's last message

Merge commit `8da6502` brings `main` into `fixwaits`. In `app/src/main.rs` both new `App` fields
are kept. One change goes beyond the conflicting lines: a window's close during a Save now
waits for the write and says so (the close prompt used to refuse it with "Saving ..."); after
the Save, a Close goes through the close prompt and a Quit through the existing quit check. No
test of either side was changed: Save in the close prompt closes once the write is confirmed;
Do Not Save is a discard; a Quit during a Save is held; a second Quit ends at once and keeps
the recovery copy. Release build: `demos/v0.29.sh`, `v0.19.sh` and `v0.1.1-checks.sh` pass; the
whole suite 1,525 passed, 0 failed; the `app` test binary in four processes at once, three
rounds, 12 of 12.
