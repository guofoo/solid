# repeattoggle1, stage 2 (the build): the message to the repeat-insert engineer, 2026-12-19 (decision N-502)

Your stage 1 report is read whole and taken as it stands. It answered
the first question the way I hoped it would not, and it is the reason
this stage is now part of `repeatin1`'s own repair: **ten cells build
after the toggle on `main` and on `e787d107` and fail on your head.**
The app itself sends people down that path: a repeat that copies the
whole body says "Untick Whole body to repeat …" (`app/src/patterns.rs`).
`repeatin1` does not merge without this.

Worktree `/Users/edwardtan/git/solid-new/.worktrees/new/agyF`, branch
`repeattoggle1`, report folder as in stage 1. **`.worktrees/new/agyE` is
still under review and still closed to you; read nothing outside your
worktree and your report folder with your file tool: such a read is
refused and ends your run.**

**Run every command in the foreground and wait for it in the same turn.**
A long run is one foreground command with its output sent to a file in
your report folder; read the file's last lines when it returns.

## Law R (e), ruled on your tables

Your second formulation, not my draft. A document cannot know which rows
stand, and your delta does not need to: it writes only where the repeat's
reach changed.

- **(e1) Whole body.** `Document::set_whole_body` becomes one group (one
  Undo step) that also rewrites the picks: with `added` the items the
  repeat newly reaches and `removed` those it no longer reaches, every
  later pick that sees the repeat and carries no `instance k` (k ≥ 1) of
  it gets the repeat's `instance 0` on surfaces of `added` and loses it
  on surfaces of `removed`. Nothing built. Nothing else touched.
- **(e2) Keep original: the box writes nothing.** The marks stay when
  the original goes; rows on it fail while it is gone and stand again
  when it is back (your 322 of 322).
- **(e3) The insert says whose the picks are whatever Keep original
  says.** `wrap_body` writes the `instance 0` for a Mirror put in with
  Keep original off as it does with it on. At the insert every existing
  pick was made before the repeat, so it is the original's; that is the
  one moment nothing has to be guessed. Ticking the box later then needs
  no rewrite. This replaces "only for a Mirror that keeps its original"
  in law R (a).
- **(e4) Nothing is inferred later** (your choice B, by N-464): a Mirror
  put in with Keep original off by an earlier build keeps its unmarked
  picks, and its rows on the original stay failed when the box is
  ticked. The changelog says so.

Not in this stage, queued: the `item_frames` flip (a sketch on a copy
that moves when Keep original changes, with the right volume: a wrong
place with no word; I queue it first among these); the outer repeat
that fails when an inner one is switched to Whole body.

## Measure first (the change uncommitted)

(e1) and (e2) are measured: your `toggle_rule.tsv`, `toggle_made_after.tsv`,
`toggle_roundtrip.tsv`, `toggle_nested_merged.tsv` are the tables, run
again on the real code in place of the probe's rule. (e3) is my step
beyond your tables, so it gets its own (`insert_keep_off.tsv`), over the
stage 1 matrix with a Mirror put in with Keep original off, by feature
and by whole body:

- the document after the insert against the document after an insert
  with Keep original on followed by unticking it: pick for pick;
- every cell that builds today after such an insert builds to the same
  volume at the same place (the rows on the original fail today and
  fail still; the sentence each shows, before and after);
- the box ticked: every cell builds, with the hand volume and the place;
- a row made on the mirrored copy while the original was off
  (`instance 1`): untouched, on the copy or failed, never on the
  original;
- Undo, Redo, Save and reopen, the Mirror removed alone.

**Go on only if:** no cell that builds today (on `e787d107` or on your
head) after an insert or after a toggle fails or moves, except the cells
your stage 1 report already names as rightly failing (the original
removed; the copied plate gone); the ten cells and the eight
between-two cells build after the toggle; no pick on a copy lands on the
original anywhere; Undo is one step and byte for byte on every cell;
`every_tracked_part_round_trips` and the 39 volumes are unchanged.
Otherwise the table comes back to me.

## Then

- Commits on `repeattoggle1`: the model's change; the tests; the
  changelog. The tests are generated from the same lists as your
  matrix, on real documents, asserting on what was built (the volume
  against the hand figure, the place, the document). Your stage 2 test
  that says a Mirror without its original writes nothing changes with
  (e3); say which lines.
- Take-outs, each with its panic line: the delta out of
  `set_whole_body` (the ten cells red); the group out (Undo in two
  steps); (e3) out.
- The changelog's entry for `repeatin1`: the bullet on Whole body and
  Keep original goes from "still open" to what a person now meets, and
  (e4) is said plainly.
- Runs on the final head (`export CARGO_BUILD_JOBS=4
  RUST_TEST_THREADS=4`, release, offline, one heavy run at a time): the
  engine's whole crate with `--no-fail-fast`; the app's guards
  (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`)
  and `cargo test --release --offline -p solid -- patterns::`;
  `tools/gate/volumes.sh`; the model's whole crate with
  `--no-fail-fast`, last.
- One hidden private window: a plate with a boss, a Fillet on a plate
  edge, a Linear Pattern put in with Whole body on, then Whole body
  unticked: the Fillet stands; Undo once; Redo; Save; reopen. Ended with
  the remote client's `quit`.

No change under `vendor/` or `app/`. Never a bare `patch` (`git apply`
or `/usr/bin/patch`); never `kill` or `pkill` in any form. `solid` has
no `--help`: a bare `solid`, `solid --help` or an unknown flag opens a
real window on the owner's screen.

## Hand back

`report2.md` in your report folder and your last message the same text:
the tables with their counts against the go-on rule; the commits; the
tests and take-outs; the window; the runs (exit, passed, failed,
ignored, seconds); what you did not run; `git log --oneline
eed457b2..HEAD`; `git status --short` (empty). Times from `date`.
