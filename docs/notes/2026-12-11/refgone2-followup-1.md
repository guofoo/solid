# `refgone2`: review AL's findings and the architect's rulings, back to the engineer (2026-12-11, 21:55)

Review AL (a Codex reviewer on `gpt-6.3-astra`, who wrote none of this branch) read
`bde1c82d`, with your four hand-over items left out on purpose. It is not clean: three
faults and two sentences of the changelog. Your four items and your whole runs on
`899ff6dd` are noted; the reviewer reads them in its second pass, together with the
repairs below. Same branch, same worktree, same rules as your brief.

The reviewer's report: `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-refgone2/report.md`.
Its evidence is in the same folder, read-only for you (copy what you need, change nothing
there): `parts/` (two-picks, two-become-one, case-collision, case-accent, rim-three,
rim-two, mixed-middle), the tests it wrote (`edge-side.rs` `audit_coalesced_set`,
`side.rs` `audit_case_collision` and `audit_case_unicode`, `rim.rs`
`audit_partly_restored_rim`), their output (`edge-side.txt`, `sides.txt`, `rim.txt`), the
window runs under `checks/` and `windows/`, and the hand figures in `hand.py`, `hand.txt`.

Reproduce each on `899ff6dd` first. If one is already gone there, say so with the run
that shows it, and do not repair it.

## 1. Two stored picks found as one edge (finding 1): a wrong count and a name saved twice

Ruling: **Edges counts and writes by edge of the body shown.**

- Where two stored picks are found as one edge, "Picked", the count of ends not held, the
  receipt at Return ("now has N edges") and the guard on the last edge each count it once.
- Return writes one name for that edge, once. No saved Fillet or Chamfer holds the same
  name twice.
- Until Return the stored picks are not touched: Escape leaves both as saved; Undo of
  Return brings both back; with the dividing row unsuppressed and no Return between, both
  pieces are found again.
- A click on the lit edge takes away that edge, which is both stored picks. If it was the
  only edge, the guard on the last edge answers as it does for any last edge.

Held by cells on a real document (the reviewer's two-picks part, made by the test), which
assert on the saved file (one name), on the words of the count and of the receipt, and on
the volume against the hand figure (79414.159 for the single round); one cell each for
Escape, for Undo and for unsuppress without Return.

## 2. A row's name with its first letter changed (finding 2): the notice names another row

Ruling: **a row's name is never changed in a sentence, in case or in anything else. A
sentence that starts with a name starts with a fixed word instead.**

Both places in `crates/model/src/document/finish_edges.rs`: the new notice (yours, line
235 at `899ff6dd`) and `status_lost` (line 69; `main` and v0.34.2 as tagged have this one,
so the changelog says so in one sentence). The reviewer's point on a first letter that is
not ASCII is the same fault and is closed by the same repair. Cells: two rows whose names
differ only in the case of the first letter, and a row whose name begins with a letter
outside ASCII; each asserts the whole sentence. The cells of your tables that hold the
capital change their expected words in the same commit; no other word of them changes.

## 3. Delete does not name a Chamfer on a rim that stays split (finding 3)

On `main` an edge's ends always hold, so Delete names this Chamfer. This branch's
exception for a rim of one feature (`named_items`, `Document::rim_of_one_feature`) is
true only where every row that ends a piece of that rim goes with the answer. With three
notches and one deleted it is false, and the question no longer predicts the failure.

Ruling: **Delete's question names every row the answer will leave failed. The rim's
exception holds only where the rim is whole after the answer; elsewhere a rim's ends hold
as any edge's ends do.**

Cells in the delete table, on real documents, asserting on the question's words and on
what is built after each answer:
- (i) one divider, deleted: not named, found whole, as today;
- (ii) the reviewer's `rim-three`, the first of three dividers deleted: Chamfer 1 is
  named; "only" leaves it failed with the words it has today; the volumes against the
  reviewer's hand figures (24962.371 before; 25027.450 with the notch back and the bevel
  lost);
- (iii) the dividers at both ends of the piece deleted and a third elsewhere on the rim
  kept. If the plan can know this from what it holds, it is named. If knowing it needs
  the build, do not plumb that in: stop on this case alone, say what it would cost, show
  what the window does today with figures, and it goes into the changelog's known limits.

## 4. The notice cut short at 1320 x 900 (finding 4)

Not this branch's fault and not repaired here: the layout is `smalls2`'s (v0.34.4). But it
is this branch's notice that is cut, so its piece of the changelog says in one sentence,
under what is not repaired, what cannot be read at that size (the reviewer's two cases:
H1's Sketch 4, and the second sentence on `mixed-middle`).

## 5. Two sentences of the changelog (finding 5 and the count)

- "An edge kept as it is now is the whole edge" is true of the bracket and false in
  general: on `tc1-left-left-circle-deleted` Return keeps 65 of 100 mm, ended by the
  profile's boundary and the cutter that is left. Say what Return keeps (the edge as it
  is found now) and keep the bracket as the example it is.
- The count over 851 parts is a sample of an earlier day; the tree now tracks 1,266, with
  ten notices (seven of the first kind, three of the second). Give the count its date or
  bring it up to date; your choice, say which.

## What I need back

For each of 1 to 3: the cell named, and its failure with the repair out. The whole test
crate of every crate touched (model, app; engine only if touched), the 34 demos and the
table of volumes, on the final head, on the v0.34.2 platform as before. The changelog
piece as a commit of its own. What was not run, listed.
