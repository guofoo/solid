# Review BH of `editwait1`: the second read (to the same Codex reviewer), 2026-12-14

Your three findings were ruled as decision N-343 in
`/Users/edwardtan/git/solid-new/docs/DECISIONS.md` and went back to the engineer. Its
second round is in. This is the second read of the same branch. You repair nothing and
commit nothing.

    worktree: /Users/edwardtan/git/solid-new/.worktrees/tester   (branch `trial/editwait1`, now `e5023207`: `main` with `editwait1` at `1cad8f46` merged in; the merge was clean)
    report: the same `report.md` in your folder, a part headed "Second read"; files under `second/`

Read first: N-343; `docs/notes/2026-12-14/editwait1-round2-message.md` (what was asked);
`docs/notes/2026-12-14/editwait1-round2-handback-opus.md` (what the engineer says it
did). The round is `git diff 24f4b5cc..1cad8f46 -- app demos` (commits `cef44177`,
`99eb7557`, `3cf0fbb5`, and two merges of `main`).

The house rules bind you as before. Three lines were added to them since your first read
(`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`, at its end): the
app's source guards; **the demo scripts are run as they stand through
`tools/gate/demos.sh`, never changed to fit a rule of mine**; and this shell has about
550 aliases, so no short bare word as a command or a helper's name. `main` has no test
known red today: the two you met are repaired and are in the trial.

## What to do

**1. Your three findings, replayed** on hidden windows of the release build of the
trial, with the replays as you left them in your folder.
- A refusal keeps what is in hand: after Undo and after Redo, with a Line and with a Path
  half drawn, Return, Escape and the numpad's Enter are refused and the draft stands;
  after the check the same input ends it: 9 curves and 3675 mm3, 4275 after Redo.
- The rolled-back sketch: Edit Sketch says "Roll forward to change Sketch 3: its support
  edges are checked when it is built"; no figure of the file's pose is shown as a figure;
  no edit is written (a Save leaves the file byte for byte); after Roll Forward 22.5 mm
  and Cut 2 at 75269.425 mm3.
- The ninth door, `start_dimension_edit`: its cells, and by hand once.

**2. The put-backs, each alone**, failing on content and not on a wait: rule 1 out (the
engineer says 14 of 28 draft cells: 6 curves, 3600 for 3675); the rolled-back state out
(41 of 258 and 3 of 15: 5 mm, Ø20, a release written); the ninth door out (2 of 258).

**3. One step to the side of each rule. This is where a third finding would be.**
- *A refusal changes nothing, and what is in hand is part of that.* The engineer's table
  holds Line and Path chains against the keys, the closing click, a typed size and
  Coincident. What else can be in hand in this editor? Take the list from the code, not
  from me (every tool of the sketch toolbar after its first click; a Dimension or a
  relation after its first pick; a drag begun; a field holding a typed value not yet
  entered; a selection of several things), and for each, during a check: every input the
  gate refuses, and every input `sketch_key` handles that is **not** in
  `edit_gate::KEYS`. After the refusal, is the thing in hand what it was, and does the
  same input after the check give the same file as a control that never met a refusal?
- *The gate is open only on a checked answer in hand.* Other ways a sketch's support is
  not the part as it stands: the sketch is the last built row with the bar just under
  it; the bar moved while the editor is open (back, and forward again: does the gate
  open by itself when the answer arrives, with no pick?); a feature above the sketch
  suppressed, failed, or reordered; Roll Back then Undo; a file saved rolled back and
  opened again. For each: what pose does the editor show, what does an edit write, and
  is either a figure of a pose nobody checked? **And the other side: is anything closed
  now that should be open** (a rolled-back sketch that follows no edge of the part; a
  sketch above the bar after a Roll Back below it; the same sketch after Roll Forward,
  for good)? A gate that never opens is a loss too.
- *The masked figures:* everywhere a figure of the sketch can be read while it is
  closed (the labels, the bar, Properties, Measure, the tree row's notice).

**4. The first round still holds:** your seven lines, once, from the start you found
hardest.

**5. The changelog's piece** as it now reads, its limits included: true?

## Runs (release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`; count and seconds)

- **Not the app's whole crate this time.** The engineer ran it on `1cad8f46` (none
  failed, 11,692 s) and the trial differs from that head by one section of the changelog
  and by notes. Say so under "not run".
- `cargo test --release --offline -p solid -- edit_gate::` ; the guards that read the
  sources (the house rules give the command); `sketch_tools::`, `visit::tests::savehand`,
  `dimensions::`.
- `tools/gate/demos.sh`, all of it, as it stands.

## The report

`report.md`, the part "Second read", and its substance as your last message in at most
500 words. **The first line is "Clean by N-101" or "Not clean" and which** (N-284). For
every finding name its class: this is the second round on "a refusal changes something"
and on "the gate opens without a checked answer", and a third finding of one of those
classes sends the branch to a fresh engineer (N-103), so say plainly whether a finding
is of one of them or of a new kind. Then: the replays, the put-backs with counts, the
side steps with what each showed, the runs, a fault of `main`'s apart (N-322), **every
probe you did not run**. Every hidden window ended with `quit` and seen gone; the tree
clean; nothing of yours running. The piece is for v0.34.6: no tag waits for this read.
