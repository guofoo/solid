# dimvalue1, round 7: the cut completed (to the Codex engineer), 2026-12-16

Review BN's sixth read of your round 6 (`e3686d76`) is in: "Not clean — lost
corrections and wrong saved numbers". Read it first:
`docs/notes/2026-12-16/review-bn-dimvalue1-report6.md` in the main checkout
(`/Users/edwardtan/git/solid-new`, never edited), its evidence beside it in
`review-bn-evidence-sixth/` and whole in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-dimvalue1/sixth/`
(`private6.out`, the windows `again-two-*`, `*-a-partial`, `bind-fields-save`).
Then decision N-434 in `docs/DECISIONS.md`.

What it held: your five take-outs, the seven older findings, the tap count, the
drag begun before Return, the notes at three widths, 570 windows. What it found
is not a slip of yours. It is the seam my half cut left: a wait that refuses
presses and still queues keys has two kinds of input with two lifetimes.

1. A press refused in one ask's wait still refuses keys in the **next** ask's
   wait, which the queued Tab started: 40 saved for 140
   (`app/src/ask_input.rs:159–179` gates on the note).
2. An accessibility replacement of a field's text takes another road than keys
   (`app/src/deferred_input.rs`, `After::TextAction`): after a refused press it
   is applied where the key beside it is dropped, and 34 is saved for 345 or for
   the stored value.
3. Without any press, the same replacement and a key leave Value at 345 and Size
   at 34 in one frame (the branch's since round 4; `main` has no bound Size).

## The ruling (N-434): while an ask awaits its answer the window takes nothing

**Law S (b), whole.** From the moment a value is sent until its answer is
delivered, the window takes no input that the person makes: no press (as now),
**no key, no text, no composition's commit, no accessibility action that changes
or activates anything** (a replacement of text, a set value, a selection, a
focus, a press, a toggle, a select). Each is refused where it arrives, is queued
nowhere, changes nothing, and the bar says so. **Law S (c) is withdrawn**: there
are no keys that "wait and count" in an ask's wait any more.

What stays live in the wait, exactly this list:
- hover, the wheel and scroll (also an accessibility scroll), window events,
  redraws;
- a gesture begun before the send, with its moves and release (S (f), as built);
- the release of a key or a button that was down at the send, and the **repeats**
  of a key that was down at the send: dropped without a note (a Return held a
  moment too long is not an input);
- a modifier pressed alone: dropped without a note;
- Close and the remote's `quit`: never refused, deferred to the answer as they
  are now.

**The note.** One sentence in the wait and one with the answer, first in the bar,
the answer's own sentence whole after it (N-423 stands). The answer's note says
what was refused: a click, typing, or both; an accessibility action counts as
what it did (a press as a click, a text change as typing). Your words; they must
fit at 483 points with the verdict, as now. The note goes at the person's next
input that is taken.

**A refused accessibility action is answered as refused.** If the platform's
action result has a way to say "not done", use it, so that a script or an
assistive tool is told; if it has none, say so in the report and leave the
result as it is. The platform is read-only.

**Other waits are not this one.** An ordinary solve's queue (drawing with typed
sizes, a Point's U, an ordinary Value edit) is `main`'s and is not touched.

**The tables' law.** For every sequence, the result (both fields, selections,
focus, picks, the bar without the note, the saved bytes) is the settled result
of the same sequence **with every input made in an ask's wait taken out**, and
the bar carries the note. No second ask can start from input made in a wait:
assert it.

## Do

1. **Tests first, red on `e3686d76`:** the reviewer's three findings by its steps
   (both fields for the first), then the table of the class, generated from the
   list of input kinds that reach the window (the `Event` kinds your filter
   names and the accessibility actions `deferred_input.rs` matches) × the three
   senders × two answers × {before any press, after a press}: each refused, one
   note, the settled-minus result. A cell for each thing on the "stays live"
   list.
2. **The filter:** one place refuses, for every kind. The state that told keys
   before a press from keys after it goes. Nothing made in an ask's wait is
   handed to `hold_input`. A source check if one can be written plainly (the
   ask's wait never queues a person's input); if not, say why.
3. **Finding 3, root cause first.** Do the replacement and the key with **no
   solve running**: do both fields show 345? If they do not, find why the bound
   field misses the change and repair it at its cause, with a test red before.
   If the mismatch needed the queue, show that it is gone with the queue and say
   so. Do not patch the display.
4. **Expectations.** Every earlier cell that had a key in an ask's wait changes
   by the tables' law (the 48 corrections with no press among them). The ledger
   as last time: input, old reading, new reading, which saved numbers changed.
   **List each sentence of the earlier laws (S (a), (d), (e), A, B, C, O, R2, C2,
   K) that spoke of input queued in an ask's wait and is now empty.**
5. **Demos.** All of them. A script that typed into an ask's wait was leaning on
   the queue: do not bend the law for it; make the script wait for what it can
   observe (the answer in the bar), and name each script changed and the line.
6. **Close with a worker that never answers.** The reviewer could not leave a
   gated wait. Say in one paragraph what `main` does there in an ordinary solve
   (same deferral, or a prompt). If this branch made Close wait where `main`
   does not, put `main`'s behaviour back; otherwise change nothing and list it.
7. **The changelog:** while a dimension's value is solved the window takes no
   clicks and no keys and says so; what stays live; that Cmd-S in the wait is
   not taken and the bar says so; the limits that remain.

**Stop rule, as in round 6:** if a red table shows this law against the platform
or against an earlier law that is not about the wait, stop, commit nothing more,
and hand back what you found. That worked.

## Runs

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` exported first; offline, release.

- `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `cargo test --release --offline -p solid -- dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: edit_gate:: editor_entry:: deferred_input::`
- `cargo test --release --offline -p solid -- replies:: visit:: worker_failures:: working_files::`
- `cargo test --release --offline -p solid -- actions::tests:: refresh::tests::drafts:: sections::tests::`
- the long group of your round 6 (`commands:: features:: … tree_menu::`), once,
  at the final head: this round changes what keys do, and many tests type
- `cargo test --release --offline -p solid-viewport`
- `tools/gate/demos.sh` (all)
- hidden windows on 200 curves: the three findings, a sample of your fifth- and
  fourth-read cases, each kind of input once in the wait, the bars at 1320, 760
  and 483 points

## Hand back

As round 6: what changed; the bar's sentences; the tables with what was red
before; the ledger of changed expectations (a file beside the report); the
emptied law sentences; each take-out alone with its failing lines (the refusal
of a key; of a text; of an accessibility replacement; of an accessibility press;
the quiet drop of a held key's repeats); finding 3's root cause; the windows;
the runs as a table (command, exit, passed, failed, ignored, seconds); what you
did not run; the tree clean, every window ended with `quit` and seen gone,
nothing of yours running. The same text in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/dimvalue1-r6/report-round7.md`.
Times from `date`. Commits on `dimvalue1`, tests before the change.

The rules are unchanged (the app only hidden and private, no `--help`, `quit`
never `kill`, no sleep as a wait, the aliases, no web request, no installs, the
platform read-only).
