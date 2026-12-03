# A Fillet's edges, changed after it is made: five faults from a review (decision N-097)

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the Makepad
framework. Read /Users/edwardtan/git/solid-new/AGENTS.md first, the entry for v0.34 at the
top of CHANGELOG.md, and decisions N-050, N-089, N-091, N-095 and N-097 in
docs/DECISIONS.md.

## Why

v0.34 lets a designer add edges to a Fillet or a Chamfer that is already made, and take
edges away ("Edges"). It was built last night by another engineer, who is now repairing
the other half of that work (Delete) and cannot take this too. A reviewer of the other
kind ran it for an hour and confirmed five faults in it; two discard or change a person's
work without a word. The version is not tagged until they are repaired (decision N-097).
They are yours. The review:
/Users/edwardtan/git/solid-new/docs/notes/2026-12-03/review-i2-delete-edges-and-repairs.md
(findings 3, 7, 8, 16 and 17, the section "Edges probes", and its tests worth keeping).
Its throw-away tests and logs: docs/notes/2026-12-03/review-i2-probes/ and the `i2*.log`
files in /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/reviewI .
The first engineer's hand-back: docs/notes/2026-12-03/reports/v034edit-handback.md . The
code: `app/src/edge_edit.rs`, `crates/model/src/document/finish_edges.rs`,
`crates/engine/src/edge_set.rs`, `app/src/state.rs`, `app/src/commands.rs`. A probe is
where your failing test starts.

## What must be true (the rulings; they say what, not how)

1. **Finish applies what the person chose (finding 3, loss of work).** Enter Edges while
   the box is still drawn from its preview; the exact body arrives; add front/right, take
   away back/bottom; both clicks name the right edges; Finish says "nothing changed" and
   keeps back/bottom, because the set kept for comparison holds the preview's edge
   numbers and all twelve changed. And with no click at all, Finish across the same
   change of drawing writes the file and makes an Undo step. **An edit of a set compares
   and stores names, never positions in a drawing that can be replaced while a person
   works** (decision N-097): what was there, what was added and what was taken away are
   kept as the lasting names the feature stores, from the first click to Finish. Finish
   with nothing changed makes no edit and no Undo step, whatever was redrawn meanwhile.
2. **A Fillet of all edges stays a Fillet of all edges until the person says otherwise
   (finding 7, wrong geometry).** A block filleted on all its sharp edges stores an empty
   list, which means "all" to the builder. Edges on it reports zero edges, the first
   click says "Added", and Finish stores that one edge: the fillet's volume goes from
   23,701.687 to 23,965.664 with nothing said. Edges on such a feature shows every edge
   it rounds as lit and counts them; a click takes one away or adds one, and the set that
   is stored is the set that is lit. Decide what "all edges" becomes once one is taken
   away (the list of the others, by name) and say it in the status once.
3. **A lost edge is never bound to another edge in silence (finding 8, wrong geometry).**
   A Fillet whose edge is gone fails and asks for a replacement, rightly. Enter Edges,
   add a different edge, Finish: the lost slot is resolved by position and rewritten as
   an edge of another body's copy that happens to lie there; in a variant, an unresolved
   rim simply disappears from the stored set. In Edges a lost edge is shown as lost (the
   status names it and the count says "1 lost"), stays in the set exactly as stored
   unless the person takes it out by name (say how: a click on its entry, a button), and
   is never matched by place to something else.
4. **Leaving Edges leaves Edges (finding 16).** Submit a two-edge Fillet and click a lit
   edge before the worker has answered: the pick invalidates the job, its answer cannot
   close the edit, and Plane then opens with Edges still on, so that the next click says
   "Added edge of Box 1" for the Fillet. After Finish the edit is over when Finish was
   pressed: a click that comes before the answer goes to the input queue
   (`app/src/deferred_input.rs`) and is acted on afterwards as an ordinary click. Another
   command always ends Edges (the rule that a command never builds on another command's
   picks, `app/src/commands/picking.rs`, `leave_feature_pick`: use it, do not write a
   second one).
5. **Edges on a suppressed Fillet works on its own part (finding 17)**, or says plainly
   that a suppressed feature is changed after Unsuppress: today a click on the part's own
   edge says the edge is on another part, and Finish asks for a body that is on screen.
