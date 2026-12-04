# hole3: a repeater builds what cuts, says what it left out, and fails only when it made nothing (by-hand 8, finding 6)

Engineer: a fresh Claude engineer (Opus, high effort), from `rulings/hole3-brief.md` and
the ruling in `rulings/by-hand-8-assignments.md` (the section of 00:30). Worktree
`.worktrees/v017`, branch `hole3`, handed back at `e0908e48` on 2026-12-04 at about 01:25.
**Not merged: reviewed on its branch first.**

## The first hand-back (about 00:10): "No", asking for a ruling

Item 1 was built, but two earlier demos (v0.11, v0.16) and one model test expected a
copy off the part to fail the whole row. What the designer's case did: Hole 3 selected,
Circular Pattern of 4: the copy at 90 degrees lands in Hole 2; its drill found its start
where the axis first meets material, the far wall of the bore, went through the hub
there, found no void, and the whole pattern was refused. The rule
(`crates/engine/src/hole_copies.rs`, called once from `bindings.rs` `land()`): every entry
of a Hole row with more than one entry is landed on the exact stock; one with nothing to
remove is left out with words; the rest are built. Found beyond the case: a Blind copy
over an existing hole used to be drilled into the far wall, a wrong part with nothing
said.

## The second hand-back, as given

**Can this be merged: Yes.** Branch `hole3` is at `e0908e48`, with `main` merged in and
every target built. After that merge I reran only the app tests for patterns, finish,
fields and Hole-first (215 passed). The run before it, on `01a47ddb`: 1297 engine and app
tests and 705 model tests passed, none failed; v0.11, v0.16, v0.20, v0.31, v0.32 and v0.34
all passed; the volume table matched (38 bodies). Nothing under `vendor/` changed.

**Rule 2 is in.** A repeater none of whose own copies cuts (the seed doesn't count) fails
with "makes nothing: its copy, Hole copy 2, lands off the part ..." and passes its body on.
`history.rs`, v0.16 and the app's two pattern/mirror tests pass unchanged. Two expectations
changed, because the rule changes their outcome:
- **v0.11**, step "typed offsets...": the Linear Pattern at spacing 25 expected "(failed)"
  and "Hole copy 5". It now expects "(4 of 5 cut)", 23372 mm3 and "Copy 5 lands off the
  part".
- **`review_h_grid.rs`**: the 5x4 grid with a row off the plate expected the error "Hole
  copy 16 does not land on the part". It now expects 15 bores built and 5 copies left out,
  off the part.

**Table:** 9 cases x 3 depth rules, 27 exact builds. Every repeater appears with all of
its copies missing (fails; the passed-on body matches its hand figure), with some missing,
and with none. All are within 0.0006 mm3 of the closed forms.

**Taking the landing out** (on a temporary copy, then restored): both `hole_copies` tests
fail. One case shows a wrong part: 50482.67 mm3 where the hand figure is 50545.79, the
far-wall drill.

**Volume table:** no line changed. 305.8 s of CPU against 297.4 s without the landing, so
+8.4 s (+2.8%) over the 38 bodies.

**Item 2:** the one place a typed value is read, `read_value`, is shared by every feature
and was already right. The fault was the status: the next build reply replaced the
refusal. It now reads "\"abc\" is not a number. Hole 2 failed ...". Checked on the hidden
window only; it has no test.

**Item 3:** fixed in the command's pick rule (`needs_picks`), not at `finish.rs:319`. Hole
pressed with a body selected, rolled back or not, now asks for the face. Checked on the
window (Hole 4 was created while rolled back), with a test.

**Item 4:** left.

**`split_pieces` for a Hole:** not small. Holes have no Boolean steps to count pieces from,
so it needs changes in `recipe.rs`, `exact.rs` and the app. Left.

**Shared files I touched:** `CHANGELOG.md`, `demos/v0.11.sh`, and in the app `combine.rs`,
`patterns.rs`, `refresh.rs`, `commands.rs`, `replies.rs`, `deferred_input.rs` and
`field_choices.rs`.

## The review before its merge, and the third hand-back (2026-12-04)

**Review L, 01:45 to 01:55** (`../review-l-hole3-before-merge.md`): the designer's case
right to a hand figure worked two ways; not clean. An Up to Next copy over a shallow
pocket was left out with "removes nothing" where it would drill from the pocket's floor
into the bore (a hole too few, untrue words); a copy over a smaller hole was left out by
design; the table did not fail with the far-wall drill put back; a patterned Extrude Cut
said nothing. The ruling sent back: "has this copy something to remove" is decided by
what the cut would remove, not by where its axis starts; the table holds both directions.

**Third hand-back (`8602db93`, about 02:45):**

**Can this be merged: Yes.** The four review faults are repaired. The last run on
`62c604ca` had 2004 tests passed and 1 failed (`review_h_edge_grids`, then updated); the
six demos passed, and the volume table matched, 38 bodies. Since then `main` is merged in
(`8602db93`), every target builds, and the hole, review-H, history and cylinder tests
pass. After that merge I did not rerun the volume table, which now has a new part, or the
demos.

**How "something to remove" is decided:** a copy is the seed's drill moved, beginning
where it was put. A copy that begins on a face cuts. One that does not is cut from the
stock on the exact body and its volume compared. Up to Next is measured from the first
material it meets. The volume table took 321.5 s of CPU against 297.4 s without the
landing (+8%), measured on this branch, not on `main`.

**Table:** 13 places x repeaters x 3 depth rules = 39 cells, each checking volume against
a hand figure and the count the row says. Each fault put back fails cells: a copy in a
void fails the whole row, 2 cells fail; a Blind copy drilled from the far wall, 4; a copy
that would cut is left out, 10; a copy with nothing to cut is counted as cut, 6.

**Pocket, Circular 4:** Blind built 50,581.1361, hand 50,581.1355 (with the fault
50,553.427); Up to Next built 50,328.6843, hand 50,328.6839.
**Smaller hole, Blind:** Circular 4 built 50,594.7224, hand 50,594.7218 (with the fault
50,482.673); Mirror built 50,815.7130, hand 50,815.7130.

**Extrude Cut and Revolve Cut:** both are counted by one function on the exact body; the
row reads "(2 of 3 cut)". Extrude Cut is tested; Revolve Cut is not.

**Changed expectation:** `review_h_edge_grids` "Y" used to fail the row. It now builds 3
and leaves 3 out.

**Left (in the changelog):** two kinds of copy that would cut are still left out and said
rather than built: an Up to Next copy over a smaller hole; a copy of a Hole on a flat face
whose face is not under it. Not in the table: a copy partly over a hole, on a thin wall,
or with only its rim in material. A Hole that leaves the part in pieces still says
nothing. Item 4 not started.
