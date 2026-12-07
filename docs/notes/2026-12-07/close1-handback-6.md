# `close1`: the engineer's last hand-back (the changelog's commit `3543fbbe`, decision N-182), 15:03

As received (the fresh engineer of N-172; its fourth task on the branch, a commit of the
changelog alone):

**Can this be merged:** yes, from my side. The one finding left is AK-3, which you ruled out
of `close1`. It is now listed under the v0.34.2 known problems.

Commit `3543fbbe`. `git diff --stat e2c44c40..HEAD` shows `CHANGELOG.md` and nothing else
(+29/-3). The code at `e2c44c40` is the same as at `498d6482`: the diff between them is
`CHANGELOG.md` only.

**Whole runs on `e2c44c40`:**
- The app's crate: 1050 passed, 0 failed, 4 ignored.
- The demos: "demos: 34 passed, 0 did not".
- The file tests: `opens_as_main` 3 passed, `sketch_file_roundtrip` 7 passed.

**AK-3**, on the hidden window, by review AK's two scripts with this head's binary, by Return
and by a click:
- The cue reads "Segment 42.138 mm, vertical, 5 corners. A click here closes the outline". The
  receipt reads "Outline added: 2 horizontal, 2 vertical, 4 length dimension".
- The last corner was drawn at (80, 12.138196) and is saved 0.002288 mm from there. The other
  four corners are 0.000572 off. The closing side is saved at 42.135.
- Without Alt, the same pointer reads "Segment 216 mm, horizontal".

**Free start:** three corners 0.000110 off, the last 0.000329.

**N-181 rule-outs (failed cells):** the pick back as before: 16 of 56, plus the pick's table;
the measure out: 4 of 56; both out: 28 of 56; the cue on the old pick: 16 of 56.

**Not run:** `tools/gate/volumes.sh` and `every_tracked_part_round_trips`. I did not check the
reviewer's claim that `main` before `close1` does the same, so I left it out of the changelog.

## The architect's reading (15:03)

`git diff --stat e2c44c40..3543fbbe`: `CHANGELOG.md` alone, 29 lines added and 3 taken out;
read by me: the claim with its exception, AK-3 with steps a designer can follow and the
engineer's own figures, the free start's figure corrected. The hash went to review AK for
its fourth read (N-182, 2). The engineer is released; its worktree (`.worktrees/v015`) went
to `close2`.
