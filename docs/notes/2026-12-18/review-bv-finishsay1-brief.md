# Review BV: finishsay1, round 4 and its follow-up, a third read by a fresh reviewer (brief to an Opus reviewer), 2026-12-18

You are a reviewer on Solid, a 3D CAD application in Rust on Makepad. You wrote
none of this branch and start without its author's context; that is on purpose.
Two earlier reads of it were made by another reviewer (review BT); you are fresh
eyes for the third. You do not repair anything: you read, you run, you try to
break it, and you report.

- The branch: `finishsay1`, at `bf063ea3`, in the worktree
  `/Users/edwardtan/git/solid-new/.worktrees/new/port1` (clean). You may build
  and run tests there (cargo writes under its `target/`); **you change no
  tracked file there and make no commit.**
- The main checkout `/Users/edwardtan/git/solid-new` is read-only for you.
- Your folder, for notes, scripts, private builds and evidence:
  `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-bv/` (make it).
  Your report goes there as `report.md`, and your last message is that report
  in full.
- The earlier reviewer's folder, to read and to borrow scripts from, never to
  write in: `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-finishsay1/`
  (its `round3/head` is a 5.8 GB build of an older head: do not copy it).
- **Read `/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md` first,
  whole. Those rules bind you**, except that as a reviewer you commit nothing.
  Also `AGENTS.md` in the worktree.
- You work alone: start no subagent, use no browser and no computer-use tool,
  make no web request.

## What the branch is

Three things that Solid said wrongly or lost: what Sketch on Face says of a pick
it cannot use; the words that say how a feature was constructed ("(full
circle)", "(stops short)", "(pointed)"), which must reach the person; and what a
field writes back when a person leaves it. The last is where the rounds went: a
field shows a stored number to six places, so a field that writes back whatever
it shows rounds the stored number, and a field that writes nothing loses what
was typed.

## Read, in the main checkout

- `docs/DECISIONS.md`, rows N-372, N-387, N-394 (what was built first), N-396
  and N-415 (the first reviews), N-427, N-428 (law N (c) made exact, law N (d)
  with F, a finding listed), N-437 (round 4, and the hole I found by reading),
  N-439 (the follow-up in).
- The two earlier reports: `docs/notes/2026-12-16/review-bt-finishsay1-report.md`
  and `review-bt-finishsay1-report2.md`, with their evidence folders beside them.
- The engineer's hand-backs: `docs/notes/2026-12-16/finishsay1-round4-handback-codex.md`
  and `docs/notes/2026-12-18/finishsay1-round4-followup-handback-codex.md`; what
  it was asked: `finishsay1-round4-message.md` and `finishsay1-round4-message2.md`
  in `docs/notes/2026-12-16/`.

## The laws you are judging against

**Law N (c) (N-428).** A field writes what it holds when (1) its text is not the
text it was given, or (2) it is, and the person's last change to it put
characters in (typed, pasted, composed, set by the remote). A change is an
operation that altered the text or put characters in: Backspace with nothing
before the caret, Delete with nothing after, a cut, a paste or an insertion of
nothing is not one. A text brought back to the given by taking characters out,
by Undo or by Redo writes nothing.

**Law N (c) (1) by construction (N-437).** One function hands events to the
widgets; any `Changed` of a bound field whose text is not the given records a
write, whoever delivered it, and never clears one.

**Law N (d) with F (N-428).** The construction word is never what the bar cuts:
a name before it is shortened in its middle; the order of the sentence is
unchanged.

**Decided and listed, not findings by themselves:** two long names alike at both
ends read alike when shortened (BT's third finding of its second read; in the
changelog); what `main` does too is not this branch's (list it apart).

## What I ask

1. **The known faults, replayed by your own hand** in hidden windows (the rules
   say how a window is started and ended): BT's first read's four findings and
   its second read's two (Cmd+A, Left, Backspace; Cmd+A, Right, Delete; an empty
   remote insertion; each through Return, Tab, a click into another field and
   Save, on Angle 359.9999996, Length 19.987654322, X 9e-7, Diameter
   2.123456789: read the saved bytes; the 150-character source name at 483
   points); and the loss of N-437 (the close prompt or the conflict question up,
   the field clicked again, Backspace, then the prompt's Save; a typed digit
   undone).
2. **Each repair put back, alone, to see its test fail on content** (the
   hand-backs list five take-outs): in a private copy of the head in your
   folder with a target of its own, never in the worktree.
3. **One step to the side.**
   - *A change the door does not see.* Read `app/src/panel_text.rs`
     (`dispatch_panel_event`, `apply_panel_request`) and where `Changed` is
     collected (`apply_actions`). Then ask of every road by which a field's text
     can change (read the platform's field, read only, at
     `/Users/edwardtan/git/mp/makepad/widgets/core/src/text_input.rs`): is a
     text that differs from the given written at every exit (Return, Tab, a
     click away, Save, Cmd-S, the close prompt's Save, an exit queued behind a
     solve)? This is the direction that loses what a person typed.
   - *The same characters put in.* The whole text selected and the same text
     typed over it, pasted over it, set by the remote, composed. Law (2) says
     each writes. Say what you could drive and what you could not.
   - *Undo across a write.* 359.9999996 shown as 360; type 11, Return; then
     Undo in the field. What does the field hold, what is written, and what
     does `main` do? I do not know the answer; state it with the saved bytes.
   - *The decision belongs to its field and its row.* A field edited and brought
     back, then another row selected; the focus moved by Tab without a write and
     back; two fields each with a decision; the same field under a prompt and
     after it is dismissed.
   - *Law N (d).* Is the table's list of receipts taken from the source or
     written by hand? Find a receipt with a construction word that the table
     does not hold. Two long names in one receipt; a name with an accented
     letter written as two characters, an emoji: no wrong word, no panic. Widths
     483, 517, 600, 760, 1320.
4. **What the tables prove.** For the operation table (40,176 cells), the 65
   sequences and the 156 hand-overs: where the expected bytes come from; whether
   a cell types through the real events or through the test helper
   `type_into_field`, which sets the decision by hand; what a cell would not
   catch.
5. **The changelog** (the branch's entry) against the build.

## Runs (yours)

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` exported before every cargo command and
gate script; offline; release.

- `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid -- field_numbers::` (about 20 minutes)
- `cargo test --release --offline -p solid -- bar_answers:: bar_fit:: bar_history:: finish::`
- `cargo test --release --offline -p solid -- fields:: panel_text:: patterns:: dimensions:: dimension_edit:: deferred_input:: edit_gate:: actions:: close_prompt:: save_hand::`
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `tools/gate/demos.sh demos/v0.7.sh demos/v0.11.sh` and four more of your choice

Not yours: the app's whole crate, the volumes and every demo on the head merged
with `main`; the architect runs that.

## Your report

First line: **"Clean by N-101"** or **"Not clean"** with the class of what you
found. A review is clean when it confirms no loss of work and no wrong part or
number. Judge this branch against the laws above; what `main` does too is listed
apart, with the build you saw it on. Then: findings, each with the steps, what
was shown and saved, what should have been; what held; the take-outs with their
failing lines; what the tables prove; the runs as a table (command, exit,
passed, failed, ignored, seconds); every probe you did not run; the windows
counted, each ended with `quit` and seen gone; `git status --short` of the
worktree empty. Times from `date`; every figure from a command's own output.
