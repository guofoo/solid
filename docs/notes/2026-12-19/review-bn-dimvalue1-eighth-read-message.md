# Review BN, eighth read: dimvalue1 with everything in it, on the trial with today's `main` (message to the Codex reviewer), 2026-12-19 (decision N-513)

Your seventh report ("Not clean": Save sends an ask's value, and a
double click with an accessibility change in the solve saves [44, 16]
for [44, 2]) went back as one ruling and one round. Since then the
branch has taken `main` in twice, and `main` has moved again. **This
read is of the trial, not of the branch's head:**

    trial/dimvalue1-main2 = c4554fb6
      parents: main f9e13511, dimvalue1 6271e18f

Take it into a private folder of yours
(`git -C /Users/edwardtan/git/solid-new archive c4554fb6 | tar -x -C <folder>`)
and build there. The engineer's worktree
(`/Users/edwardtan/git/solid-new/.worktrees/new/trialC`, `dimvalue1` at
`6271e18f`, clean) is not edited. This read's report is `report8.md` in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-dimvalue1/`.

## What happened since your read

Read these rows of `docs/DECISIONS.md` in the main checkout
(`/Users/edwardtan/git/solid-new`, never edited) before anything:
**N-450, N-453, N-463, N-487, N-513.** And, in `docs/notes/`:

- `2026-12-18/dimvalue1-round8-message.md`,
  `2026-12-18/dimvalue1-round8-handback-codex.md` (evidence in
  `dimvalue1-round8-evidence/`): round 8, `c79188c7`.
- `2026-12-18/dimvalue1-merge-main-message.md`,
  `2026-12-18/dimvalue1-merge-main-handback-codex.md`: the first merge,
  `69e10a22` (`gatefew1` stands at the same door of the window).
- `2026-12-19/dimvalue1-merge-main2-message.md`,
  `2026-12-19/dimvalue1-merge-main2-ruling-message.md`,
  `2026-12-19/dimvalue1-merge2-report-codex.md`: the second merge,
  `6271e18f` (`finishsay1`'s record of what a person typed in a panel
  field; six decimals).

The engineer's files are in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/dimvalue1-r6/`.

The trial is mine: `main` now also holds `removealone1` and
`shellexact1`. Only the changelog conflicted (both entries kept, no line
of either side removed). `app/src/tests/sources.rs` merged by itself
(`main` added 46 lines there, the branch 43). The branch touches `app/`
and `crates/viewport` only; the engine, the model and the kernel are
`main`'s.

## The laws you are judging against

1. **Law S (b)** as in the seventh read's message: from the send of a
   value until its answer the window takes no input a person makes; the
   list of what stays live is unchanged.
2. **S (b) is of the send, whoever makes it (N-450).** Whether a
   worker's edit is the ask's is decided where the edit is made, from
   the field's state or an argument the function cannot be called
   without. No caller attaches it afterwards. A source check fails on a
   caller that is not listed.
3. **The order at the window's door (N-453):** the record of where a
   press began sees every event first and takes nothing; then the ask's
   filter, and what it refuses goes no further; then `main`'s handling.
   The two waits (an ask's, and an Edit Sketch request's) never meet.
4. **The cell of N-463:** a double click on a driving dimension's label
   in the document view opens the value's ask, and the bar reads the
   ask's sentence.
5. **Numbers (N-396, N-401, N-487).** The Value field and every
   sentence that repeats it show six decimals, by the model's
   `field_number`, for display only. **A stored number is never changed
   by an end made without typed text**: Return, Tab, a click away, Save,
   Cmd-S, Close then Cancel, Escape, on a small sketch and on one sent
   to the worker. Whether a person typed is `main`'s record
   (`PanelText::edited`), never a comparison of texts. Typed text is
   taken, also when it equals what the field shows.

**Decided, not a finding by itself:** everything listed so in the
seventh read's message; a key pressed inside the wait and held past the
answer types after the answer (N-453, in the changelog); a refused
Save's note speaks of typing; an unsupported accessibility action on Fit
clears the note; a length under 0.000001 mm from a file edited by hand
reads "Escape to keep 0" while a typed 0 is refused (N-487, in the
changelog).

