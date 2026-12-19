# fieldundo1, round 4: law U (e) in the fields outside the panel, after review CD (message to the engineer), 2026-12-19 (decision N-489)

Review CD of your head `91774552` (a fresh Codex reviewer, 00:03 to
00:57, 108 hidden windows) is **not clean on one finding**, and it is
the one you listed as still open. Its report:
`/Users/edwardtan/git/solid-new/docs/notes/2026-12-19/review-cd-fieldundo1-report.md`,
its files in `review-cd-fieldundo1-evidence/` beside it and in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-fieldundo1/`
(`loss-*.log`, `rowfocus-*.log`, `direct-*.log`, `existing-*.log`,
`disabled-*.log`).

## What held

All five rounded fields by Return, Tab, a click away and Cmd+S: 20 of 20
on the head keep the first edit where the base writes what nobody typed
(an Angle of 359.9999996 changed to 11: the base saves 360 and 72,000
mm3, the head 11). The Fillet's Radius, a Pattern's Count and the Line
size across visits. Cmd+Z with an empty history does not fall through to
the document's Undo. The break writes nothing and marks nothing. The
focus moved by the window losing it, by the close prompt, by a replay
after a solve. Bindings changed under the focus. The guard. Five
take-outs red on content. The cost is counted and small.

## Finding 1, the branch's: a refused draft loses its visit

In a Sketch Row form: Spacing `14.271`, select all, `oops`, click Apply
Row. Both builds refuse ("Enter a length for Spacing") and **the focus
goes to the Apply Row button.** Click back in Spacing, Cmd+Z: the base
recovers 14.271; the head leaves `oops`. The same with Count 4 to 1 and
Direction X to Q, and in the feature forms by Return (Radius -1, Count
1: the focus goes, and on re-entry the base recovers 2 or 3, the head
does not). No saved part is wrong; a person must type the earlier entry
again.

Your comment in `open_panel_visit` says "a refused Apply leaves the
focus in it (the same visit)". In the window it does not: the real press
and the remote client's button action both move the focus. Your cell
`law_u_g_a_refused_entry` passes because `unheld.rs:56` sends a
synthetic button action with no focus transfer. The changelog (lines 120
to 121) says a refused Apply Row keeps the focus and Cmd+Z there undoes
the refused text.

**This is law U (e) as ruled on 18 December (N-457): a refused draft is
the same visit and keeps its history.** In every field, the fifteen of
`UNHELD` included, wherever the focus went when the form refused. The
panel's own fields have it through `edited`; these have nothing.

## Finding 2, on both builds, inside the law you built: an Apply that finds nothing to change

A row of 3; Count 4, then 3 again; Apply Row says "The sketch pattern
already has these settings" (`sketch_copies/panel.rs:174`). Visit
Spacing, come back to Count, Cmd+Z: 4, on the base and on the head.
**Ruled: an Apply that finds nothing to change has taken the text; the
visit ends there (law U (b)).**

## Not yours

Finding 3: the six placement fields of an attached sketch are disabled
and still take typing by Tab, on both builds (X can read 55 while the
file keeps 5). It is `main`'s and is queued as a piece of its own.

## First: `main` has moved

`finishsay1` merged today (`2e3a543d`). `git merge main` into
`fieldundo1` is clean as of now (I tried it without a checkout). Merge
`main` first, in your worktree, and build the round on the merged head,
so that the second read is of a head with everything in it.

## Then measure, before any source is kept

Tables in your folder.

1. **`round4_refusals.tsv`.** From the code, every exit of a form that
   can refuse the text of an `UNHELD` field (Return, each form's own
   button, Save, a click away if it applies) by each of the fifteen
   fields by each kind of refusal the field has. Per cell, sent as the
   window sends it (the press with the focus change it causes): where
   the focus is after the refusal; what Cmd+Z does on re-entry; what is
   saved after the entry before is applied. On `91774552` and on the
   base. *Go on if* every cell that breaks law (e) is one where the
   focus left on the refusal. *Stop with the table if* a refusal also
   takes part of the form (a form half applied), or if keeping the
   visit would let Undo reach a text from before the visit began: that
   is the fault this branch exists to end, and a ruling.
2. **`round4_returns.tsv`.** Every return of every apply handler of
   these forms, with one word each: takes the text, refuses it, finds
   nothing to change; and whether the visit ends there today.

## Then the repair

- (e): the door knows a refused draft, in one place, and a field that
  holds one keeps its visit until its text is taken, its form closes or
  it is given to another binding. How the door knows is yours. A new
  refusing exit must not be forgettable: the list is generated, or held
  by a source guard as `UNHELD` is.
- (b): a return that finds nothing to change ends the visit.
- The refusal cell is sent as a person sends it. If the harness cannot
  move the focus as a press does, say what it lacks and stop there
  rather than keep a cell that passes for another reason. Show
  `law_u_g_a_refused_entry`, made true, red on `91774552`.
- A table generated from the two lists (fields by refusing exits),
  asserting on the saved file: the entry before comes back by Cmd+Z and
  is what is written.
- The changelog made true. Its still-open item says a refused Return
  loses the text before it (true today, and it closes with (e): take
  the item out) and that a refused Apply Row keeps the focus (false:
  lines 120 to 121). The sentence about unapplied text gets its
  qualification (after a refused -1, Cmd+S restores 2 with "Entry not
  applied", on both builds).
- Hidden windows, before and after: the reviewer's three trials in the
  Sketch Row form and Radius -1 by Return.

## Stop and report instead of deciding

- the two stops in the table above;
- a sentence a test on `main` fixes would change;
- law (e) cannot be held without a change outside `app/`.

## Runs (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`; offline; release; one heavy run at a time)

`cargo test --release --offline -p solid -- field_numbers:: fields:: edit_gate:: bar_answers:: picking:: recovery:: deferred_input:: refresh:: finish:: visit:: sketch_copies::`
(your side's modules and `main`'s); the seven guards
(`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
`cargo build --release --offline -p solid -p solid-remote-client`;
`tools/gate/demos.sh`. Not yours: the app's whole crate on the merged
tree and the volumes (mine, on the node).

## Hand back

Your last message is the report and the only copy: the two tables'
summaries and whether each go-on condition held; the repair and where;
the commits; the tests and each take-out's panic lines; the windows;
the runs (exit, passed, failed, ignored, seconds); what you did not
run; `git status --short` (empty). Times from `date`.

As before: the app has no `--help` (a bare `solid`, `solid --help` or an
unknown flag opens a real window on the owner's screen); hidden private
windows only, each ended with the remote client's `quit`; a stray test
binary of your own is ended by its pid and said, a window never by
`kill`; never a bare `patch`.
