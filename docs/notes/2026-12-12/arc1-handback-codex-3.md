# `arc1`, round 3 (Codex, `gpt-6.3-astra`), 2026-12-12: `main` merged and resolved against `close2` and `points1`; the meetings' cells; the reviewer's sweep kept as a generated table (N-228)

The engineer's final message, word for word, as its run ended at 13:26, and below it its
`report3.md` whole where it differs. Its session was resumed at 11:28 with
`arc1-codex-followup-2.txt`. Head `5ca7f45c` (`9effcd14` the merge of `main` at
`ec856b74`; `074fdfac` the meetings; `082f9fd5` the sweep; `5ca7f45c` the changelog). The
files its message links are in the scratchpad under `codex/arc1/` (`test-files3.diff`,
`rules3.txt`, `families3.txt`, `r3-cut.txt`); copies beside this note as
`arc1-round3-*.txt`. The third read is review AP's (Opus), on a trial merge of `main` and
this head; decision N-235.

---

**Ready for review.** Clean `arc1` head `5ca7f45cd63282f71b6cdb9b83e77042de433166`. All runs ended.

Merge `9effcd14` preserves `length_follows` before `choose_sizes(swing, trial, holds)`. `DrawingReceipt` carries omissions once, without storage. Only constructed starts skip inference. `radius_limit`, solver counts and v0.34.3 are unchanged. [Test diffs](/private/tmp/claude-501/s/283008210176/scratchpad/codex/arc1/test-files3.diff) show `three_point_arc()` in close/path/trial plus one comment. Two earlier dimensions expectations add “(three-point arc)”.

**Meetings** `074fdfac`. Click/Return preserved reopened corners within 0.0005 mm. Closing arcs require no trade. Clicked links saved four Tangents and matched 25068.583 mm³ by hand. Typed links kept both lengths and two Tangents. Hidden replay after edits measured 21323.893 mm³.

[Faults restored](/private/tmp/claude-501/s/283008210176/scratchpad/codex/arc1/rules3.txt) broke `arc_close` (two Tangents lost), `arc_trade` (six drags instead of eight), `arc_join` (premature finish), `arc_exit`/`joined_cap` (missing receipts/omissions), `escape_after_one_click_arc` (missing curve). Straight close counts four free points including centre, excluding radius. At 32, 64 drags permit trade. At 33, no drags, length retained. Joined lines keep independent sizes. Existing-point joins finish at `path.rs:50`.

**Sweep** `082f9fd5` covered [3,120 families](/private/tmp/claude-501/s/283008210176/scratchpad/codex/arc1/families3.txt), 271,596 ends, 10.78 CPU seconds. Clicked H/V, squared length, length with 37°/90°, 0.3–3000 mm, origin/free/corner/fixed/circle, three planes, both signs, direct/two-back with lines/tangent/three-point arcs. Every allowed end preserved rows/freedom. Refusals matched cues without additions. Horizontal limits (clicked 30, typed 30/0.3, 3000) matched at .0002116/.0002518/.02518/.00000514 mm. [Tenfold looser RANK_CUT](/private/tmp/claude-501/s/283008210176/scratchpad/codex/arc1/r3-cut.txt) dropped Horizontal at .00017783 mm.

Changelog clarifies adding clicked dimensions, removing Length 2 before adding both missing typed Tangents, and conservative prediction. After 30 mm at 37° from a free start, .005 mm (40 m radius) held despite refusal. Allowed/build limits .005342/.004817 mm (1.109×).

**Passed on head** (real/user/system seconds)

- Focused 250 119.89/250.62/17.78
- App 1103 936.75/4786.01/212.72
- Engine 459 324.99/577.01/32.79
- Files 10 13.72/14.79/0.60
- Demos 34 828.85/633.98/73.31
- Model 861 4046.01/5644.34/66.59

Skipped `refresh::tests::{health_table,orders,meanings}` (70, shared Hole dispatch changed, no active chain), four ignored each app/model, volume gate. `git diff 07a9bbcb HEAD -- crates/model` empty.