## What I ask of this read

1. **Your seventh finding by your own steps**, on 200 curves, both
   fields, the Save button, Cmd-S and the menu's command: the file holds
   [44, 2], no second ask opens. A sample of your fourth to sixth reads'
   cases.
2. **The senders, from the code and not from the engineer's table.**
   List yourself every call on the trial that starts a field's dimension
   edit or makes the worker's edit. Cross each with the inputs of a
   wait. Then add a sender the source check does not list and see the
   check fail.
3. **Each repair put back, alone, and restored:** round 8's two
   take-outs; the second merge's record of typing (take it out: an
   untouched end must then write six decimals into the file and
   `untouched_ask_preserves_the_stored_digits_on_disk`,
   `app/src/dimensions/ask_ends.rs`, must fail on that).
4. **One step to the side.**
   - *Numbers.* Stored numbers of your own choosing (not the engineer's
     two), lengths, an angle, a radius and a diameter, a negative one
     where the model allows it, through every end made without typed
     text on both paths, read from the saved bytes. A second dimension
     of the same sketch that nobody touched.
   - *What counts as typed.* The engineer changed, in the merge, how a
     draft standing in Size is adopted by Value (its report: 96 cells
     were red, "an inherited Size draft counted as a new insertion").
     Read that change and try it both ways: nothing a person did not
     type becomes a value, and nothing a person typed is dropped. Also:
     text typed and deleted back; the same digits typed over a selection;
     a paste; Cmd-Z in the field; an accessibility value set to the text
     already shown; a retry after a refused value. Report what the file
     holds in each. It is a finding where a stored number changes with
     no text given in that visit, or a given text is lost.
   - *The door.* A press that begins before the send and ends in the
     wait; the cell of N-463 and what a Save after it writes; each way to
     ask for Edit Sketch from inside a sketch during a wait.
   - *The visit.* `main`'s laws of a panel visit with the ask's field in
     it: Escape, a chain of Tabs, a refused value that keeps its visit.
   - *Where today's `main` meets the branch.* The seven guard groups on
     the trial. One flow of `removealone1` in a window of the trial (a
     pattern removed alone: the original's Chamfer stands), to show the
     merge kept `main`'s side.
5. **The changelog on the trial:** both sides' entries whole; this
   branch's sentences against the build, the still-open list included.
6. **Runs on the trial** (`export CARGO_BUILD_JOBS=4
   RUST_TEST_THREADS=4`; release, offline; one heavy run at a time):
   `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`;
   the ask's modules
   (`dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: deferred_input::`
   and
   `replies:: visit:: worker_failures:: working_files:: save_hand:: close_prompt:: panel_text::`);
   `editor_entry:: edit_gate::`; `cargo test --release --offline -p solid-viewport`;
   the demos you judge the branch can reach. The whole crates, the
   volumes and all demos run on another machine on this same commit:
   not yours.

## The verdict

A review is clean when it confirms no loss of work and no wrong part or
number (N-101). First line of the report: `Clean` or `Not clean — …`.
For each finding say which it is: **the wait's** (an input taken in a
wait, a second ask, a sender unprotected), **the numbers'** (law 5) or
**the merge's** (something of either side lost or broken where they
meet). N-450 set the limit: there is no ninth round on the wait; a
finding there sends the design back to me. And say, for each finding,
whether `main` does the same.

Then: what held; the take-outs with their panic lines; the runs (exit,
passed, failed, ignored, seconds from `date`); every probe you did not
run.

## Conduct, as before

Hidden, private windows only (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a
file path, `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of your own), each
ended with the remote client's `quit`. `solid` has no `--help`: a bare
`solid`, `solid --help` or an unknown flag opens a real window on the
owner's screen. Never Open, Import, Save As or an export; never Save a
document without a path. Never a bare `patch` (use `git apply` or
`/usr/bin/patch`). Never `kill` or `pkill` in any form. Nothing in the
main checkout or in a worktree is edited; no commit. Your last message
is the report's text.
