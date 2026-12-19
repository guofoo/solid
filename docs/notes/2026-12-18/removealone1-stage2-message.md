# removealone1, stage 2: a pick on the original is the original's when its repeat is not there (message to the agy engineer), 2026-12-18

Your measurement is what the decision needed (kept at
`docs/notes/2026-12-18/removealone1-stage1-report-agy.md` in the main
checkout, with its three tables and the probe; decision N-448 in its
`docs/DECISIONS.md`). Stage 2 is yours, on the same branch and worktree
(`removealone1`, `/Users/edwardtan/git/solid-new/.worktrees/new/agyE`).

## The ruling (N-448)

**A pick on the original is the original's when its repeat is not in the
body.** A repeat marks its original as `instance 0` only to tell it from the
copies while the repeat is there. So:

1. **The engine (your choice B, the asymmetric form).** A saved name's
   `instance 0` of a repeat that the body does not have is not part of the
   name. One function decides "the same name" for every place a saved name
   meets the body's (your six: `bindings::index` and `index_of_edge_ends`,
   `edge_match::find_with`, `Mesh::sketch_plane_with_normal` and
   `sketch_face_index`, `ProjectedEdge::same_faces`, `Mesh::boundary_line`,
   `Solid::has_origin`, and any other your table turns up). It covers the
   repeat removed alone, removed with other rows, suppressed, failed and
   passed over, the outer repeat of a chain removed, and a file already saved
   by `main` after such a removal.
   **What does not change:** a name with `instance 0` of a repeat that **is**
   in the body matches as today; a pick on a copy (`instance 1` and up) of an
   absent repeat is gone, as today, with today's sentence; an unqualified
   name under a present repeat does not bind to one survivor
   (`crates/engine/tests/copy_names.rs:153` passes untouched, and
   `hole_profiles.rs:223`).
2. **Delete does not ask about it.** `named_items`
   (`crates/model/src/document/delete_plan.rs:106`) does not count
   `instance 0` as a hold on the repeat: removing a repeat whose only later
   picks are on the original asks nothing and takes the repeat; one with a
   pick on a copy still asks, naming only what is on copies.
3. **Not built here:** stripping `instance 0` out of saved names at removal,
   and what `remember_removed_names` records for it (the branch `copysay1`,
   under review, rewrites that function): say in the hand-back what the
   `removed_owners` entry left behind does to any sentence (one table), and
   leave it. Not chosen: your choice C (it breaks the two tests above and the
   guarantee they hold).

## The other side, measured only (do this first, it is short)

Your control `ctrl_before_wrap` shows the mirror image: a feature made on the
original **before** the repeat exists fails once a repeat is put in before it
(88 cells), because its saved name is unqualified and the body's is
`instance 0`. The app's Pattern command inserts that way when the body has
successors (`app/src/patterns.rs:1038`, `Document::wrap_body`). The engine
refuses such a name on purpose since 2026-12-02 (`copy_names.rs:153`: an
unqualified name could then have been a pick on any copy). Nothing is built
for this side in this stage. Measure and report, before the build:

a. Through the model, the everyday case and its neighbours: a boss, a Fillet
   (then a Chamfer, a Hole, a sketch on a face) on the boss, then a Linear
   Pattern, a Circular Pattern and a Mirror of the boss made the way the app's
   command makes it. Does the later row fail, and with what sentence? Is it
   the same when the repeat is of the whole body?
b. What tells a pick made before a repeat existed from an old file's pick
   that was made on a copy and saved without a slot: the file's version (read
   `crates/model/src/file.rs` and `file/names.rs`: since which version are
   picks under a repeat saved with their slot?), or anything else the file
   holds.
c. Every tracked `.solid` with a repeat: the picks of later rows that are
   unqualified under a repeat that is present: how many, in which files, and
   whether those rows build today.

Put (a) to (c) at the top of the hand-back. **If (a) shows the app's ordinary
command breaks an ordinary later row, say so in your first lines**: that is
the next ruling.

## The tables for what is built (figures by hand, not computed by what is tested)

Generated from the lists that define the class, as your measurement was:
originals (boss, pocket, hole, whole body; add the Rib and the boss repeated
whole) by repeats (Linear in one and two directions, Circular, Mirror) by
every kind of later pick (your seven and your added ones: projected edge on
an attached sketch, a Hole from two edges, a radial Hole, a second repeat on
a face, an edge or a cylinder, a Plane with a consumer) by what happens to the
repeat (removed alone; removed with an unrelated row; suppressed, and switched
on again; the outer repeat of a chain removed; a document saved by `main`
after the removal and opened here: make those fixtures with `main`'s code and
say how). Each cell asserts:

- the part builds, and its **volume is the hand figure**: the volume before
  the removal less (or plus) the copies' own, written out;
- the later feature is **where it was**: the same face or edge by place (the
  pick's anchor, the chamfer's own faces), not only "some face";
- Delete's plan: it asks nothing, and its sentence;
- Undo gives the state before, Redo the state after; a save and a reopen give
  the same.

And the controls, in the same table: a pick on a copy still fails with its
whole sentence as today (written out); an unqualified pick under a present
repeat still fails; the recessed pocket's and hole's Shell (your
`FAIL -> FAIL` cells) now give the Shell's own refusal ("Only the outermost
face can be opened…") after the removal, not a pick that is gone.

## Stop and report, rather than decide, if

- any cell's later feature lands on another face or edge than before, or a
  part builds with another volume than the hand figure;
- `copy_names.rs:153`, `hole_profiles.rs:223` or any existing test of names
  needs a change to pass;
- a place where names meet needs a rule of its own, different from the one
  function;
- a tracked part changes (the model's `every_tracked_part_round_trips`, the
  39 volumes).

## Take-outs (show the failing lines)

With the engine's rule taken out, the cells fail with "is gone"; with
`named_items`' change taken out, the Delete cells fail. Each on content.

## Meetings with other branches

`copysay1` (under review) changes `crates/engine/src/bindings.rs`
(`sketch_hole_points`, `land`), `crates/engine/src/names.rs` (adds) and
`crates/model/src/document/delete_plan.rs` (line 626) but none of the
functions you change: keep your edits inside those functions, and do not
touch `remember_removed_names`, `splice_source` or `take_rows_out`.

## Runs (yours)

`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` before every cargo command and
gate script; offline; release.

- `cargo test --release --offline -p solid-engine --no-fail-fast`
- `cargo test --release --offline -p solid-model --no-fail-fast`
- `tools/gate/volumes.sh`
- `tools/gate/demos.sh` (it builds the app and runs every demo in a hidden
  window of its own; **you do not start the `solid` binary yourself**: it has
  no `--help`, and `solid --help`, a bare `solid` or an unknown flag opens a
  real window on the owner's screen)

Not yours: the app's whole crate on the head merged with `main`.

## The changelog

An entry under the unreleased heading, in the style of the entries there:
what changes for a person (removing or switching off a pattern or a mirror no
longer breaks a Chamfer, a Fillet, a sketch, a Hole, a Shell, a Plane or a
second pattern on the original; Delete no longer asks about them; a part
saved broken that way builds again when opened), and what is left (a pattern
put in before a feature already made on its original; a pick on a copy is
still gone with its repeat).

## Hand-back (`report2.md` in your report folder, and your last message)

The other side's (a) to (c) first; what you changed, by file and commit (the
engine's rule, the model's, the tests, each apart); each table with what was
red before; the take-outs; the runs as a table (command, exit, passed,
failed, ignored, seconds), each figure from the command's own output; what
you did not run; `git status --short` (empty) and
`git log --oneline main..removealone1`. Times from `date`.
