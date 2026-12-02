`v0.14.5` is tagged with your Delete work in it: fourteen demo scripts and 990 tests pass on
`main`. The tester who found that Delete removed the whole part rechecked it and found all
eight findings gone or repairable. Thank you. The owner has told us to keep going down the
roadmap, and the two things that tester looked for and did not find are in your part of the
code, so they are yours: **v0.16 "History"**.

## The bigger picture

In SolidWorks the tree is a history. One feature failing does not take the part away: the
rest is built without it and the failed one waits to be repaired. And a person can go back to
any point in the history, add something there, and come forward again. Our tree cannot do
either: everything above a failed feature waits, and a cut that should come before a hole can
only be made by deleting the hole and drilling it again. Both testers on `v0.14.3` asked for
these by name. Decision N-050 pulls them in (the rollback bar was cut from v0.4 as N-022).
After your version a person can change the middle of a part's history without taking the top
apart.

## In your worktree

You are in a new worktree, `.worktrees/v016`, on a new branch `v016` cut from `main`.

## Rulings

1. **A failed feature passes its body on.** When a Fillet, Chamfer, Shell, Hole, a pattern or
   mirror of a feature, or a Cut or Union whose tool has failed cannot be built, the features
   above it are built on the body below it (for a combination, the body it would have
   changed). The failed one still reads "(failed)" with its reason. Each feature above reads
   as built if it builds, and "(failed)" with a reason of its own if what it was put on is
   not there without the failed feature ("Chamfer 2: the rim of Hole 1 is not there because
   Hole 1 failed"). "(waiting)" stays only where there is no body to pass on (the base
   feature itself has failed).
   Proof, from the by-hand session: a plate with a hole at X -40, a Mirror of the hole,
   Fillet 1, Chamfer 1, Fillet 2 and Shell 1; the plate changed so that the mirrored hole
   falls off the body; the Mirror fails and the two fillets, the chamfer and the shell are
   there, on the plate with its one hole.
2. **What is shown is what is said and written.** The volume and the other numbers are those
   of the body shown. The status sums it up ("Mirror 1 failed. The rest of Plate is built
   without it"). Export and the command line's export write the body shown and say which
   feature is not in it. Nothing is silently different from the picture. A build still never
   changes the document: a failure is not stored.
3. **Roll back.** With a feature of a part selected in the tree, **Roll Back** shows the part
   as it was just before that feature. That feature and those above it are greyed in the
   tree and marked as rolled back. The status says so for as long as it lasts ("Rolled back
   to before Hole 1. Roll Forward shows the whole part"), so that nobody takes the picture
   for the part.
4. **A feature made while rolled back goes in at that place.** Every command that acts on a
   body (Sketch on Face, Extrude and Extrude Cut onto the body, Fillet, Chamfer, Shell, Hole,
   a pattern or mirror of a feature) acts on the body shown: the new item wraps the item
   shown, and the rolled-back features stay above it. Picks made in this state name faces and
   edges of the body shown (N-042). Each is one undo step, as today.
   Proof, the tester's request: a plate with Hole 1 and Fillet 1; roll back to before Hole 1;
   Sketch on Face on the top, a rectangle, Extrude Cut 2 deep; Roll Forward: the groove, the
   hole and the round are all there, the hole and the round on the faces they were put on,
   and the tree reads from the top Fillet 1, Hole 1, the new Cut, the plate.
5. **Roll Forward** shows the whole part again. The features above keep their picks by name;
   one that has lost its face says so in the usual words and the others are built (ruling 1).
6. **The rule both of you follow.** Another engineer is making Extrude on a face sketch add
   to its body by default (v0.15). Their code will wrap "the item whose face the sketch is
   on, taking that item's place under whatever was above it". Yours must make the same true
   for every command: the body a command acts on is the one the view shows, never "the top
   of the part" looked up again. Today the item shown is the top; rolled back, it is not.
7. **Rolled back is a way of looking**, as Section is: it is not saved and not an undo step,
   and it ends on New, Open, on selecting another part, and when the feature it is anchored
   to is removed or undone away. Save writes the whole document as always. An export while
   rolled back is refused with words ("Roll forward before exporting"), because it would
   write something other than the picture.
8. **Where it is offered.** On the features in the main line of a part: from the top down
   through each feature's body. For the base feature (nothing before it) and for an item
   inside a tool (the cylinder under a Cut), Roll Back is refused with words that say why.
   The view of an inner item already exists from the repair work in v0.14.4 (select a failed
   feature and the view shows the body it works on): one mechanism, not two.
9. **Not in this version:** dragging features to reorder them, a rollback bar that is
   dragged, rolled-back state in the file.
10. **The demo**, `demos/v0.16.sh`: the proof of ruling 1; its export saying what is not in
    the file; the proof of ruling 4; a pick made while rolled back that is still on its edge
    after rolling forward; the refusals of ruling 8; export refused while rolled back; undo
    and redo across a feature made while rolled back; save, reopen, same bodies.