6. **Edges while the part is rolled back** was refused by the first engineer ("Roll
   Forward ..."). Leave that, and make the refusal say what to do in one sentence.
7. The reviewer's Edges tests that are worth keeping, kept; volumes against hand figures
   (a fillet of radius r along a straight convex edge of length L removes
   (1 - pi/4) r^2 L; say what you use at a corner where two meet).

For every case you make work, name its neighbours and test them too: a Chamfer in place
of the Fillet in each ruling; a Fillet that a Mirror or a pattern repeats; a Fillet along
a Hole's rim; Edges entered, the part resized by another field's value before Finish;
Undo and Redo of each Finish; a file saved and opened after each.

## Where you work

- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/reviewA , on branch `edges2`, cut
  from `main`. Work only there. The main checkout and every other folder under
  /Users/edwardtan/git/solid-new/.worktrees/ belong to others: never write there.
  ../mp/makepad, ../mp/relax and ../solid are read-only.
- Your scratch folder, the only other place you write:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/edges2
- Others at work. The engineer who wrote Edges is repairing Delete
  (`crates/model/src/document/delete_plan.rs`, `app/src/delete_question.rs`,
  `crates/model/src/document/finish.rs`): leave Delete alone, and where a file is shared
  (`app/src/commands.rs`, `app/src/refresh.rs`) make the smallest change and name it. One
  repairs a tool's picks after a refused pick (`app/src/commands/picking.rs` about line
  465): you both touch how a tool is left; read each other's rule in the review and keep
  your change to Edges. One repairs the status while a part is checked
  (`app/src/combine.rs`).
- The window asks the engine and the document what a pick is (decision N-089); a test,
  `app/src/tests/seam.rs`, fails if the window works it out. A test takes its temporary
  folder from `TempPlace` (decision N-092). Everything a person does goes through the
  input queue.
- **Change nothing under `vendor/`.**

## Rules that are not negotiable

- Builds are offline: `CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`,
  `cargo test --release --offline ...`. No network, no installs, no new crates.
- No kernel type appears in `app`, `crates/viewport` or `crates/model`.
- Start the app only with its window hidden and private folders:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<scratch>/data SOLID_LOCK_DIR=<scratch>/locks ./target/release/solid --remote <file>`
  (it prints `[makepad-remote] pid=N`). Stop every app you start with
  `./target/release/solid-remote N quit` and confirm with pgrep that it has gone. Never use
  kill or pkill. Never press Open, Import STEP, Save As or an Export button on a window, and
  never Save a document that has no path.
- A test waits for something it can observe, up to the seconds in `tools/gate/hang-seconds`
  (`GATE_WAIT`); a test `tests::clocks` fails when a test waits on a deadline in literal
  seconds. Speed is measured in CPU time or in counts, never against the clock.
- Commit on `edges2` only, with plain `git commit` (no identity overrides). Never touch
  `main`, never push, never rewrite history.
- Words a person sees stay as they are wherever a script under `demos/` quotes them; where a
  change alters them, change the script in the same commit with the smallest change and
  list it with its reason. A script must still check what it checked before.
- The changelog: your bullets under the heading `## v0.34 "Straight on the part" (2026-12-03)`
  at the top of `CHANGELOG.md`, where the Edges are described: correct what is said there,
  and take the paragraph on Edges out of its list "Not tagged yet" when it is no longer
  true. Leave `docs/` and `AGENTS.md` to the architect.
- Before you hand back, on a release build of the branch: `git merge main` first, then
  build every target, tests included (`cargo test --release --offline --no-run`: two
  branches that merged cleanly as text did not compile together today); every `demos/*.sh`
  once (33 of them); `cargo test --release --offline --no-fail-fast`; `tools/gate/volumes.sh`
  (a recorded table of the volume of every part we have: a body that was exact keeps its
  numbers, every line that differs is explained in your hand-back, and the table is not
  written anew). Report honestly: a failure is a failure, a skipped check is skipped.
- Check rulings 1, 2, 3 and 4 on the hidden window, with frames you look at and the saved
  file read after each Finish.
- The machine runs at most five engineers at once and you are one of them: run the tests
  of what you change as you go, and the whole check once at the end, not after every
  commit.
- Timebox: about two and a half hours. Order: 1, 2, 3, 4, 5, 6. When time runs short, stop
  at a clean commit and say exactly which are done.

## What to hand back

Your final message, at most 300 words, leading with "Can this be merged: Yes" or "No" (and
if No, exactly what stands in the way). Then, per ruling: what is true now and which test
or step on the window shows it, with the volumes; how a set is kept from the first click
to Finish; what "all edges" becomes; how a lost edge is shown and taken out; the files
you share with others and what you changed in them; the demo scripts you changed, each
with its reason; what you did not do. Do not hand back while a check is still running.
