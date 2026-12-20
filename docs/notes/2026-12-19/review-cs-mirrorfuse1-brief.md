# Review CS: mirrorfuse1 (`81a1dbb8`) on its trial with today's main (brief for a fresh reviewer of another kind than its engineer, with windows), 2026-12-19 (decision N-582)

You wrote none of this code and start without its author's context.
Read the common rules (the header says where), rows N-502, N-510,
N-542, N-554, N-577, N-579 and N-580 of `docs/DECISIONS.md`, and the
engineer's reports: `docs/notes/2026-12-19/mirrorfuse1-stage1-report-codex.md`
(the measurement), `mirrorfuse1-round1-report-codex.md` (what was
built; its two tables, compressed, in `mirrorfuse1-round1-evidence/`)
and `mirrorfuse1-round2-stop-report-codex.md` (part 1 only: the test
added in `81a1dbb8`).

## What is read

    trial/mirrorfuse1-main = a5bd0f4e
      parents: main 34fa50b5, mirrorfuse1 81a1dbb8

`mirrorfuse1` sits on `mirrorframe1` (`c585d5d5`), which is not on
`main` yet and has been read clean twice (reviews CI and CN): a row
made on a face of a copy (the copy of a Mirror, copy N of a Pattern)
is stored with a mark, the repeats on the path to the copy
(`"fixed_to"`, file version 46), and travels with its copy. **You
read what `mirrorfuse1` adds to it,** six commits, twelve files, none
under `vendor/` or `app/`:

- **A** (`e6652ee2`; `crates/engine/src/exact/names.rs`, `bindings.rs`,
  `face_plane.rs`, `exact.rs`, `display.rs`, `lib.rs`). Where every
  copy contributes the same surface, the namer drops the repeat from
  the face's name. A marked row made while the copies stood apart then
  no longer matched once an edit joined them, and failed with an
  untrue "copy 4 of Circular Pattern 1 is gone" while the face was
  there. Now the contributors a common name replaced are kept beside
  it, and a complete marked pick that matches exactly one of them is
  found. Direct names keep priority. Priced by the engineer: 1,200
  untrue failures (120 Mirror states, 1,080 circular) build at the
  hand place; no state right before, no unmarked row's sentence and no
  byte a writer makes changes.
- **B** (`23558bc1`; `crates/model/src/document.rs`). A marked row
  whose repeat is deleted names it: "the end of Extrude 2, a copy of
  Mirror 1 (removed) is gone". Sentences only.
- The tests: `crates/model/tests/copy_frames/joined.rs` (three table
  tests), `removealone1.rs`, and a unit test in
  `crates/engine/src/names/frames.rs`
  (`copy_path_before_sketch_holes_resolve_their_entries`).
- The changelog's paragraph on copies and its still-open line.

In the trial, `display.rs`, `exact.rs`, `lib.rs` of the engine and the
changelog are three-way merges that git made without conflict (`main`
changed them too). Nobody has read those merged regions.

## What to do

1. **Replays in hidden windows of `main` and of the trial,** by your
   own steps: three Mirror states and three circular Pattern states of
   the class (a boss, a row made on the copy's top while the copies
   stand apart, then the edit that joins the tops: Keep original
   ticked, an angle or a count changed). On `main` and on
   `mirrorframe1` the row fails though its face is there; on the
   trial it builds. For each: the row's sentence word for word, the
   body's volume and where the material added or removed sits against
   your hand figures, after the edit, after Undo and Redo, and after
   save and reopen. Then B in a window: delete the Mirror alone, and
   read the failed row's text in the tree and on the status line.
2. **Take-outs, each alone, restored after:** A out (the contributors
   not kept); B out; the `SketchHoles` descent out
   (`names/frames.rs:230`). The named tests red, with panic lines.
