# focusheld1, stage 1: a field the app gives the keys to holds them (a measurement, no source changed), 2026-12-20 (decision N-632)

You are a fresh engineer. This stage measures and explains; it
repairs nothing and commits nothing. The repair is stage 2, on what
you find.

## What was seen, twice, on `main`

1. **The name for a copy** (review CT, today;
   `docs/notes/2026-12-20/review-ct-fieldundo1-round7-report2.md`,
   "Met on the way"). A part is open from a file; a body is selected;
   another program replaces the file on disk; Cmd+S says the file
   changed on disk; the person presses "Save Under Another Name". The
   bar says "Enter a new filename or a full path" and the New
   filename field appears. `app/src/disk/recovery.rs` (about line
   152) calls `set_key_focus` on that field. But the key focus is on
   nothing: typed letters go nowhere, and **Backspace deletes the
   selected body** ("Deleted Part 1 (Box 1)"). The toolbar's Undo
   brings it back. A person who types a name and corrects a slip
   loses the body they had selected.
2. **A Sketch Row's Direction field** (review CT's first pass, N-623,
   queued as `rowfocus1`;
   `docs/notes/2026-12-20/review-ct-fieldundo1-window-pass-report.md`).
   It could not be given the focus by a click or by Tab; the keys
   went to the document, once undoing a circle and once making a
   sketch.

Both were seen in hidden windows through the remote client. Nobody
has tried either with a mouse in hand.

## What I want to know

**A. The class.** Every place where the app shows a text field and
means the next keys for it, and every text field a person can reach.
Generate the list from the code, not by hand: the calls of
`set_key_focus` on a text field under `app/src` (there are 44 calls
of `set_key_focus` outside the tests; most give the keys to the
viewport or a button, and those are not the class, but list which
are which), and the app's own lists of fields (the panel's fields,
the sketch bar's Size, the pick fields, the pattern forms, Row and
Ring, the dimension's ask, the copy's name, the recovery's field).
For each field, by each way the keys are meant to arrive (the app's
own request when the field appears; a click in it; Tab into it; the
button or key of its route):

- where the key focus is afterwards;
- whether typed letters land in the field;
- if they do not: what Backspace, Delete, Return, Escape, Cmd+Z and
  a letter each do to the document, with the status line, and
  whether Undo brings it back;
- whether it is the same with a body selected, with a sketch open,
  and with nothing selected.

Write each row down before you try it and complete it after. A
measurement has no stop on what it finds: finish the table.

**B. The cause,** for every field that does not hold the keys, with
file and line: asked before the field is visible or enabled; asked
and then taken away in the same event by a later request (for the
viewport, say); a field that is disabled; something in the platform
(`/Users/edwardtan/git/mp/makepad`, read-only: read it, cite it,
never edit it).

**C. The remote client and a person's hand.** Read how the remote
client's `click` and its keys reach the app, against how the mouse
and the keyboard do. For each row say whether a person would meet
it, and how sure that is from the code. What cannot be known without
a hand on a mouse, say so plainly; I will have it tried.

**D. What a repair would be,** cause by cause, and what each costs;
and one sentence that would hold the class as a rule (for example:
"while a field is shown for typing, a key that is not for it changes
nothing in the document"). Do not build it.

## How

- A worktree of your own:
  `/Users/edwardtan/git/solid-new/.worktrees/new/trialB`, on a new
  branch `focusheld1` at today's `main`, with the app and the remote
  client already built there this morning. Change no source in this
  stage. Probe scripts and private tests stay out of the commit;
  keep them, your table and your logs in your scratch folder
  `/private/tmp/claude-501/s/283008210176/scratchpad/opus/focusheld1/`.
- The reviewer's driver and cases, to save you an hour:
  `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-ct/`
  (`drv.py`, the `g6*` cases for the copy's name). Copy what you
  use; do not edit files there.
- **Windows hidden only**: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a
  file path, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`, ended
  with the remote client's `quit`, never `kill` or `pkill`.
  `solid` has no `--help`: `solid --help`, `solid` alone or an
  unknown flag opens a real window on the owner's screen. Never
  press Open, Import STEP, Save As, Export STL or Export STEP (they
  open the system's dialog on the owner's screen); never Save a
  document that has no path. The copy's name is reached only by the
  route above, inside the window, and a copy is written only into a
  folder of your own.
- Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in front
  of every cargo command, one at a time, in the foreground. If you
  run the app's test binary, read
  `ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`
  first, start only while it prints 0 or 1, and write the count
  beside the run.
- The shell has about 550 aliases (`patch` fetches from the network,
  `cc` is `cargo clean`, `grep` is another program): use
  `/usr/bin/grep`, `/bin/cp`, `/bin/rm`, and no short bare word as a
  command. Nothing is pushed, installed or fetched. Do not start
  other agents. Never edit or build in the shared checkout
  `/Users/edwardtan/git/solid-new` itself.

## Hand back

Your last message is the report and its only copy: times from
`date`; the table's counts first (fields in the class; that hold the
keys by every way; that do not, by which way; of those, where a key
changes the document, and where that is not undone by Undo); the two
sightings as you reproduced them; the causes with file and line;
what a person would meet and how sure; the repairs and their costs;
the rule in one sentence; the windows you opened and that each was
ended by `quit`; what you did not try; `git status --short` (empty).
