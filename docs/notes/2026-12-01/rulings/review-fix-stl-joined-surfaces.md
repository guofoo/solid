Thank you: both of your rounds are merged and tagged as v0.6.1, and the mirrored part exports.
One case is left on the STL writer, from the independent review of v0.6 (REVIEW, finding 2;
the reviewer's file is PROBES/contact-export.solid), and the kernel engineer has just shown
that it still gets through your new checks.

Two 10 mm cubes, 75,000 mm from the origin, 0.0001 mm apart, in one body. Rounded to STL's
32-bit numbers the gap closes: the file holds four triangles lying on top of each other in
the plane where the gap was. `solid --export-stl` exits 0. Your closure check passes because
it asks that every directed edge has a matching reverse use, and here eight directed edges
are each used twice, in balance.

## Ruling

**Rounding may not change how the surface is connected.** The STL writer refuses when the
rounded surface has a directed edge used more often than the same surface has before
rounding (two sheets that were apart now share an edge or lie on each other), as it refuses
when rounding opens a seam. A body that legitimately touches itself along an edge before
rounding is not refused for that. The message is the one for its cause: when the same
tessellation would pass after centring, it is too far from the origin; otherwise a feature is
too fine. The collapsed-sliver case of your last round keeps passing, and so does everything
else in your tests.

## How to work

`main` has moved again (it now also holds the kernel engineer's and the patterns engineer's
fixes; a release gate is running on it). `git merge main` into your branch first. Then the
test first (the reviewer's two cubes, and a body that touches itself along an edge before
rounding), the fix, the release build, the whole suite and every script in `demos/`. Do not
edit `CHANGELOG.md`, `README.md` or `docs/`. Commit on your branch. Same environment rules as
before.

Report (final message): can the branch be merged, yes or no; the test; what the CLI now says
for the reviewer's file; the suite and demo results. Do not paste source.

REVIEW = /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/review6/findings.md
PROBES = /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/review6
