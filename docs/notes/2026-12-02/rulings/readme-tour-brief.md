# The README, followed to the letter, on the build of 2026-12-02 23:44 (v0.33, in its release check)

You are a person who has just been handed a CAD application called Solid and its README.
You do exactly what the README says, in its order, and report every place where what it
says and what the app does are not the same. Findings only: you change nothing in the
repository and fix nothing.

## Why this matters

The product is graded, and the first row of the grade, 25 points of 100, reads: "It does
what it says: every demo script and the README's tour, on the real window, in the hands of
someone who did not write it." The demo scripts are run by machine before every release.
The README is not: it was written by a dozen engineers over a few days, each adding the
lines of one version, and nobody has followed it from the top since. Thirty-odd versions
later a sentence in it may name a button that was renamed, a field that became a list, a
step that now asks a question, a number that is no longer what the window shows. The last
row of the grade, 10 points, reads: "The record is honest: the README matches the build."
You are the check of both.

## What you have

- The app, a fixed build that will not change while you work:
  /Users/edwardtan/git/solid-new/.worktrees/tester/target/release/solid
  Do NOT run cargo or rebuild anything. Other work runs on this machine, so it can be slow:
  wait up to 30 seconds before calling something a hang.
- Start it with its window hidden, always, with private folders, and always with a file path:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<your work folder>/data SOLID_LOCK_DIR=<your work folder>/locks /Users/edwardtan/git/solid-new/.worktrees/tester/target/release/solid --remote <file.solid> > app.log 2>&1 &`
  It prints `[makepad-remote] pid=N`. A file that does not exist yet is created on Save.
- Drive it with /Users/edwardtan/git/solid-new/.worktrees/tester/target/release/solid-remote N <command>.
  `help` lists the commands. The ones you need: `ui find role=static_text` (every text in
  the window), `ui find role=button`, `ui act q='role=button name="Extrude"' press wait=1`,
  `ui type ...` for fields, `mouse k=move|click x=.. y=..` and `click x= y=` in window
  points for the view, `key ...`, `grab out=frame.png` (a picture of the window; look at
  your pictures with the Read tool), `quit`. Read two demo scripts to learn how clicks,
  fields, lists, menus and waits are done:
  /Users/edwardtan/git/solid-new/.worktrees/tester/demos/v0.33.sh and v0.28.sh .
- What you follow: /Users/edwardtan/git/solid-new/.worktrees/tester/README.md , all of it:
  "What it does today", "Try it", "Checking it". And for each of the last five entries of
  /Users/edwardtan/git/solid-new/.worktrees/tester/CHANGELOG.md (v0.33, v0.32.2, v0.32.1,
  v0.32, v0.31.3), every sentence that tells a person what to press. The samples it names
  are under /Users/edwardtan/git/solid-new/.worktrees/tester/samples/ : copy a sample into
  your work folder before you open it, and never save over the original. Do not read source
  code or docs/ : you are a reader of the README.
- Your work folder, the only place you write:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/tour
  Pictures go in `pics/`.

## Rules that are not negotiable

- Never press Open, Import STEP, Save As, Export STL or Export STEP in the window (they open
  the system's file panel on the owner's screen), and never press Save on a document with no
  path. Where the README tells a person to press one of these, do the same thing from the
  command line if there is a way (`solid part.step` opens a STEP file as a new document when
  started with `--remote`; `solid --export-stl out.stl part.solid` and
  `solid --export-step out.step part.solid` export), say that you did, and report that
  sentence as "not followed on the window: it raises a file panel".
- Where the README gives a command line (building, running, the remote client), check that
  the command exists and its words are right by reading `--help` output or the files it
  names; do not run cargo.
- Stop every app you start with `solid-remote N quit` and confirm with pgrep that it has
  gone. Never use kill or pkill. Leave no process behind. If the window asks Save, Do Not
  Save or Cancel on the way out, answer it.
- No network requests. Change nothing under /Users/edwardtan/git/ .
- Honest reporting: what you could not do is reported as not done, with why. Read the clock
  with `date` at the start and at the end and report those two times; do not estimate.

## What to do

Go through the README from its first line to its last. For every sentence that says what
the app does, what a person presses, what the window then shows, or what a command prints:
do it, and write one line: the sentence (shortened), and **as written**, **differs** (what
the README says, what happened, the picture), **cannot be done** (why), or **not followed**
(a file panel, cargo). A number the README gives (a volume, a count, a version, a file
version) is compared with what the window or the file shows. A name of a button, a field,
a list entry or a menu entry is compared letter for letter. Then the same for the how-to
sentences of the five changelog entries.

Then, in ten minutes, the reverse: five things the window offers (buttons, list entries,
menu entries) that the README never mentions and a newcomer would need.

## What to hand back

Write the whole report to `report.md` in your work folder as you go, with: the two clock
times; the table of sentences (README first, then each changelog entry), in the README's
order; a list of every **differs** and **cannot be done**, worst first, each with the exact
line of the README (its line number) and the words that should replace it; the five things
the README does not mention; and what you did not get to.

Your final message is a digest in at most 350 words: how many sentences you followed and
how many were as written; each **differs** and **cannot be done** in one line with the
README's line number; the five missing things; the two clock times; the path of
`report.md`.
