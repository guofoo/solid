**Can this be merged?** Yes, after independent review on N-187’s platform. The tree is clean. No app remains running.

**Commits** — `0dd9eec8` merged main, `24e03108` tested panel inputs, `ce29273b` checked notices at each take, `d831e53d` added D’s question, `88731d56` updated the changelog, and `988cc161` renamed the lost-pick fixture.

Both earlier merges preserved both sides’ tests. A prospective merge with `2c933098` preserves v0.34.2 byte-for-byte and adds 42 lines under v0.34.3.

**Rule-outs** — AJ’s diff applied cleanly to a private `24e03108` copy. It compiled. All nine panel tests failed across both placements, sketch U/V, section Offset, flat and edge Hole replies and refreshes, and radial fields before and after the guide.

On `d831e53d`, 14 focused tests passed. Removing deduplication repeated the selected Hole count. Raising the limit or delaying Union warnings failed both overflow cases. Dropping repeat warnings failed the Mirror case. `STATUS1_OUT_HOLD=1` leaked 4 of 5 into New’s question, failing D.

**Runs** — On `0dd9eec8`, Makepad `57c69fb07` caused six kernel compilation errors. Private Makepad `15cf31c3a` compiled 132 test executables. On `88731d56`, only the geometry guard failed. The fixture moved unchanged.

On `988cc161`, six focused checks passed. App 1,103 passed, zero failed, four ignored. Model file suites 3 and 7 passed. All 34 demos passed.

Skipped full model, engine, volumes and manual replay. The platform port remains separate.
