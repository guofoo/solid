# rectsize1, a short round before the review (message to the same Codex engineer), 2026-12-14

Your stage 2 is accepted as the ground for the review: the transaction in the model, the
one-solve hold, the ordered identities, the grid and its three put-backs. The ruling is
decision N-358 in `docs/DECISIONS.md` of the main checkout
(`/Users/edwardtan/git/solid-new/docs/DECISIONS.md`). One thing comes out first.

## What comes out

`Document::sketch_point_field` (`crates/model/src/document/sketch/fields.rs`) refuses a
typed U or V of a point when the move would turn an outline drawn as a rectangle into a
path: "That move would skew the rectangle." Five cells of your grid that reached at the
measurement and on v0.34.5 are refused by it (a rectangle with Horizontal alone, with
Vertical alone, with no ties).

That refusal is not in the three laws of N-352 and I rule against it:
- the person took the ties off; the pointer makes the same move and is not refused;
- law 2: a value the solver can reach is reached;
- a release that refuses what the last one did is a step back.

**A typed coordinate that can be reached is reached, and the receipt says what became of
the outline** where it stops being a rectangle: the point's place as now ("Point 3 at
(30, 20)") and one sentence that the outline is no longer a rectangle, in words you
choose from what Properties then shows (its Width and Height are gone from the panel; say
that plainly). Where the rectangle's ties are there the solver keeps it a rectangle and
nothing changes in what you built.

Unchanged: law 1 (no relation, dimension or datum goes; no point or curve is replaced),
the check that the typed coordinate is the one reached (`accept`), "This point follows
the part.", and every other refusal.

## What to do

1. Take the skew refusal out; add the sentence to the receipt.
2. The grid: the five cells are reaches again, each asserting the typed coordinate, the
   relations and dimensions unchanged (law 1), what the outline now is, the sentence, the
   saved file, and one Undo back to the rectangle. Say the new counts (ordinary reaches,
   reaches with a sentence, refusals).
3. One of the five on a hidden window of the release build, and the same move by the
   pointer's drag on a second window: the two saved poses compared.
4. Runs, at four threads: the grid three times as before; the app's modules you ran at
   stage 2 (fields, dimensions, sketch tools, features, dimension edit, sketch UI); the
   model's sketch tests; the guards that read the sources. **Not the two whole runs
   again**: the reviewer's trial and the run before the tag cover this small change.
5. The changelog's piece follows (if it says a point move that would skew a rectangle is
   refused, it now says what happens instead). One commit on `rectsize1`.

## Hand back

The head; the five cells' words and files; the counts; the pointer's pose against the
typed one; each run's passed, failed, ignored and seconds; the tree clean and nothing of
yours running.
