# Review AI: `status1`, the status is the receipt, the health of every part and the notices that changed

To a fresh reviewer. You are a reviewing engineer on "Solid", a SolidWorks-class 3D CAD
application in Rust on the Makepad framework. You wrote none of this code and start
without its author's context. A repair is reviewed on its branch before it merges
(decision N-101); a review is **clean** when it confirms no loss of work, no wrong part
or number and no false sentence. You change and commit nothing in the repository: you
read, run and try to break. What you find goes back to the engineer.

The window's status line says what the last command did and what has failed. An earlier
review (AD) showed that across edits it was wrong: it remembered what build answers had
said instead of reading what the document is. This branch rebuilds it on one rule. Its
risk is **a sentence that is false, or a failure that is not said**; that is what you
hunt.

Read first: /Users/edwardtan/git/solid-new/AGENTS.md (the paragraphs on reviews, "Done
means" and "Checking the running app"); decisions **N-137** and **N-139** in
/Users/edwardtan/git/solid-new/docs/DECISIONS.md (the rule: they are the claim); then, in
/Users/edwardtan/git/solid-new/docs/notes/2026-12-06/ : `review-ad-refreshflake2.md` (the
findings this branch answers, each with steps and files), `status1-brief.md` (what was
asked, with its addition), and `status1-handback.md` (what the engineer says was done;
its last section is its second hand-back with the runs and the answers).

## What you have

- Your worktree, detached at the branch's head `63259ed6`:
  /Users/edwardtan/git/solid-new/.worktrees/v016 . Read there; build there
  (`CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`);
  leave `git status --short` empty. The change is `git diff main...63259ed6` (the app, one
  demo and the changelog).
- Your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewAI (it
  exists): private copies (`git archive HEAD` there, its own target) for putting a piece
  back out, logs, parts, pictures.
- The engineer's logs: /private/tmp/claude-501/s/283008210176/scratchpad/status1 .
- The builds before the change, frozen: the tag v0.34.1, which is the build review AD
  read: /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-v0.34.1 ; and `main`
  as it was this evening with the sketch work and without this branch:
  /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-9e8ca03a (each holds `solid`
  and `solid-remote`).
- The designer's parts: `by-hand-11/parts/` in the notes folder (`twofail.solid`, the
  enclosure, the hinge, the link). Work on copies in your scratch folder.

## What is claimed

The branch is `status1`; its head is `63259ed6`, the merge of `main` (which now holds
`exact2a`, `sketch9`, `sketch9d` and `step3`) into `6eb18dce`. **The engineer's runs (the
app's whole crate 962, every demo 34, the two file tests) were on `6eb18dce`; it is
running them again on `63259ed6` while you read, and I will pass you what they say.**
`sketch9` changed what the sketch tools write in the status (the cue, a segment's
receipt, "A click here places nothing"), and neither branch tested the two together:
that seam is yours too (item 4a below).

As the engineer states it (`status1-handback.md`, both hand-backs):

- **One function.** `State::marked_rows` (`app/src/combine/tree.rs`) walks the tree once,
  reading the rolled-back rows, the suppressed ones, the failures, what waits for what,
  the checking state and what is being built. The tree's rows and `State::health`
  (`app/src/health.rs`) both use it and nothing else decides a mark.
