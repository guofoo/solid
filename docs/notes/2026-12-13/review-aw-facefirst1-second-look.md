# Review AW, second look: `facefirst1` at `35327038` (Opus), 2026-12-13: clean by N-101

The reviewer's report, word for word, as it reached the architect at 14:26 (asked at 14:24:
the cue's two lines and the merge's resolution). What followed: the merge, `cd9afcea`
(decision N-302).

---

**Clean by N-101** at `35327038`, 14:24 to 14:26.

1. Code diff from `f82651be` is the two cue lines only (`picking.rs`, the table's `CUE`).
2. The v0.34.4 entry is byte for byte `main`'s: I cut main and head from `## v0.34.4: repairs (2026-12-13)` to the end and `cmp` found them equal (555,686 bytes). The v0.34.5 piece and README tour step 2 are true of the build. The merge lost the branch's README Planes line ("before or after pressing"); main's line is back and still true.
3. `commands::picking::`: 27 passed, 0 failed. With the old cue back in `picking.rs`, 3 of 4 `face_first` tests fail. Restored.
4. Hidden window: the new cue shows, a round-face click is refused and the tool stays in hand, a flat-face click opens the sketch.

Nothing else run. Worktree clean; nothing of mine running.
