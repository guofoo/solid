# fieldundo1, round 7: an exit that had a field's text and wrote nothing with it has refused it (to a fresh engineer), 2026-12-20 (decisions N-618, N-616, N-489, N-457, N-101)

You are a fresh engineer on a branch that one engineer has carried
through three stages and six rounds. The rule here is that after a
third round on one class of fault the work goes to someone new, briefed
from the reviewer's report. That is you. Read before you change
anything; measure before you repair.

## The branch in ten lines

`fieldundo1` repairs a fault of `main` that writes a number nobody
typed: a text field's Cmd+Z reached back past the exit that took its
text, and the next Return wrote what it brought back. **Law U: a
field's Undo and Redo reach only what was typed in the present visit
of the present binding.** In the code (`app/src/panel_text.rs`):

- the door, `open_panel_visit`, sees every event before the widgets:
  a visit ends when the focus leaves the field, and a new visit begins
  with an empty history (`break_history`);
- law U (b): an exit that takes the text ends the visit, also when the
  focus stays (Save, Cmd+S);
- law U (e): a draft its form refused, still in the field, is the same
  visit and keeps its history, wherever the focus went;
- law U (g): the fifteen fields the panel's texts do not hold
  (`UNHELD`: the sketch bar's Size, the form a command opens before
  its picks, a Sketch Row's fields, the name for a copy, the placement
  fields) are under the same law at the same door; for them a refusal
  is remembered only because the exit said so, through
  `answer_fields(cx, keys, Answer::Refused)`.

The tables that hold all this are large and green and they are the
branch's worth: `app/src/refresh/tests/field_numbers/intent/operations/visits.rs`
with `visits/unheld.rs` and `visits/unheld/exits.rs`,
`app/src/dimensions/ask_ends/undo.rs`, `app/src/edge_edit/tests/unheld.rs`,
and the source guard
`tests::sources::every_exit_of_a_field_outside_the_panel_answers_for_its_text`
(`app/src/tests/sources.rs`).

## What the reviewer found

Review CD read rounds 4 to 6 in the app's test binary, on the branch
merged with `main`, with `main` beside it. Its report is the header's
first file; read it whole. Not clean, on one class:

**Where an exit had the Size in hand and refused for a reason that is
not the form's judgement of the number, nothing answers, the door ends
the visit, and Cmd+Z no longer brings back the entry before. `main`
brings it back.** Three ways out, each with a saved figure:

