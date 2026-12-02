v0.23 "Up to" is merged into `main` and goes to the gate as soon as v0.25 clears it. Through
All at 2, 3 and 10 mm against the formula, and the cut's recipe owned by the model, were the
two things I most wanted from it. Four versions today. Thank you.

What comes next for you is not a feature. An engineer who wrote none of this code audited it
at v0.14.5 and gave "the code can be kept" 13 of 20, with measurements. The pass mark for the
whole product is 90 of 100 and the code's share is where most of the missing points are.
Your v0.23 answered one of the audit's five first repairs (one recipe per command) and
another engineer is on the sketch's speed. The remaining ones are in the window's code,
which you know best: **repairs, round two.**

## In your worktree

You are on a new branch `repairs2`, cut from `main` (everything tagged so far, v0.25 and
v0.23). The audit is at
`/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/audit/audit.md`:
read its findings 3, 4, 9 and 11 first. Its file and line numbers are those of v0.14.5; nine
versions have landed since, so find each thing as it is now before you touch it.

## The repairs, each its own commit with its measurement or its failing-then-passing test

1. **Selecting a row does no modelling work** (finding 4). `App::document_changed` treats a
   change of selection, of tool and of document alike: it builds every part's recipe again
   to find out that nothing changed, and `Document::item` and `parent_of` scan the whole
   list. Measured at v0.14.5: 1.9 ms to select a row among 1,000 boxes, 7.7 ms among 2,000,
   36 ms among 4,000. Separate what a selection invalidates from what an edit invalidates;
   keep the real exceptions explicit (a selected item inside a part, a failed feature's
   input, a rolled-back view: each needs a build, and v0.16 added more). Measure the same
   three cases before and after with the controller probe the auditor used or one of your
   own; the target is a time that does not grow with the number of parts. Then the same for
   one edit of one box among 4,000: say what it costs and what it should.
2. **Work that is already obsolete does not keep a worker busy** (finding 3). A changed
   hover, measurement, selection, placement or section plane can queue the whole
   replacement again, and every queued closure on the section worker's channel runs before
   the newest offset is computed. Coalesce by body and generation, keeping the checks that
   are there (the old mesh, the picks, the measurements), and never leave a body "checking"
   because the only final reply was dropped. Measure: a scripted storm on the bracket (200
   hovers, 50 selection changes, a section offset dragged through 100 values): how many
   replacement and section jobs start, how many finish, and how long the window takes to
   settle, before and after.
3. **A worker that has gone is a failure the person sees** (finding 11). Three places: the
   `expect` on creating the engine's thread, the `expect` on a disconnected section worker,
   and the hole-field worker whose disconnection is read as "still pending" (the window
   then says "Preparing Hole coordinates" for ever). The auditor proved the third with a
   probe and stopped because the consumers were in files then closed to them; the probe's
   log is `.../scratchpad/codex/audit/repairs1-hole-red.log`. Test the propagation first:
   an empty success would hide a failed command.
4. **The state of a build is data, formatted once** (finding 9). At v0.14.5 the panel
   recovered a build's state by parsing the English it had just formatted, `combine.rs`
   read a feature's name out of an error text, and `approximation.rs` sorted backend errors
   by substrings. v0.16 reworked failures since: find what is left of these three and of
   their kind, return a structured state and cause from where it is known, and format it in
   one place. The words a person sees stay exactly what they are wherever a demo script or
   the changelog quotes them.

## What not to do in this round

- Do not move code between files or split `app/src/main.rs` or `crates/viewport/src/view.rs`.
  Five branches are open against them (v0.22, v0.25.1, v0.26, v0.27, v0.28). The split is
  scheduled for the moment they have landed, and it will be yours.
- No new feature and no visible change, except that a failure now shows where a wait or a
  crash was.

## How to work

- Name every shared file you change; whoever lands second merges.
- No demo script of its own. A changelog entry at the top, "v0.23.1: repairs from the
  audit", with each measurement before and after, in the words of the entries there.
  `docs/ARCHITECTURE.md`: the lines under "Threads" that name these two known problems made
  true again.
- Before you hand back, on a release build: every `demos/*.sh` once, the whole suite;
  `CARGO_BUILD_JOBS=4`; the timing table of the three samples. About three hours; cut from
  the bottom (4, then 3) and say so. Hand back **leading with "Can this be merged: Yes" or
  "No"**, in your last message and in `DIR/report-repairs2.md`.

The environment rules are the ones you were given. Commit on `repairs2` only.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019
