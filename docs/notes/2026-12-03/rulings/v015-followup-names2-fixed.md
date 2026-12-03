This is what was asked, found at its cause: a merged plane with two contributors that the
engine would only name from one, and a mirrored face that merged with the base's side. The
fins' top reads "the top of Extrude 1" again, the ear "the end of Extrude 2, copy 2 of
Mirror 1", and the clevis's pin stays concentric when the base and the ear grow. Thank you.
And you found something the designer and I had both read wrongly: the old sketch was not
on the base plane through the origin. It was fixed at the face's own place (x = 20 mm) and
only labelled "Right (YZ)". That changes one of my rulings, and it is the one thing I ask
you to change before I merge.

## One change: a face that cannot be named gets a fixed sketch that says so, not a refusal

I ruled "Sketch on Face sketches on the face that was clicked, or says in words why it
cannot, and makes nothing", because I believed the alternative was a sketch on a plane
nobody chose. You built that, and changed `demos/v0.22.sh` to fit: on a body of triangles
Sketch on Face now answers "This face has no lasting name. Pick a flat face on an exact
body." and makes nothing, where before it made a sketch and only Convert was refused.

That takes something away. A part that is approximate through and through (a Loft, a Sweep
along a curve: `samples/handle-and-funnel.solid`) would take no sketch on any of its faces,
and a designer could add nothing to it. An approximate feature must not lock the part: that
was a finding of two days ago, and it was repaired for a Rib. What was wrong with the old
behaviour was not that it made the sketch, but that it did not say what it had made. So:

1. **Where the clicked face has a lasting name** (after your work: nearly every flat face
   of an exact body): the sketch is on the face and follows it. As you have it.
2. **Where it has none** (a body of triangles; pieces or rims that cannot be told apart):
   **the sketch is made on a plane fixed at the face's own place**, exactly where the face
   was clicked, as before your change; and the window says so, at once and for as long as
   it is so:
   - the status when it is made: that the sketch is fixed where the face is now, why (the
     face has no lasting name: its body is built from triangles; or the piece cannot be
     told from another), that it will not follow the part, and what to do if it should
     (Replace Reference, once the body is exact or the face can be named);
   - the sketch's panel says where it is in words that are true: not "Right (YZ)" alone
     for a plane 20 mm from Right, but its base plane and its distance ("Parallel to
     Right, 20 mm from it; fixed, does not follow the part");
   - its row in the tree carries a mark or a word that a person can see ("(fixed)").
   - Convert, a dimension to the part's edge and a snap to the part are refused on such a
     sketch as they were before, in words that say why.
3. `demos/v0.22.sh` goes back to what it checked before your change (a sketch is made on a
   triangle-only body; Convert explains the refusal; no reference is saved), with the new
   words added to what it expects. Nothing it checked is removed.
4. A fixed sketch whose face later gets a name (the body became exact) is not re-attached
   by itself, and says how it can be (Replace Reference). If Replace Reference already
   does that, test it; if it does not exist for this case, say so.

The neighbours: the Loft's and the Sweep's flat ends in `samples/handle-and-funnel.solid`;
a face of a bent Rib's approximate body that the Rib made; the two pieces of a face that
you say cannot be told apart; a file saved with a fixed sketch, opened again.

Everything else of your branch stands as it is. `main` has not moved since you merged it
except for notes; `git merge main` to be sure, build every target, tests included
(`cargo test --release --offline --no-run`), then: `demos/v0.22.sh` and `demos/v0.15.sh`
three times each, every other `demos/*.sh` once, `cargo test --release --offline --no-fail-fast`,
`tools/gate/volumes.sh`. The rules are those of the last message. Hand back as your last
message, and in `report-names2-fixed.md` in your report folder, at most 200 words, leading
with "Can this be merged: Yes" or "No": the words the window now uses in each of the three
places, `demos/v0.22.sh` as it now stands against what it was, Replace Reference, the
totals.
