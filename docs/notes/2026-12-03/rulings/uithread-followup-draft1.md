Your input queue (`app/src/deferred_input.rs`) has held through a night of use: two
by-hand sessions typed a value, typed another at once, pressed Delete and Save, and they
took effect in that order; Save and Quit pressed together landed both saves. A reviewer
has now found the place beside it where entered work is still lost, and it is yours
because it is the same promise: what a person typed is what the document holds. You are
in the same worktree on a new branch, `draft1`, cut from today's `main`.

The review: docs/notes/2026-12-03/review-i-claude-written-work.md (finding 1; read the
"Build status on the hidden window" part of its probe ledger too). Its evidence and
throw-away tests: docs/notes/2026-12-03/review-i-probes/ (`status_i.rs`), and the logs
`burst-return.log` and `probes-app9.log` in
/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/reviewI .

## The fault

On `docs/notes/2026-12-03/by-hand-7/bracket.solid`: select Chamfer 1, replace its Size of
1 mm with 15 and press Return (it cannot fit; the part's round of builds starts). While
the round is running, replace 15 with 1 and press Return, then Save. The window took the
second value and the Return; in one try of twelve it saved 15 and left the chamfer
failed. With the delivery controlled, it is every time: the field has the focus and
shows 1, a late answer for the failed build arrives, the failure path asks for a full
refresh of the panel (`app/src/replies.rs` about line 193, `app/src/refresh.rs` about
line 229), the refresh calls `set_text` on the field without looking at what a person is
typing there, and 15 is back. The path is older than last night's work.

## What must be true

1. **Find the cause first and say it in two sentences**: which answer, for which
   revision, writes what into which field, and why the value that the document then
   holds is the older one (did the second Return commit 1 and a later write put 15 back
   into the document, or was 1 never committed because the field was rewritten before
   the queue ran it?).
2. **An answer from a build never changes what a person is typing.** A field that has
   the focus and holds text that the person has changed since it was last set is theirs
   until they commit it or leave it: a refresh may update everything else in the panel
   and leaves that text, its selection and the caret alone. This holds for every field of
   every panel (sizes, depths, counts, angles, names, a sketch's dimension, a Hole's
   From end and Angle, the placement fields), for every kind of answer (a build, a
   failure, a preview, a recovery copy, an Undo from the menu) and for a refresh that
   another command causes. Find every `set_text` that a reply or a refresh can reach
   and say how each is guarded: one place, not forty.
3. **An answer for an older revision never changes the document or what the window says
   the document holds.** A reply carries the revision it was built from; a reply that is
   not for the newest one may still be used where it is still true (a body that did not
   change) and is otherwise dropped. Say where that is decided for sizes, and whether
   any other reply path writes a value back.
4. **What was committed is what is saved.** The reviewer's sequence, through the input
   queue, with the test holding the late answer back itself (no clock): the document
   holds 1, the field shows 1, the chamfer is built, Save writes 1. The same with the
   second value typed and not yet committed when the answer arrives (the field keeps
   what was typed; Return commits it), with Escape (the field goes back to the
   document's value, the newest one), with Tab to another field, and with a click
   elsewhere.
5. **The neighbours, each tested**: a sketch dimension typed while the sketch's solve is
   out (your own queue) and while a part's round is out; a Hole's From end typed while
   the face's coordinates refresh (another engineer repaired that one case last night in
   `eac6c04e`, "Keep typed Hole offsets through a rebuild": make it one mechanism with
   yours and keep its test); a pattern's count; a rename; two fields changed one after
   the other during one round; Undo pressed while a field holds uncommitted text; a file
   opened while a field holds text.
6. Nothing a person does is dropped or applied out of order: the queue's rules stand, and
   the tests of `deferred_input.rs` pass unchanged. The UI thread does not wait for a
   build (rule 4 of `AGENTS.md`).

## Where others are

Many engineers are at work this morning. In the status and the rows while a part is
checked (`app/src/combine.rs`, `app/src/refresh.rs`: the part that writes "(checking)"
and "(failed)"; you are in the part of `refresh.rs` that fills the panel's fields: keep
to it and name every function you touch). In the sketch's tools
(`app/src/sketch_tools/`, `app/src/sketch_ui.rs`, `app/src/actions.rs`). In the digits
the window writes (`crates/engine/src/digits.rs`, `app/src/mass_properties.rs`,
`app/src/combine.rs` about line 592). In Delete with what is built on it and a Fillet's
Edges mode; Revolve Cut; Replace Reference; the sketch's solver. Where you must change a
file one of them lives in, make the smallest change and name it. Change nothing under
`vendor/`.

## The rules, as before (read them again)

Edit files only in this worktree (/Users/edwardtan/git/solid-new/.worktrees/v017) and in
your report folder
(/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/uithread ).
No network, no installs, no external crates; builds offline with `CARGO_BUILD_JOBS=6`. The
app only with its window hidden and folders of your own; stopped with the remote client's
`quit`, never kill or pkill; never Open, Import STEP, Save As or an Export button; never
Save a document with no path. Commit on `draft1` only; never `main`; never push; never
rewrite history. A test waits for a fact (the hang limit is now 900 s) and takes its
temporary folder from the helper `TempPlace` (decision N-092; a guard test fails
otherwise). Demo scripts: the smallest change in the same commit, listed with its reason;
a script still checks what it checked. The changelog: a new heading directly under the
entry of v0.34 at the top of `CHANGELOG.md`,
`## v0.33.12: what you typed is what is saved (2026-12-03)` (the architect gives it its
number at the merge), and take the first line out of the list "Not tagged yet" in v0.34's
entry when it is no longer true. Leave `docs/` and `AGENTS.md` to the architect.

Before you hand back, on a release build: `git merge main`, build every target, tests
included (`cargo test --release --offline --no-run`); the reviewer's sequence on the
hidden window fifty times in a row, with the saved file read each time; `demos/v0.11.sh`,
`demos/v0.14.sh`, `demos/v0.16.sh` and `demos/v0.30.sh` three times each; every other
`demos/*.sh` once; `cargo test --release --offline --no-fail-fast`;
`tools/gate/volumes.sh`. Timebox: about two hours. Order: 1, 4 (the failing test), 2, 3,
5. When time runs short, stop at a clean commit and say what is done.

## What to hand back

Your last message, and a copy in `report-draft1.md` in your report folder, at most 250
words. **Lead it with: "Can this be merged: Yes" or "No", and if No, exactly what stands in
the way.** Then: the cause in two sentences; the one place that guards a field a person
is typing in, and how many `set_text` paths go through it; where a reply for an older
revision is dropped; the fifty runs; what you did not do.
