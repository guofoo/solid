# fixh2: the refused pick, the count's words, the two guards (review I, second pass, findings 1, 10, 20, 21)

Engineer: Claude (Opus, high effort), the one who wrote `fixh`. Worktree `.worktrees/v017`,
branch `fixh2`, handed back at `01c76783` on 2026-12-03 at about 16:55. Merged by the
architect as `0ad822c3` at 17:05, changelog entry v0.33.19.

## The hand-back, as given

Can this be merged: Yes. `fixh2` at 01c76783, with main (edges2, delete2, tmpnames3) merged
in. All checks pass there: `tools/gate/demos.sh` 34/34, 2097 tests, volumes as recorded. On
the hidden window, a click inside the bore, then Delete, then Escape and Delete, then Plane:
the saved file still holds Box 1 and Hole 1.

**What a tool made:** a tool records the next new row id when it opens. On leaving it keeps
selected only rows from that id on, never by kind; Edges is ended first (edges2). In
`picking.rs` I touched `leave_feature_pick`, `cancel_feature_pick`, `accept_hole_pick`,
`accept_revolve_pick`, `apply_feature_pick`, and added `made_in_visit`, `pick_state` and
`restore_pick_state`.

**Refused-pick walk:** a refused Hole, Plane or Revolve pick restores the selection. Plane
refuses a curved face at the click. Revolve's axis question is not a refusal. New test:
every tool, refused pick, then Delete, or Escape then Delete. The every-pair test gained a
refused-pick column.

**Count words:** a pattern of count N says "repeated N − 1 times", or "once"; a mirror says
"once". A repeat of a repeat counts its own copies.

**Guards** share one walk (`tests::sources`), strip comments and join statements.
Architecture sentences:
- Clocks: reads every repository Rust file. It fails on a wait using a duration built from
  a number in that file, an elapsed time compared with a number either way round, or a sleep
  outside a loop. It cannot hold values from another file or a function. Allowed with
  reasons: six lock-holding sleeps and a latency trace.
- Seam: reads the same walk's app and viewport product code. It fails on a read of an engine
  naming table, or name text compared, matched or searched. It cannot hold text passed
  through a function, field or file.

Not done: a Revolve refusal through its axis question.

## The merge (architect)

- No change under `vendor/` (`git diff --shortstat main...fixh2 -- vendor` is empty).
- The branch held all of `main` (its merge base was `main`'s head), so the merged tree is
  the tree the engineer checked, plus two documents: the changelog heading renumbered in
  landing order (v0.33.18 was taken; this is v0.33.19) with one bullet on the guards, and
  the guards' paragraph in `docs/ARCHITECTURE.md` rewritten from the engineer's sentences
  after reading `app/src/tests/sources.rs`, `clocks.rs` and `seam.rs` (the allowed list in
  `clocks.rs` has twelve entries: the product's give-up times, a latency trace, the
  lock-holding sleeps and two lower bounds).
- Not rerun before the commit, because the code is byte for byte what the engineer ran:
  the release check of v0.34 was started on the merged tree straight after (label
  `v0.34b`), and it runs every demo, the whole suite, the solver comparison and the volumes.
- With this the five second-pass repairs are all on `main`: replaceref2, tmpnames3,
  delete2, edges2, fixh2.

## Left open

- A Revolve pick that is refused through its axis question (the question is not treated as
  a refusal; the sketch stays picked). Not on a demo path.
