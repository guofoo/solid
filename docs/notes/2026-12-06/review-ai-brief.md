# Review AI (draft, starts when `status1` has its evidence): `status1`, the status is the receipt, the health of every part and the notices that changed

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

- Your worktree, detached at the branch's head `@HEAD@`:
  /Users/edwardtan/git/solid-new/.worktrees/v016 . Read there; build there
  (`CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`);
  leave `git status --short` empty. The change is `git diff main...@HEAD@` (the app, one
  demo and the changelog).
- Your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewAI (it
  exists): private copies (`git archive HEAD` there, its own target) for putting a piece
  back out, logs, parts, pictures.
- The engineer's logs: /private/tmp/claude-501/s/283008210176/scratchpad/status1 .
- The build before the change, frozen (the tag v0.34.1):
  /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-v0.34.1 (`solid`,
  `solid-remote`).
- The designer's parts: `by-hand-11/parts/` in the notes folder (`twofail.solid`, the
  enclosure, the hinge, the link). Work on copies in your scratch folder.

## What is claimed

@CLAIMS@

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
    `sketch_file_roundtrip`. The engineer ran the app's whole crate and every demo on this
    head: do not repeat those unless a finding needs it; say which you relied on.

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