3. **One step to the side.** The table is Mirror and circular
   Pattern, five kinds of row, after edit, reopen and redo.
   - *Linear Pattern,* which the table does not hold: pitch equal to
     the boss's width (the copies fuse) and less (they overlap), one
     and two directions; and a repeat inside a repeat (a Mirror of a
     Pattern, a Pattern of a Mirror).
   - *Exactly one.* Make a marked pick match two contributors (copies
     that coincide: a full turn whose last copy lands on the first, a
     pitch of zero if the app lets you, a Mirror about a plane of
     symmetry). It must fail truly or stay as on `mirrorframe1`, never
     land on one of them with no word.
   - *Priority.* Join the copies, then part them again, then join
     them at another angle, with Undo and Redo between: the row stays
     on its copy each time, and a pick that names a face directly is
     never rerouted to a contributor.
   - *Damaged marks on a joined face* (the first read's finding on
     `mirrorframe1`): a mark cut down by hand to some of its repeats,
     or with a foreign id added, in a saved file. Unreadable with the
     notices the branch has; never a row that opens somewhere else.
   - *Law F (N-510):* thirty documents saved by `main` with rows on
     copies, some on joined faces: on the trial each opens, builds and
     saves byte for byte, with the same sentences.
   - *B's sentence:* the repeat deleted alone and with what depends on
     it, suppressed, resumed, the delete undone: true each time; an
     unmarked row's sentence as on `main`, word for word.
   - *Other doors:* a Hole from a sketch of circles, a Hole to the
     next face, a radial Hole, a reference Plane, a Sketch on the
     copy's top and on its side.
   A row that was right on `main` or on `mirrorframe1` and is wrong,
   moved or failed on the trial is a finding. So is a row the trial
   builds in a place that is not its copy's with no word, **unless it
   was picked on a face the copies had already joined** (below).
4. **The changelog against the build:** each sentence of the
   paragraph, and the still-open line with its example (six bosses on
   a circular pattern over 30°, an Extrude on the last, the sweep
   changed to 90°: the Extrude stays at (−9.82, −22.99) while the boss
   goes to (15, −20)).
5. **The merged regions:** read `display.rs`, `exact.rs` and `lib.rs`
   of the engine in the trial against both parents; say whether each
   is the union of the two changes and whether they meet.
6. **Runs,** one at a time, release, offline, four threads: the
   engine's whole crate; the model's whole crate (`--no-fail-fast`,
   last, it needs two hours); the seven guards
   (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
   `cargo test --release --offline -p solid -- patterns::`;
   `tools/gate/volumes.sh`; and with `tools/gate/demos.sh` the demos
   v0.11, v0.20 and v0.24 (each makes a Mirror or a Pattern) and v0.34
   (the current version's). One test of the model's crate,
   `exact_profiles`' resized pillow blocks, goes red on a busy machine
   on `main` too (`exactload1`, in work): if you meet it, rerun that
   binary alone on both builds and report both. Not yours: the app's
   whole crate and the other demos.

## Decided, not a finding by itself

- **A pick made on a face the copies have already joined.** On `main`
  and on the trial such a row is stored at fixed coordinates and can
  stay behind with no word when the repeat changes (5,974 of 34,760
  measured states). It is the changelog's still-open line; law M
  (N-579) is being built for it on another branch, `fuseplace1`. A
  case of it is a finding only if the trial is worse there than
  `main`.
- 540 untrue failures of the class that A does not reach (N-579).
- A removed copy's slot is not reused: a face found at the old place
  is not leave to move a row to another copy (N-554 (c)).

## Rules

Your two worktrees are yours to build and run in; you commit nothing,
and a private change for a probe is put back (`git checkout -- <file>`).
The app is started only hidden (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`,
a file path, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` under your
folder) and ended with the remote client's `quit`; never `kill` or
`pkill` in any form, signal 0 included, and never a window script
under `timeout`. The `solid` binary has no `--help`: `solid --help`,
`solid` alone or an unknown flag opens a real window on the owner's
screen. Never Open, Import STEP, Save As, Export STL or Export STEP on
a window, and never Save a document without a path. The window's
`settled` answer can be true while a worker is still computing: read
a figure "at rest" by watching it until it stops changing, with a
bound. A part you keep is named `.solid.unchecked`. `patch` in this
shell is an alias that fetches from the network: use `git apply` or
`/usr/bin/patch`. Every cargo command and every program you write
yourself keeps to four threads. Nothing is pushed or published.

## Hand back

`report.md` in your folder and as your last message. First line
`Clean` or `Not clean — …`: clean means no loss of work and no wrong
part or number (N-101). Then: the replays with your hand figures; the
take-outs with panic lines; your steps to the side with counts; the
changelog; the merged regions; "`main` has it too", apart; the runs
with exit, passed, failed, ignored, seconds; times from `date`; every
probe you did not run.
