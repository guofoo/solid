# fixh3: one function ends a tool's visit (review I3 findings 1, 2 and 10)

Engineer: Claude (Opus, high effort), the one who wrote `fixh` and `fixh2`. Worktree
`.worktrees/v017`, branch `fixh3`, handed back at `ba4ef039` on 2026-12-03 at about
21:08. Brief: the message summarised in `rulings/by-hand-8-assignments.md` (the third
round on this class; decision N-100).

## The hand-back, as given

Can this be merged: Yes. `fixh3` at ba4ef039, main merged in. On 3e963f92, just before the
last merge of main (digits3): `tools/gate/demos.sh` 34/34, 2099 tests, volumes as
recorded. After that merge every target builds and the app's own tests pass; the full
suite and demos were not run again.

**Mechanism: points 2 to 4. The picks are still in the selection.** Separating them means
changing about 40 builders that read selection and picks, plus the highlight drawing;
that is past the timebox. A tool's picks are still kept in the selection while it is open.
- `app/src/visit.rs`: a visit records the person's selection and picks and the first id a
  new row can take.
- `end_visit` is the one end: it clears every tool state and leaves selected what the
  visit made, otherwise the selection from before.
- Another command ends the visit before it runs; the tool's own command and picks for it
  do not.
- Escape, Cancel, refusals and worker replies end the tool's state, and `settle_visit`
  (after every event and command) then ends the visit.
- Visits: feature tools, Plane's wait, Mirror's wait, Revolve's axis question, Use Pick /
  Replace Reference, Edges. A build already on the worker is still made.
- Not visits: Delete's question (it holds no picks), the sketch tools (their picks are
  already separate), and a document replaced (not tested).

**Table:** 15 tools, 5 stages (2 to 4 per tool), 7 exits, a preselected control where the
tool still opens with one: 407 cells. Each compares bytes after Delete with "control
selected, Delete". Beyond the reviewer's three, it found that Escape did not end Use
Pick's wait.

**Reviewer probes on the hidden window:**
- `plane_visit`: Box 1 kept on all four exits.
- `turn_visit`: Sketch 2 kept, Revolve and Revolve Cut, every exit.
- Worker refusal: kept command-first; deleted only when the person had selected it first.
- `replace_to_plane`: Plane asks for its own face; Delete names Sketch 1.
- `owner_and_turn` (Loft/Sweep receipt and sketch ids, not mine): unchanged. `matrix.rs`
  not run; the table covers it.

**picking.rs touched:** `feature_pick_command`, `begin_feature_pick`,
`cancel_feature_pick`, `apply_feature_pick`; removed `leave_feature_pick`. Not
`accept_revolve_pick`.

The changelog piece sits under main's v0.34.1 entry.

## The architect's reading

- The mechanism chosen is the second of the two the ruling allowed: one end function and
  a generated table on what exists; the picks still live in the selection while a tool
  is open. Separating them (about 40 builders and the highlight) is recorded as left; the
  table is what now holds the class, and a new tool has to be added to it.
- Not covered and said so: a document replaced while a tool is open (New, a file opened,
  recovery).

## The merge (architect, 21:18)

`git merge --no-ff fixh3` with no conflict (it meets `delete3` on `main`). `app/src/visit.rs`
read: `end_visit` is the one end; `settle_visit` runs after every event and command and
ends a visit none of whose state is left; `visit_live` is a list of the tools' states
kept by hand, which the table of 15 tools holds. On the merged tree: every target
compiled; the app's tests: 843 passed, 0 failed; `tools/gate/demos.sh` on `v0.34`,
`v0.33`, `v0.20` and `v0.11`: all four passed. The changelog's piece was put under the
one v0.34.1 entry with one list of known problems.

## Second branch, `fixh4`: a document replaced while a tool is open (review K, finding K1)

Handed back at `032b7bef` at about 22:20, in `.worktrees/v017`. **Not merged: it is
reviewed on its branch first** (review K, part 2, in `.worktrees/reviewB`, sent at 22:23).

Can this be merged: Yes. `fixh4` at 032b7bef, main merged in (no changes). Every target
builds; app tests 844 passed; model library passed; demos v0.1.1-checks, v0.2, v0.19,
v0.29, v0.33, v0.34 passed.

**One function:** `App::replace_document` (`app/src/visit.rs`). New, Open, Open Anyway
(`answer_open_elsewhere`), a recent file, `open_from`, recovery and Import as a new
document all reach it. It ends the visit without restoring, and clears tool states,
waits, the Delete question, worker builds, picks and selection.
- `Document::identity()` (model crate) is set when a document is made or read, and kept
  through edits and Undo.
- The selection record carries it, so a record from another document restores nothing.
- Tests swapping `s.doc` directly bypass the function; the identity still holds there
  (tested).

**Also held ids across Open Anyway:** a probe on the old path showed the Fillet tool
stayed open into the new file. Plane's and Mirror's waits kept old row ids
(revision-guarded, still stale). By reading: Revolve's records, pending builds, Delete's
question (not run).

**Table:** Open, Open Anyway and New added as exits: 584 cells. On the old code 142 fail.
The reviewer's two probes are cells (Fillet/Plane/Edges x Open, Open Anyway); they pass.

**Not done:** Recent, recovery and Import are not table exits of their own.

**Reviewed before its merge** (review K, 22:22 to 22:33, in
`../review-k-repairs-before-merge.md`): clean. Both K1 probes pass; every way of
replacing the document with a tool open, then Delete, Undo, Escape, a click and Return,
left the new file untouched (Open and Open Anyway in the dispatcher; Recent, recovery
after `crash` and Import on the hidden window); late answers for the old document land
nowhere; nothing else was found that names a row by id alone.

**Merged by the architect at 22:39** (no conflict). On the merged tree: every target
compiled; the app's tests: 844 passed, 0 failed.
