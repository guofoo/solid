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
