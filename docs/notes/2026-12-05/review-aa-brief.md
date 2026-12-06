# Review AA: `delete4` before its merge (read-only)

You are a reviewer on "Solid", a SolidWorks-class 3D CAD application in Rust on the
Makepad framework. You wrote none of this branch and you start without its author's
context. The branch `delete4` repairs what Delete offers and what it says (four
findings of a designer's session), and has since taken in another branch, `holes6`,
whose subject meets it: the status a person reads after a command. Its engineer says
"Can this be merged: Yes". You read it and run it, and you try to break it. You fix
nothing and commit nothing.

Read first, whole:
- /Users/edwardtan/git/solid-new/AGENTS.md (the project's rules).
- The brief the engineer was held to, with the designer's four findings (6, 4, 5, 17)
  and the five rulings: /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/delete4-brief.md
- Both hand-backs, each with the architect's reading: `delete4-handback.md` beside it.
- The other side of the merge, described: `holes6-takeover-handback.md` there, and
  decision N-116 in /Users/edwardtan/git/solid-new/docs/DECISIONS.md (one body whoever
  asks; the settled status begins with the receipt of the row the command made).
- The designer's parts: /Users/edwardtan/git/solid-new/docs/notes/2026-12-04/by-hand-9/parts/
  (and its `old/` folder); the engineer's work folder, while the scratchpad lasts:
  /private/tmp/claude-501/s/283008210176/scratchpad/delete4/ (take nothing on trust).

Setup:
- Your worktree /Users/edwardtan/git/solid-new/.worktrees/tester (it stands detached
  at another commit): first `git checkout --detach ac7ef2f7` there, then build
  (`CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`).
  The branch's own work is `git log --no-merges holes6..ac7ef2f7`; the merge's
  resolutions are `git show --diff-merges=dense-combined` of its merge of `holes6`.
- Your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewAA (make
  it; probes in `probes/`, parts in `parts/`).
- Builds to compare with, frozen, each with its `solid-remote` beside it:
  /private/tmp/claude-501/s/283008210176/scratchpad/holes6-bin-66fa1411/solid (`holes6`
  without this branch: what the merge started from) and
  /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-5cf94c13/solid (`main`
  without either).

**What is being decided, and by when.** The version in work is cut at 23:30 tonight:
this branch is in it if your first line is "Clean" by then. **Your report and final
message are due by 23:15**; if you are not through, hand back what you have with the
rest listed as not run. "Clean" means: no loss of work, no wrong part or number,
nothing a saved file loses or changes, no button that does other than its words say.
Say plainly which findings are of that kind and which are small.

## What to do, in this order

1. **The designer's four findings, by the designer's own steps, on the hidden
   window** (the brief gives them; the parts are the designer's): the bushing's foot
   Fillet and its groove (what is asked, which buttons, the volume after: 48974.71
   with the Fillet gone and the Hole kept); the plate after "Delete Union 1 only"
   (35280; the words on the sketch that lost its circles name only buttons that are
   there; 34940.708 after the lost curves are deleted); "Rib 1 (failed)" through Edit
   Sketch and Finish with nothing changed, and what selecting "Hole 1 (failed)" says;
   the receipts (a Loft's part named; no row named that was never at risk). One line
   each: "gone", "still there" or "changed to ...".
2. **No loss of work, which is what Delete was held for three days ago.** For ten
   deletes of your choosing over the designer's parts and five parts of your own
   (a row with rows standing on it, a tool body, a sketch with features on it, a
   pattern's seed, a row a mirror stands on): every button of every question does
   what its words say; the saved file after it opens; Undo gives back the bytes there
   were before; Redo the bytes after; "only" leaves each standing row built or failed
   with a reason, and its file saves and opens; Shift+Delete; Delete while a build is
   still running; Delete with a tool open (what the status names as selected, what
   the tree lights and what Delete removes are the same rows: decision N-105).
3. **"Only" is offered wherever it can be taken, and a reason is true of its row**
   (ruling 1). The table (`crates/model/tests/delete_table.rs`, 319 cells, "only"
   withheld in 76): are the cells generated from its lists; does a cell assert the
   saved file and the built bodies or only the words? Take ten of the 76 where "only"
   is withheld and try the delete by hand another way (suppress the row and look):
   would the standing rows have built? A withheld "only" that could have been taken
   is a finding. The repair out, in a private copy: the cells that fail (the
   engineer's figure is 29).
4. **The failed mark** (ruling 3). The merge left one guard of two: the resync in
   `next_job` (`State::current_failure` is removed). The ways a build runs again with
   nothing changed (Edit Sketch and Finish; Edit and Cancel; Undo then Redo; Suppress
   and Unsuppress of another row; Save and reopen), on the designer's plate, on the
   hidden window: the mark, the count in the status and the words in Properties
   after each. The resync out: the table's faults (the engineer's figure is 30).
5. **The status after a Delete, now that one rule writes it** (`holes6`'s
   `publish_build_notices`; this branch's own `receipt_status` and its stopping of a
   repeated notice were removed in the merge). The bushing now settles at "Removed
   Fillet 1. Cut 1: The cut removes no material". On the hidden window, for the
   bushing and four other parts that hold a row that already fails or cuts short:
   after a Delete that has nothing to do with that row, what is the whole status,
   in order, until it settles? Is the notice that follows the receipt true at that
   moment? Was the same notice already said before the Delete (count: how many of
   your cases re-say an unchanged notice)? Is anything said that is false, or a
   receipt lost or cut? A notice that is true and merely said again is small and is
   listed with its count; a receipt lost or a false sentence is not small. The same
   on the frozen `holes6` build, to say what this branch changed.
6. **The merge's resolutions**, read: `app/src/combine/tree.rs` (the mark reads
   `failures`, plus the other side's "(failed, {cut})"), `app/src/refresh.rs`,
   `app/src/replies.rs`, `crates/engine/src/exact.rs` (both new kinds in one arm). Is
   anything either side tested now untested? Do `holes6`'s tables still hold on this
   head (its timing table of 612 cells, its receipt invariant, `two_cuts`)?
7. **What the engineer did not do**: the final Edit Sketch words replayed on the
   window.
8. **The runs**, once, one at a time: the engine's tests; the model's whole test
   crate; the app's whole test crate; `tools/gate/volumes.sh`; `tools/gate/demos.sh`
   on every demo.
9. **A test repaired on `holes6` an hour ago, which nobody but its author has read**
   (`git show 770d6065`, one file, `crates/model/tests/review_h_ring.rs`; this head
   holds it). `review_h_ring_counts` took a 100-hole ring's body from the engine's
   first answer and expected it approximate; on `holes6` the ring's exact body costs
   about 5 s of CPU, at the edge of the first answer's allowance, so the test passed
   on a busy machine and failed on a quiet one. It now takes the display worker's
   final answer and holds it to 54089.135 mm3. Work that hand figure yourself (100
   holes of the test's diameter on the test's ring, through the plate: the plate
   less the union of the discs, by the lens area of two neighbours), run the test
   ten times alone, and say whether the repair is in the test only.

If time runs short, steps 1, 2, 5, 8 and 9 come first.

## Rules that are not negotiable

Read-only: no product file edited in the worktree, nothing committed; private copies
(`git archive` of the head into your scratch folder, its own target) for faults put
back. To apply or reverse a diff use `git apply` / `git apply -R`: **never type
`patch`** (in this shell it is an alias that fetches a package from the network), and
never `log`, `ni`, `ns`, `nrb`, `nrd`, `myip` (aliases of the same kind).
`../mp/makepad`, `../mp/relax` and `../solid` are read-only; no network requests, no
installs. Offline builds with `CARGO_BUILD_JOBS=6`; the machine is shared by five
workers: one heavy run at a time. By hand the app is started only like this:
`MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a folder of yours> SOLID_LOCK_DIR=<a folder of
yours> <the binary> --remote <a COPY of a file, in your scratch folder> > app.log 2>&1
&` (it prints `[makepad-remote] pid=N`; drive it with `solid-remote N <command>`,
`help` lists them; the demo scripts under `demos/` and `demos/lib/` show how rows are
pressed, keys sent and questions answered), always with a file path, and stopped with
`solid-remote N quit` (confirm with pgrep that it has gone); never kill or pkill;
never touch a `solid` process you did not start. The demo scripts and the tests start
the app their own way, and that is allowed. Never press Open, Import STEP, Save As,
Export STL or Export STEP in a window, and never Save a document with no path. Build
nothing and change nothing in the shared checkout /Users/edwardtan/git/solid-new . A
check that a body is exact uses the display worker's final answer. Times from `date`.
**Wait for your own runs in the foreground of your own turn: do not leave a run in
the background and end your turn.** Honest reporting: a probe not run is listed as
not run.

## What to hand back

Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAA/review-aa-delete4.md , its
first line **"Clean"** or what holds the merge. Then the findings worst first, each
with its kind, CONFIRMED or SUSPECTED, the steps and the file, whether it holds the
merge or is small, and whether the frozen `holes6` build has it too; the designer's
four, a line each; the deletes of step 2 with what each left; the status after a
Delete, with the count of notices said again; the faults put back with counts; the
runs; and every probe you did not run, and why. Your final message: at most 300
words, the first line the report's first line, then the findings in a line each, the
counts, and the report's path.