- **The status is the last command's receipt, then the health of every part**, made from
  the tree's marks at that moment, in these forms:
  A "X failed and is left out." with a claim that is true of the rows ("Every other
  feature of P [that is not suppressed] is built", or "...before Y is built"), and no
  claim while rows wait or are being checked;
  B "X failed. reason. Showing Y" (the top row did not build);
  C "X failed. reason. Nothing of P is shown", "X failed. N features wait for it", or
  "...are being checked" before the history answers;
  D "R waits for C";
  and for more than three parts "N more parts have failed features".
- **A notice** (a count, a combination's warning) is said when the edit changed it and
  not when it stands as it stood (N-139), settled to one string whatever the order of
  the answers.
- **The table**: 13 documents by 22 edits by 3 follow-ups, 574 cells (the rest have no
  target), and 7 named cells by 11 orders of answers. With a piece out: the health from
  every part, 232 cells fail and finding 1 (22 faults); the true claim, 53 and finding 2
  (33); the settled notice, 6 and N-139's case 2 (11). Finding 4's cell does not fail on
  `main`; shown as a guard by folding sentences that differ only in digits (it then fails
  in all 11 orders, and 45 of the 61 cells of the document with two parts failing alike).
- **Gone**: `new_build_detail`, `standing`, `report_combination_notices`, the Delete
  hint's `strip_suffix`, a `replacen`, the strip in the order tables. **Staying**, said
  harmless: the whole-status compares, the name notes, `trim('.')`.
- **Changed expectations**, each said right by the rule: the v0.10 demo's line ("Extrude
  1 could not be built: ..." is now "Extrude 1 failed. ..."); the bushing's delete (Cut
  1's notice is no longer said: it did not change with the delete); the Union tool at 65
  no longer repeats its notice; a suppressed hub adds "that is not suppressed"; Rebuild
  withdraws a timed-out failure, unmarks its row, and the status no longer says it (on
  `main` the status said nothing either while the row stayed marked); a second timeout
  marks and says it again (simulated in a probe, not timed out for real).
- **Cost**: about two walks of the rows for each answer taken where `main` makes one,
  whatever the size (12, 32, 62 rows: 25 over 11, 59 over 28, 71 over 34 takes); no
  build, no solve.
- **On the window** (the build of `6eb18dce`): the hinge "Draft 30 degrees. Union 1 and 2
  other features failed. Showing Extrude 1"; the link "Opened link-redraw.solid. Sketch 2
  and 6 other features failed. Showing Hole 3. 6 features wait for them"; the two
  brackets "...Chamfer 1 failed and is left out...Part 1... Chamfer 2 failed and is left
  out...Part 2 is built", where Part 2's rows were out of the list's view and Chamfer 2's
  mark was not read; "Checking the input" never appeared.

Three things I want looked at by name, beyond the list below: **the link's "Showing Hole
3" while seven rows have failed and six wait** (is the body on the screen Hole 3's? its
volume against the row's); **Chamfer 2's mark in the two brackets**; and **a failure by
timeout that really happens twice**, if you can make one (a part heavy enough on this
machine), else say it was not run.

## What is asked, in this order

1. **Review AD's findings 1 to 5 by its own steps on the hidden window**, first on the
   frozen build so that you have seen each fault, then on this head: every status word
   for word, beside the tree's rows at that moment. Then the eleventh by-hand session's
   three "Showing" cases (`by-hand-11/by-hand-11.md`, finding 5).
2. **One function.** `State::marked_rows` (`app/src/combine/tree.rs`) is said to feed both
   the tree's marks and `State::health` (`app/src/health.rs`). Is there any other place
   that decides a row has failed or waits, or that makes a sentence about a failure (the
   receipts of commands, Delete's bar, the panel, a tool's refusal)? Can the tree show a
   mark the status does not say, or the status name a row the tree does not mark? Hunt
   for one on the window.
3. **Each sentence true of the rows.** Every form the health takes (the hand-back lists
   A to D and the count for more than three parts): reach each as a real document and
   check its claim against the tree: "Every other feature of P is built" (a suppressed
   row; a rolled-back row; a waiting row; a row being checked); "Showing Y" (Y is a row
   the tree does not mark, and the body on screen is Y's: grab a frame and compare the
   volume); "Nothing of P is shown"; "R waits for C"; "N more parts have failed
   features" (four and five failing parts: which three are named: the tree's first
   three).
4. **Nothing outlives its cause, and nothing goes unsaid.** A failure repaired by an edit
   of *another* part; a failing part deleted; a failing row suppressed, then switched on;
   Undo and Redo across each; Roll Back above the failure and forward again; an edit that
   writes no status of its own; a file opened with failures in it (what does the status
   say at open, before any edit); a part hidden while it fails; a rename of a failing row
   (a name with a full stop; a name inside another row's name); two parts failing alike.
   **4a. The seam with the sketch tools** (merged from `main` after the engineer's
   runs): in a part where a later feature fails, edit a sketch with the Line tool: the
   cue while drawing, a segment's receipt, "A click here places nothing", a typed size,
   Finish Sketch, Escape, Undo in a chain: does each of the sketch's sentences still
   appear whole, is the health said once and not in the middle of a chain's words, and
   is it gone or changed the moment the sketch's edit repairs or breaks the feature?
5. **The notices (N-139).** Its three cases by name; then: a notice that changes with an
   edit of another row is said, one that does not change is not, in every order of
   answers (the tables do this: read how, and whether the whole settled status is
   compared with nothing stripped); an edit made before the last one settled; a document
   just opened; more than three changed notices (the first three in the tree's order and
   a count).
6. **Nothing searches, cuts or replaces a sentence after it is made.** The engineer lists
   what is gone and what stays (whole-status compares, the name notes, `trim('.')`): read
   each that stays and say whether a name or a reason can break it.
7. **Each piece put back out** in a private copy: the health from every part; the true
   claim; the settled notice: the table must fail; count the cells yourself beside the
   engineer's. **The oracle**: does it read only the rows as the tree shows them, or does
   it call the code under test?
8. **Every changed expectation is true.** The hand-back lists them with their whole
   strings (a demo's line; the bushing's delete; a Union's notice no longer repeated; a
   suppressed hub; Rebuild and a timed-out failure). For each: the state of the tree at
   that moment, and whether the new status is right by N-137 and N-139. A failure that
   is in the tree and no longer in the status is a finding.
9. **The window's thread.** The health is made with no build and no solve: read
   `health.rs` for anything that reaches the engine or walks more than the tree; the
   cost the engineer measured (walks and sentences for one edit of a thirty-row part):
   does it grow with the number of answers taken, and how.
10. **Runs** (one at a time, in the foreground of your own turn, each written whole to a
    log with the commit at its top; the machine is shared with four other workers): the
    new table and the order tables; the model's `opens_as_main` and
    `sketch_file_roundtrip`. The engineer is running the app's whole crate and every demo
    on this head while you read: do not repeat those unless a finding needs it; say which
    you relied on. While its demos run (it will not tell you), a build of yours only slows
    both: that is accepted.

## Rules that are not negotiable

The app is started by hand only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a
folder of yours> SOLID_LOCK_DIR=<a folder of yours> <a binary> --remote <a COPY of a
file, or a new path, in your scratch folder> > app.log 2>&1 &` (it prints
`[makepad-remote] pid=N`; drive it with the `solid-remote` beside that binary:
`solid-remote N help` lists the commands; `demos/lib/` in your worktree shows how fields
are typed, the pointer moved and text read), and stopped with `solid-remote N quit`
(confirm with pgrep that it has gone). **The binary has no `--help`: `solid --help`, a
bare `solid` or any unknown flag opens a real window on the owner's screen. Never start
it in any other form.** Never kill, pkill or TaskStop a running app; never touch a
`solid` process you did not start. Never press Open, Import STEP, Save As, Export STL or
Export STEP in a window, and never Save a document with no path.

**Never type `patch`** (in this shell it is an alias that fetches a package from the
network: use `git apply` / `git apply -R`), nor `log`, `ni`, `ns`, `nrb`, `nrd`, `myip`.
No network requests, no installs. `../mp/makepad`, `../mp/relax` and `../solid` are
read-only. Nothing is changed in the shared checkout /Users/edwardtan/git/solid-new or
under `docs/notes/`. Offline builds with `CARGO_BUILD_JOBS=6`. If this session's
permission check refuses a command, do not work round it: list the probe as not run and
say what was refused. If the architect says "stand still", finish the command you are in
and start no build, test or app until "go on". Times from `date`. Every figure in your
report comes from a command's own output; list every probe you did not run.

## What to hand back

About ninety minutes. Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAI/review-ai-status1.md . Your
final message, at most 300 words, leads with **Clean** or **Not clean**, then: review
AD's five findings before and after, each in a line; whether it is one function; each
form of the health with whether its claim held; item 4's cases, each in a line; the
notices; the counts with each piece out and whether the oracle is independent; each
changed expectation, true or not; findings worst first, each with steps an engineer can
repeat and the saved file; the runs with counts; what you did not run.
