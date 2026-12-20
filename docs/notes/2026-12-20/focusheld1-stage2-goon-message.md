# focusheld1, stage 2: a short go-on before the review (to the same engineer), 2026-12-20 (decision N-643)

Your stage 2 is in and saved
(`docs/notes/2026-12-20/focusheld1-stage2-report-opus.md`). The
design is the one I wanted: one helper that gives a field the keys,
a source guard that makes it the only way, a table from
`layout.rs`'s own list. The harness fault you withdrew, the guard you
got wrong and caught, and the three parts you took out because no
row needed them are the right calls. Four things before a reviewer
reads it; they are small, and I would sooner have them in than have
the reviewer find them.

## 1. A row that was not shown says nothing, and the table lets it

`the_table_reaches_every_declared_field_and_choice_button` asserts
that every declared field **has a row**. `table()` counts a row whose
field its form does not show apart from the red ones, and 324 of the
906 rows are such. So a field all of whose rows are "not shown"
passes, and the test's name says more than it holds. You met it
yourself: the Extrude form's choice fields are not shown, and you
took "an Extrude's End" out of the changelog because nothing showed
it.

Asked: the table fails, naming it, for

- a declared text field that no shown row held;
- a choice button that no shown row held by `Button` and by
  `Pressed`;
- a field with a choice button that no shown row held by `Click`;
- a place where the app gives a field the keys (your `Site`s) that
  no shown row went through.

Say what that turned red before you added forms: the list is the
finding. Then add what is missing.

## 2. An Extrude's End

The form's comment says "The properties of an Extrude, whose End has
a list", and its choice fields are not shown. Make the form show it
(whatever makes an Extrude's End a choice a person can open), let
the table hold it, and try it in a window with the strays. If an
Extrude's End cannot be shown at all, say why, and the comment goes.

## 3. The Mirror's "Plane ▾"

You list it as not covered: a key on it reaches the part, as on
`main`. It is not a choice field's button in `layout.rs`, but to a
person it is the same thing: a ▾ pressed, a list open, and Backspace
deletes the body. Bring it under the same law, a key there does only
what a button does, with rows (`Pressed`, and by Tab if Tab reaches
it) and the strays in a window. If that is more than a small guard
and its rows, stop and say what it costs.

The toolbar's Tab stops stay as on `main`: a shortcut that acts while
a toolbar button has the focus is what a person expects, and it is
not this class.

## 4. Two source guards that were not in my list

My briefs named seven; there are at least two more that read the
app's sources (decision N-641). Run, on your head:

- `sketch_tools::relations::close_tests::worker::exits::`
- `refresh::tests::approx1::`

The first is **expected red on one entry**: `fieldundo1`, which your
branch carries, moved `finish_sketch`'s call from `sketch_command`
into `sketch_command_result` and its record was not updated
(`sketch_ui.rs sketch_command_result finish_sketch` in the code,
`sketch_ui.rs sketch_command finish_sketch` in the record). That is
being repaired on `fieldundo1` and is not yours to touch. Anything
else red in either is yours: say so first.

## Runs and rules, as before

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in front of
every cargo command, one at a time; before every run of the app's
test binary read
`ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`,
start only while it prints 0 or 1, and write the count beside the
run. `tests::focus_held::` whole, `tests::sources::`, the seven
guards, the two above, and the modules whose code you touch again.
Take-outs for what you add (the new assertion with a form removed;
the Mirror's guard), each alone, red on content, then restored and
run green.

Windows only hidden, with `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a
scratch file path and private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`;
`solid` has no `--help` (`solid --help`, `solid` alone or an unknown
flag opens a real window on the owner's screen); ended by the remote
client's `quit`; never `kill` or `pkill`; never Open, Import STEP,
Save As, Export STL or Export STEP; never Save a pathless document.
`/usr/bin/grep`, `/bin/cp`, `/bin/rm`. Nothing under `docs/` or
`vendor/`, nothing in the platform, nothing pushed, installed or
fetched, no other agents. Commit on `focusheld1` in `trialB` only.

## Hand back

Your last message is the report and its only copy, and it may be
short: times from `date`; a finding of your own first; what item 1
turned red; the table's counts (rows, held, red, not shown) before
and after; items 2 and 3 as done or costed, with the window's lines;
item 4's two results; the take-outs with their panic lines; every
run with exit, passed, failed, ignored, seconds and the count you
read; the windows opened and ended; what you did not run;
`git log --oneline b5dc19e9..HEAD`; `git status --short` (empty).