1. **The drawing refuses a click's length.** A Line begun, Size 7
   replaced by 0 or by abc, a click. The bar asks for a positive
   length. Cmd+Z in Size: `main` shows 7 and the retried click saves a
   7 mm segment; the branch shows 0 (or abc) and saves no segment.
   With Return in place of the click both recover 7. The click reads
   the field in `app/src/actions.rs` (about line 358, "With a size in
   the field a click is its Return") and hands the effect to the
   drawing; nothing answers.
2. **A pick is still missing.** Sketch Fillet pressed with nothing
   picked, 7 replaced by 9, Return: the bar asks for the corner. After
   Cmd+Z and the pick the branch saves radius 9, `main` 7. Sketch
   Offset the same way: 13 for 11. `app/src/sketch_ui/picking.rs`
   (about line 274) reads Size and returns for the missing pick before
   the place that answers (line 314).
3. **The support check is running.** The same entries refused by the
   gate ("Checking support edges"): a 9 mm line for 7, radius 13 for
   11. `app/src/edit_gate.rs`, `refuse_unchecked_edit`, answers for
   `Input::TypedSize` and `Input::Picks` and for no field on its other
   kinds (`_ => &[]`): a click with a tool, a command, a pick.

In every case the field shows the number that is then written; what is
lost is what the person typed before. That was the first read's
finding too (decision N-489), repaired in rounds 4 to 6 one way out at
a time.

## Why it kept coming back, and the ruling

The door's default is right and stays: a visit ends when the focus
leaves unless an exit said it refused. The other default would let an
exit that takes and forgets to say so bring back what was already
written, which is the fault this branch exists to remove (and round 4
showed a wrong part from a refusal remembered too widely: read
N-591). But the takes are few and each ends in an edit of the
document; the refusals are every early return on every way out. The
earlier rounds listed refusals of the number and answered them one by
one. That list has no end.

**Law U (h): an exit that had a field's text in hand and wrote nothing
with it has refused it, whatever its reason.** The reasons are not a
list to be completed: the value, a pick still missing, the support
check, the drawing's own refusal, the disk, an empty selection, a
sketch still solving.

**How it is held (N-618 b):**

- An exit that can carry a field of `UNHELD` gives its answer **in one
  place, from its outcome**, so that a new early return cannot leave
  without one. Two places already do this and are the pattern:
  `sketch_ui.rs:879` (`if cleared { Took } else { Refused }`) and
  `sketch_ui/picking.rs:314` (`if edited { Took } else { Refused }`).
  Where a function returns its answer and its one caller hands it to
  the door, the compiler holds the class: a `return` with no answer
  does not build. Where that shape does not fit (an edit that is
  answered later by the sketch's worker), say what holds it instead.
- **The gate answers for the text of whatever input it refuses**, with
  no kind left out.
- The mechanism is yours. Measure first, then choose, and say why.

**What does not move:** the takes. Every table of the branch stays
green, cell for cell; law U (a) stays (a field the focus left with
nothing asked of its text has ended its visit; a refusal keeps the
visit of the last field alone, N-591).

## What is asked, in this order

**1. The list, by reading the code.** Every place where an exit comes
to hold the text of a field of `UNHELD` (it reads the widget, or is
handed the text): the function, the field, what brings it there
(Return, Tab, a click in the view with a tool, a pick, a command's
button, the form's button, Save, Cmd+S, a click on the tree or the
toolbar), and every way it can end: took; found nothing to change;
refused, by each reason the code has; closed. For each ending: does it
answer today, and where. The source guard's list of readers and its
nineteen exemptions are a start, not the answer: the reviewer found
three exemptions whose stated reason its findings contradict
(`viewport_actions`, `size_action`, `enter_form`).

**2. The table, generated from that list and from the code's own
enums** (`edit_gate::Input`'s kinds, `SketchTool`, the pick commands,
the forms' field lists `SIZE_FIELD`, `PICK_FORM_FIELDS`, `COPY_FIELDS`,
`conflict_name`): each exit by each way of ending without a write, on
the branch and on `main`. A cell is: an entry typed, replaced by
another, the exit refused for that reason, the field entered again,
Cmd+Z, the exit retried, the document saved. It asserts **on the saved
file against a hand figure** (the 7 mm segment, radius 7, radii 4 and
11, the line ending near (−54.176, −56.117)) and on the field's text
after Cmd+Z. Counts: the entry comes back; it does not and `main`'s
does (**the fault**); neither build's does (`main`'s own: listed, not
repaired here). The reviewer's cases are among the cells and must be
red before the repair. Its probe sources are in your folder
(`cd2-form.rs`, `cd2-ask.rs`, `cd2-record.rs` and the rest): read
them for how a cell is driven in the test binary with real widgets;
write your own.

**3. The repair, by the law.** After it the second count is 0. No
table of the branch loses a cell.

**4. Take-outs.** Each answer you add or move, out alone: its cells
red, the panic line; restored, green. The reviewer's eighth take-out
(the Took of a sketch command) was red only in a probe of its own
(`cd2-record.rs`, "the refused Size record survived Line"): bring that
probe in as a test, so that the Took is held.

**5. The source guard.** The reviewer compiled four ways past it
together and it stayed green (its logs `cd2-guard-*.log`,
`cd2-compiledguard.log`, and `cd2-guard.py` in your folder). Ruled:

- a module is left out as a test's only if **every** declaration of it
  is for tests and no `#[path]` outside test code leads into it;
- an exemption names its function **with its file**;
- an alias of a field's name is a limit of a guard that reads text:
  say so beside the guard, and where step 3 makes the answer the
  exit's return value, say that the compiler holds what the guard
  cannot;
- the three exemptions above come off the list or keep a reason that
  is true of the head.

Each of the first two with its own small test that is red without it.

**6. The changelog, your branch's entry** ("A field's Cmd+Z reaches
only what you typed in it this time"). The reviewer says it overstates
what a refusal keeps and what Save restores. Make each sentence true
of your head, in the words of someone at the window. One still-open
line stays as the last engineer wrote it: the 56 cells inside the
ask's own refusal (decision N-616, queued as `askundo1`). **Do not
repair those here.**

**7. What the pass in windows found.** A second reviewer is going
through the same list in hidden windows of both builds while this is
written. If its report is in your folder when you start
(`notes/review-ct-fieldundo1-window-pass-report.md`), the header above
says so and its findings are part of this round: each is a cell of
your table.

Do not stop on what a table shows: report it, repair what the round
names, count the rest.

## Your worktree

`/Users/edwardtan/git/solid-new/.worktrees/new/runE`, on `fieldundo1`
at `c11e1b9d`, clean, with a warm build. Commit there. **Merge
nothing:** `main` has moved since the branch took it in only under
`docs/`. Nothing under `vendor/`, `crates/`, `docs/`, `tools/` or
`demos/`: this round is in `app/` and the changelog.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in front of
every cargo command, one run at a time, in the foreground. The app's
test binary is the heaviest thing on this machine and you cannot see
what else is running: build it as seldom as you can and never run two
at once.

1. As you work: your own table's test by its name, and
   `cargo test --release --offline -p solid -- dimensions::ask_ends:: visits:: edit_gate:: sketch_copies::`
   (129 tests, about 23 minutes on a busy machine).
2. The seven guards, on the final head:
   `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
3. Once, on the final head, the modules the branch stands in:
   `cargo test --release --offline -p solid -- refresh:: dimensions:: fields:: edit_gate:: commands:: sketch_copies:: sketch_ui:: recovery:: visit`
   (about 700 tests; it took two and a half hours in round 6. Give it
   the time. One test is ignored by design:
   `law_u_e_the_asks_refused_text_keeps_its_visit`.)

**Not yours:** the app's whole crate, the demos, every window. The
whole run is made on the batch and the reviewer replays in windows.

## Rules

Your sandbox: builds, test binaries (the app's too) and commits; no
app window, no demo script, no process listing. `patch` in this shell
fetches from the network: use `git apply` or `/usr/bin/patch`; never
type a short bare word as a command (the shell has some 550 aliases:
`cc` is `cargo clean`). A test waits for what it can observe and never
sleeps; its temporary folder comes from `TempPlace`. A take-out is
made only when nothing is building, and the tree is restored before
the next run (`git status --short` empty). Times from `date`; every
figure from a command's own output. Nothing is pushed.

## Hand back

`report.md` in your folder and your last message the same text: start
and end from `date`; a finding of your own first, if the table gave
one; the list of step 1 (how many exits, how many endings, how many
answered before and after); the table's three counts on `main` and on
your head, before and after, with the reviewer's cases by name; the
mechanism you chose and what the compiler now holds; the take-outs
with their panic lines; the guard's changes and their tests; the
changelog's sentences, before and after; the runs with exit, passed,
failed, ignored and seconds, and how many times the app's binary was
built and run; every check not run;
`git log --oneline c11e1b9d..HEAD`; `git status --short`.
