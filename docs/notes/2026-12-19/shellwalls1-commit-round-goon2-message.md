# shellwalls1, the commit round: go on, with the gates written as they were meant (message to the Shell engineer), 2026-12-19 (decision N-571)

You stopped on my gate 2 as I wrote it, and you were right to: it
said no right final reading changes its written figures, and nine
change their last digit. That wording was mine and it was wrong. A
body built another way differs in its thirteenth digit, and a figure
at a rounding midpoint then writes its last digit the other way; N-559
itself counted 127 right readings whose digits change. Your nine are
that: the same state, the same steps, within one step of hand before
and after, five of them nearer to hand.

## The gates, in full; these replace every earlier wording

A reading is **right** when its built body agrees with hand to 1e-6 in
raw volume and area and both written figures are within one step of
hand (N-538).

1. **Body.** No row whose built body agreed with hand on the merged
   base is off or refused after, on any route.
2. **Final route.** No right final reading changes its state (exact,
   triangles, refused), is no longer right, or gets a coarser step. Its
   written figures may change by a step.
3. **Tracked parts and demo fixtures.** No written figure changes.

**A difference that is only rounding is not a change under any gate:**
raw figures that agree to 1e-9 and written figures within one step of
hand both times. If a gate's words stop you on a difference you can
show is of that kind, list the cells in the report and go on. Stop for
a body, a state, a coarser final step, a tracked figure, or a failing
test.

Everything else stands as in the first message of this round and the
last one: the commits (A2; V5 and `check_volume`; tests; changelog),
"done means", the runs, your own programs at four threads, the
hand-back as `report8.md`. Your table of the three changelog examples
is what I asked for; use it in the branch's changelog.
