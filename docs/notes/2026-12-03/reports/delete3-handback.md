# delete3: a part keeps its body after "Delete ... only"; Delete says what it removed (by-hand 8 finding 2; review I3 findings 3, 4 and 9)

Engineer: Claude (Opus, high effort), the one who wrote Delete. Worktree
`.worktrees/v016`, branch `delete3`, handed back at `637996ac` on 2026-12-03 at about
20:40. Brief: the two messages summarised in `rulings/by-hand-8-assignments.md`.

## The hand-back, as given

**Can this be merged: Yes.** Branch `delete3` at 637996ac (`main` merged; it was already
up to date). Every target builds, all 34 demos pass, 2103 tests pass with none failing,
and the table of volumes reads "38, all as recorded".

**What the tester's "Delete Union 1 only" really did, and why.** I repeated it on the
hidden window and saw the same states.
- **Every row waited.** Sketch 4's projected circles named Extrude 2, which went, so
  Sketch 4 failed. The history then marked Hole 1 as waiting rather than failed, so it
  passed no body on and every row above it waited.
- **The view kept the bosses.** The window treated the Hole's point sketch as an open
  profile, so it kept drawing the part's last body.
- **The repair tries failed.** Release Reference itself works. My best explanation, not
  checked on the old build, is that a stale failure from an earlier raw build was never
  cleared, so the rows went on reading "waiting".
- **"Sketch 5 (waiting for Rib 1)" after Delete 6.** The Rib fails on its own once the
  bosses are gone. The slot's sketch then waited on that failed Rib instead of standing
  on the body the Rib passes on. Its cause is not the Rib's own sketch.

**What the plate does now on the hidden window**
- **Delete 6:** 35,280 mm3; Rib 1 failed, every other row left built.
- **Delete Union 1 only:** 35,280 mm3. Hole 1, Sketch 4 and Chamfer 1 fail, and the
  Hole's reason says where to press. The view shows the plate without the bosses.
- **Repair:** Edit Sketch opens with the words to click the lost curve and press Release
  Reference. After that, 34,940.708 mm3 (35,280 - 2 pi 9 6).

**Third pass**
- **Finding 3:** the receipt names the sketches that go: "Deleted Loft 1 with Sketch 1 and
  Sketch 2".
- **Finding 4:** a Hole's end is looked for on every branch under it.
- **Finding 9:** one choice of survivor for everything re-pointed.

**Tests:** `crates/model/tests/delete_only_states.rs` (the plate's states and volumes, the
repair, and every "only" the bar offers), `delete_references.rs`, and the tests in
`delete_plan.rs`.

**Shared files I changed:** `crates/model/src/document/history.rs` (the history rules);
app `history.rs` and `combine.rs` (one line each); `features.rs`, `finish.rs`,
`deletion.rs`.

**Not done:** the bar does not warn that the Rib will fail. The table is not yet tested
through every route: a pattern or Mirror copy, or Sweep, Revolve or Rib owners.

## The architect's reading before the merge

- No change under `vendor/`.
- The branch had merged `main` before `digits3` landed, so the two meet on `main`: one
  conflict, the changelog (both added an entry at the top). Resolved by making Delete the
  second piece of the one `## v0.34.1: repairs only` entry, with one list of known
  problems.
- The shared history rules, read (`crates/model/src/document/history.rs`,
  `app/src/history.rs`, `app/src/combine.rs`, `app/src/features.rs`): a failed finish
  passes its body on, so what stands on it stands on that body and does not wait (the
  same answer as when the finish is deleted, N-050); a Hole or a Rib whose sketch failed
  fails with a reason that says where to press, and passes its body on; a row the part's
  history built has no failure left over from an earlier raw request; a Hole's points
  and a Rib's line are not profiles, so the view no longer keeps the last body for them.
  Each is the rule stated once at the place every case passes.
- Checked on the merged tree before the commit: see the merge note at the end.

## Left, and sent back to the same engineer when a place is free

- Decision N-100's acceptance table is not complete: each entry of the table at the head
  of `delete_plan.rs` tested by every route to it (through the stock chain, a Boolean's
  tool branch, a pattern's or a Mirror's copy, a nested cutter; with Sweep, Revolve and
  Rib as owners of sketches), on what is observed to go, stay and move, with the same
  bytes after Undo. The reviewer's fourth pass will run exactly this.
- The bar does not say beforehand that a later feature with no reference to the deleted
  row will fail (known problem in the changelog).
- The engineer's explanation of why the tester's six repair tries failed is a best
  guess, not checked on the old build.

## The merge (architect, 21:11)

`git merge --no-ff delete3`, one conflict (the changelog), resolved as above. On the
merged tree: every target compiled; the model's and the app's tests: 1,538 passed, 0
failed; `tools/gate/demos.sh demos/v0.34.sh demos/v0.20.sh`: both passed.

## Second branch, `delete4`: the table by every route (decision N-100)

Handed back at `deed38dc`, in `.worktrees/v016`. **Not merged: it is reviewed on its
branch first** (review L, third branch, in `.worktrees/v018`).

**Can this be merged: Yes.** Branch `delete4` at deed38dc (main merged at 21:19; since then
main has only notes). Every target builds, all 34 demos pass, 2113 tests pass, and the
table of volumes reads "38, all as recorded".

**The table** (`crates/model/src/document/delete_table.rs`): 18 entries x 6 routes = 108
cells.
- **Entries:** every `Reference` kind, with the Sketch line split into its 7 owners
  (Extrude, Revolve, Revolve Cut, Loft, Sweep, Rib, Hole at points).
- **Routes:** the stock chain, a tool branch one deep, a tool branch two deep, a Pattern
  copy, a Mirror copy, and a finish between.
- **Kept complete by the compiler:** both lists are matched exhaustively, so a new entry or
  route does not compile without its cells.
- **Checked in each cell after the delete:** whether the row goes or stays; that what went
  equals what the bar named, or that the receipt names it; that nothing that stays has
  moved in the world; that nothing that stays keeps a reference to a row that went; every
  part's history: it has a body, and nothing waits for a row that did not fail on its own;
  the same JSON after one Undo.
- **Also with "Delete ... only":** 38 cells, wherever the bar offers it.
- **10 cells cannot be built,** each says why by name: Seed on 5 routes (the document
  repeats only the last feature of a part) and Plane link on 5 (a plane is deleted only
  directly).

**It found one fault, in 11 cells.** Deleting a Cut inside a Boolean's tool deleted the
outer Cut and everything on it. The tool reference now breaks only when the tool's body is
gone: the one rule in `Reference::needs_body`.

**Bar says beforehand what will fail:** not done. Whether the Rib has anything to reach is
known only by building the part without the row; the known problem now says so.

**Tester's six tries:** I ran the tag build on the tester's own file. Releasing both lost
circles repairs the part, which refutes my earlier guess. The cause is unconfirmed; my
reading is that while any one lost curve remained, the tag left every row waiting; my
branch now builds them either way.
