# Review AX: `savehand1` at `1cd889f2`, the brief (a fresh Opus engineer), 2026-12-13

You are a reviewer on Solid, a 3D CAD application in Rust on Makepad. You wrote none of
what you read and you start without its author's context. You read and run one branch,
`savehand1`, before the architect merges it. You change nothing on it.

    your worktree: /Users/edwardtan/git/solid-new/.worktrees/v017   (detached at `1cd889f2`, the branch's head)
    your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewAX/

## What the branch is

A designer pressed Save with a tool in hand; the file did not hold what the window showed
and nothing said so (by-hand session 15). An inventory then showed the larger fault: in 55
of 262 states Save acted as Escape and took the work out of the designer's hands (a Linear
Pattern's form with its pick, the Edges panel with its replacement), and Cmd-S with the
caret in a field did nothing at all. The branch builds **the law of Save**, decision N-297
in `docs/DECISIONS.md` of the shared checkout. Read N-296 and N-297, then, in
/Users/edwardtan/git/solid-new/docs/notes/2026-12-13/ : `savehand1-stage1-handback-codex.md`,
`savehand1-stage1-detail.txt`, `savehand1-stage2-message.txt` (the law in seven rules, what
was to be built and what was not to be touched) and `savehand1-stage2-handback-codex.md`
(what the engineer says it built). A Codex engineer wrote all of it.

The law in short:

1. Save is not an exit and not a finish: the tool, its picks, its form, an open panel, a
   visit, the selection and the sketch are after Save what they were before it.
2. A value typed into a field is entered by Save, as by a click outside the field, its
   receipt first; text that is not a value goes back to what the field held, said, and the
   file is still written.
3. The key and the button are one command in every state.
4. Save always writes a document that has a path; only while a handle is held in a drag it
   writes nothing and says so.
5. What was asked for before Save and has not landed is not waited for: Save names it as
   still being made, and when it lands the document is marked changed again.
6. One sentence after "Saved <file>" names what is open and not in the file, only when
   something is. Three lines of the bar at most.
7. A sketch's chain as before (a Line chain stays in hand, a Path is ended and kept), the
   event said first.

Its table: `app/src/visit/tests/savehand.rs` and `savehand/` beside it (states by the two
routes, key and button; `cells.txt` is the record; `law.rs` the assertions). Its code:
`app/src/save_hand.rs`, and changes in `commands.rs`, `file_commands.rs`, `refresh.rs`,
`fields.rs`, `disk/recovery.rs`, `layout.rs`, `main.rs`, `actions.rs` and others
(`git diff main...1cd889f2 --stat`).

## Two things you should know before you start

- **One demo is red on this head and I have ruled on it**: `demos/v0.33.sh` presses Hole,
  clicks, selects Hole 1, saves, then presses Escape once and expects "Nothing selected".
  Before the law Save put the Hole tool down; now it stays in hand, the first Escape says
  "Hole tool closed. Click a part or sketch to select it." and a second clears the
  selection. The demo follows the law (it gets the second Escape in the engineer's next
  round). Replay that flow on a window and tell me whether the extra Escape reads as right
  to a designer who has just made a hole and saved, and whether the words are.
- **The bar's cutting to three lines is another branch's** (`smalls2`, which merges into
  `main` before this one, and which this head does not hold). Judge here what a sentence
  says and whether it is said once; a sentence too long for the bar at 900 wide is a
  finding only as its length, in a line.

## What I ask of you

Your first line is the verdict on the owner's line (decision N-101, as N-284 reads it):
**"Clean by N-101"** if you confirm no loss of work, no wrong part or number, and no red
test; otherwise **"Not clean"** and which of the three. Everything else you find is listed
after it, one by one, each with what you did and what you saw; I rule on each.

Save is where work is kept or lost, so the first of the three is the one to press on.

1. **Replay the faults**, on a hidden window (the rules below say how; a part with a path,
   a copy in your scratch folder). For each, three things: what is in hand after Save, what
   the bar says, what the file holds (read the file; a second window opened on it, or the
   two export forms, give its volume).
   - A Linear Pattern's form open with a pick and a spacing typed, Save: the form, the pick
     and the spacing still there; the sentence; the file without the pattern. Then Return,
     Save: the file holds the pattern, and its volume is the hand figure.
   - The Edges panel open on a Fillet with a piece added or replaced, Save; then Finish,
     Save.
   - A radius typed into a Fillet's field and not entered, the caret still in the field:
     Cmd-S by the key. Then the same by the toolbar's Save. The same file, hands and words.
   - Text that is not a number in that field ("-"), Save by both routes.
   - A Hole submitted and Save pressed at once: what the bar says, what the file holds, and
     after the Hole lands: is the document marked changed, and does a second Save hold it?
   - A handle held in a drag, Save.
2. **Put each rule's repair back out** and see its cells fail: in a private copy with a
   target folder of its own, or in your worktree while nothing of yours runs, restored
   after. The engineer's hand-back says which change holds which rule. Give the counts. A
   rule whose cells do not fail with its repair out is a finding.
3. **Does the table assert the law or record the build?** Read `law.rs` against the seven
   rules: for each rule, which assertion holds it, made from the lists; and whether any
   class of states is let off by an exception the law does not have. Count the cells of
   `cells.txt` whose hands after Save are not the hands before, and say for each class why
   the law allows it.
4. **One step to the side.** Yours to choose; at least these:
   - Save twice in a row with a form open; Save, then Escape: is the document what it was
     before the tool, and is it marked changed or not, rightly?
   - Save, then Undo and Redo: is a typed value that Save entered one step of Undo, and
     does Undo take back nothing else?
   - Save with a tool in hand, then end the app by the remote client's `crash` (allowed
     for this one probe; every other window is ended by `quit`) and start again on the
     same folders: what does recovery offer, and is anything offered that was never
     in the document, or anything lost that was (the branch changes `disk/recovery.rs`:
     read that change line by line and say what it is for).
   - Save while a part is still being rebuilt ("Waiting for the body of ...", "Solving
     sketch"); Save held behind a close of a sketch (decisions N-276, N-281).
   - Save inside a sketch with a dimension's text typed and not entered; with a Line chain
     in hand; with a Path in hand.
   - Save with Sketch on Face in hand (merged from `main` since the law was written): the
     tool still in hand, the cue back on the bar.
   - Save in a document that has no path: it must not open the system's file panel under
     you. **Do not press it on a window**; read the code and the table's cell for it and
     say what they do.
   - The title bar's "*" after each of the above: does it say the truth about the file?
5. **The words.** Each sentence after "Saved <file>": true, said once, three lines at most
   at 900 wide? Is anything said when nothing is open?
6. **What else moved.** Every expectation of an existing test or demo that the branch
   changed (`git diff main...1cd889f2` outside `savehand`'s own files): is each justified by
   the law in one sentence? `layout.rs` and `main.rs`: what changed and why?
7. **The record.** The changelog's piece against the build: every sentence true?
8. **The seam** (rule 3 of AGENTS.md) and rule 4 (the UI thread never blocks: does Save
   wait for anything it did not wait for before?).

## Runs (four threads)

`visit::tests::savehand` whole; the modules the branch touches by narrow filters
(`commands::`, `file_commands`, `fields`, `disk::`, `sketch_tools::` exits); five demos
that press Save (`grep -l "Save" demos/*.sh | head`) by `tools/gate/demos.sh`. **Not the
app's whole crate and not all the demos:** the engineer ran them at this head (its
hand-back has the counts) and the architect runs them on the merged tree. Build first:
`cargo build --release --offline -p solid -p solid-remote-client` and
`cargo test --release --offline -p solid --no-run`.

## Report

Your final message is the report, at most 500 words: the verdict line; each replay in a
line (hands, words, file); the rule-outs with counts; what `law.rs` asserts and what it
lets off; each side step in a line; each finding, most serious first, with how to see it
again; the runs with counts; **every probe you did not run**; that your worktree is clean
and nothing of yours is running. You cannot write files under `docs/`; your message is the
report. Times from `date`.

**You commit nothing and change nothing on the branch**: where the rules below say "your
branch" or "your report folder", read "your worktree, left as you found it" and "your
scratch folder".

## Rules that are not negotiable (nothing mechanical holds you to them: you are trusted to)

- **Edit files only in your worktree and in your report folder; tools (cargo, git, the app,
  the demo scripts) may write where they normally write.** Nothing is changed in the shared
  checkout (/Users/edwardtan/git/solid-new itself), in another worktree, or under
  `docs/notes/`. Do not wrap your commands in a sandbox of your own.
- You commit on your branch, with the git identity that is configured (no `-c user.name`).
  Never `main`. Never push; never rewrite history; never a bare `git stash`. Commits stay
  local.
- **The application's binary has no `--help`: `solid --help`, a bare `solid`, or any flag it
  does not know opens a real window on the owner's screen.** Start the app only hidden, with
  private folders and a file path:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<report folder>/data SOLID_LOCK_DIR=<report folder>/locks ./target/release/solid --remote <a new path or a COPY of a file, in your report folder> > app.log 2>&1 &`
  It prints `[makepad-remote] pid=N`. Drive it with `./target/release/solid-remote N <command>`
  (`help` lists the commands) and **stop it only with `./target/release/solid-remote N quit`**,
  then confirm with pgrep that it has gone. Never `kill` or `pkill` anything. Never touch a
  `solid` process you did not start. Never press Open, Import STEP, Save As, Export STL or
  Export STEP in a window (they open the system's file panel on the owner's screen); never
  Save a document with no path.
- No network requests, no installs, no external crates. Never type `patch` (in the owner's
  shell it is an alias that fetches from the network): use `git apply`, `git apply -R` or
  `/usr/bin/patch`. Nor `log`, `ni`, `ns`, `nrb`, `nrd`, `myip`, `myip2`.
- `../mp/makepad`, `../mp/relax` and `../solid` are read-only. No change under `vendor/`.
- Do not use any tool that looks at or drives the owner's screen, mouse or keyboard.
- Offline builds. **Your share of the machine is four threads: export `CARGO_BUILD_JOBS=4` and
  `RUST_TEST_THREADS=4` before every cargo command, the demo and volume scripts included**
  (decision N-195: the machine has 18 cores and up to five workers; a test binary otherwise
  starts 18 threads of its own, and three whole runs at once put the load at 75). The machine
  is shared with up to four other workers: one heavy run at a time; narrow tests while you work; the whole runs once, on the final
  head. A long run is waited for in the foreground (give it the time it needs: the app's
  whole crate can take forty minutes on a busy machine); nothing of yours is left running
  when you end, and nothing is started detached (`nohup`, `disown`) but the hidden app.
- A rule-out (putting a fault back to see a test fail) is never made in the tree a run is
  building from: use a private copy in your report folder with a target folder of its own
  (`git archive HEAD | tar -x -C <copy>`), or make it only when nothing is running and
  restore the tree before the next run (`git status --short` empty).
- A test waits for what it can observe and never sleeps; a test's temporary folder comes
  from `TempPlace` (AGENTS.md, "Checking the running app").
- "A repair is done when its test fails with the repair taken out": show that by a run, for
  each repair, in the hand-back. A test that fails only because a wait ran out does not
  count.
- Honest reporting: a failure is reported as a failure, a check you did not run as not run.
  Times come from `date`; every figure from a command's own output.
- `AGENTS.md` in your worktree may be older than `main`'s in its lines on which agents work
  here (the owner changed them on 2026-12-11: Codex agents and Claude subagents both do);
  every other rule in it binds you, and `git merge main` brings the current text.
