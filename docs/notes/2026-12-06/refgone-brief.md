# `refgone`, second part: the repair (decision N-135)

To the engineer who made the diagnosis (`refgone-triage.md` beside this file). Your
diagnosis was exact and is accepted: one rule behind the three cases, 31 references called
gone while exactly one edge between the same two faces is there. The repair is yours, on
the branch `refgone`, which is cut from `main` and checked out in your worktree
/Users/edwardtan/git/solid-new/.worktrees/fixhist . You now commit there, on that branch
only.

Read first, whole: decision **N-135** in
/Users/edwardtan/git/solid-new/docs/DECISIONS.md : it is the rule you build, every
numbered point of it, and it is not quite the repair your report proposed. Decisions
N-103 and N-131 for what "done" means.

## The rule, and where it differs from your proposal

Your proposal: take the only edge between the two faces; use the ends, then the nearest
piece, only to choose among several. N-135 keeps one more thing: **an end still speaks
against an edge when its face is one that its own feature still makes.** The reason is a
case your table does not hold. Two pieces of one edge stand between faces A and B (a
hole's wall crosses the edge); a Fillet is on the left piece, whose far end is the block's
end face. A cut made before the Fillet (rolled back and inserted, or its sketch widened)
removes the left piece and that end face. One edge is left between A and B: the right
piece. "Take the only edge" moves the Fillet onto it without a word. Under N-135 the end
face is still made by its Extrude and is not at the candidate's end, so the candidate is
spoken against and the Fillet is refused, which is true.

So, in N-135's order:

1. Candidates: the edges between the same two faces. None: "is gone".
2. Evidence: a face named at a stored end, **that its own feature still makes**, must
   stand at an end of the candidate. An end that names no face (a seam's junction), or
   only faces that can no longer be made (their curve deleted or replaced, their feature
   deleted or switched off), says nothing. *How "its feature still makes it" is decided
   is yours to find and to show*: from the document (the item is there, not suppressed,
   and its sketch still has that curve), or from the names of the maker's own body; say
   which, where it lives so that the engine stays free of the document's types, and what
   it costs in builds (it must cost none on the path where the stored ends match
   exactly).
3. One candidate left: it is the edge.
4. Several left: the one whose ends are the stored ends exactly. **Every reference that
   is found today is found on the same edge**: show it (the suites and the volumes table
   are part of that; say what else).
5. Still several: edges already taken by the same row's other references are not
   candidates (the link's Fillet 1 holds both halves of a rim); then, for a sketch, the
   piece nearest where the sketch last held the curve (define "nearest" and show it
   cannot flip between two builds of the same document); else "has split", with the way
   to replace the pick that exists.
6. Candidates there and every one spoken against: the words say the edge has changed its
   ends (propose the sentence, in the form of the two that exist; it names the edge as
   the tree does), not that it is gone.

**One rule in one place**, used by `part_reference` (the sketch's references) and by
`bindings.rs` (Fillet, Chamfer, and whatever else resolves an edge by name: list every
caller). Not two copies. No change to the file, no change under `vendor/`. Two picks of
one row that now find the same edge (both halves of a rim that is whole again) are one
edge to the feature: say what the Fillet does and what its row lists.

## Held by a table (N-103)

Start from your own `refgone.rs` and make it a test of the model's crate, generated from
lists, built through the document's commands on copies of the designer's three parts
(they are in the notes; a test reads them from where the repository tracks them, or
from fixtures you add: a file added under a folder that a recorded corpus covers is
checked against that record, N-130):

- your 71 cells, each now asserting **which rows build, the sentence of each row that
  does not, and the part's volume**: where the edit draws the same shape again (a line
  or an arc redrawn between the same ends, a notch put in and taken out, a row switched
  off and on, Undo of anything) the volume is the part's as saved, to the last digit;
- the four cells you could not make, made another way or listed with the refusal;
- **the case above** (a piece removed with its end face while the other piece remains):
  refused, and the Fillet has not moved. Build it as a real document and assert on the
  body: no blend face stands on the right piece;
- an edge whose end is clipped by a cut inserted before the feature that refers to it
  (N-135 leaves it refused, with the new words: assert them);
- a Fillet with one pick on one of two pieces, its telling end redrawn ("has split");
- both neighbours of an edge redrawn at once; a boss flush, not flush, and flush again;
  each "Delete ... only" followed by Undo;
- the same through a save and a reopen in the middle of each of five cells of your
  choosing (the reference is found from the file as from memory).

Report the three counts again after the repair (survive; called gone or changed while an
edge between the faces is there; rightly gone), and for every reference still in the
middle count, which point of N-135 leaves it there. **With the repair taken out the
table fails: how many cells.**

## One step to the side, reported and not necessarily repaired

- A Circular Pattern's axis taken from a round face or a rim that a later feature has
  split (by-hand session 10 found it refused; the changelog lists it under v0.34.1's
  known problems): does the same rule find it now? If one more caller of the one rule
  repairs it, do it and add its cells; if it is another mechanism, say so in two
  sentences and leave it.
- A Hole's face, a sketch's support face and a pattern's seed found by name: do they go
  through this rule at all? (Faces have no ends; say what their "gone" means.)
- `opens_as_main` records what each recorded file builds on `main`. A file recorded with
  a failed row that now builds changes that record: list each such file and row, and
  change the record only for those, each with the reason. `link-redraw-broken.solid` in
  the notes was saved broken: what does it build now?
- What Delete's bar names for "Delete Union 1 only" on the link after the repair, and
  whether anything it leaves out still fails.

## Evidence

The whole test crate of every crate you touched (engine, model, and the app's if you
touched it), `tools/gate/volumes.sh` (39 bodies as recorded), the demos that pick edges
(Fillet, Chamfer, sketch references, patterns: name them) through `tools/gate/demos.sh`,
and on the hidden window of your branch's build the designer's case 1 and case 2 by
their own steps on a copy of `link.solid`: every row builds, and the volume is the
link's. One heavy run at a time, in the foreground of your own turn (your last turn
ended with a run still in the background: not again). Logs under your scratch folder,
each with its commit at the top; never cut a run's output with `head`.

The changelog: a section under `## v0.34.2: repairs (in work, not tagged)`: what the
designer did and saw, what they see now, what is left as known (N-135's list), and that
v0.34.1's known problem on this is repaired here.

## Rules, unchanged

As in the diagnosis's brief: the app only hidden with `--remote`, a copy of a file and
private data and lock folders, stopped with `quit`; never `--help` or a bare `solid`;
never kill; never `patch` (use `git apply`), nor `log`, `ni`, `ns`, `nrb`, `nrd`, `myip`;
no network, no installs; offline builds with `CARGO_BUILD_JOBS=6`; nothing changed in the
shared checkout or under `docs/notes/`; a test takes its temporary folder from
`TempPlace` and waits for a fact, never on the clock; a refused command is not worked
round. If the architect says "stand still", finish the command you are in and start no
build, test, demo or app until "go on". Times from `date`.

About four hours. Where N-135 cannot be kept as written, stop and say where and why
before building something else: the ruling is the architect's to change.

## What to hand back

At most 350 words, leading with **"Can this be merged: Yes"** or **"No"** and why: the
commits; where the one rule is and who calls it; how "its feature still makes it" is
decided and what it costs; the table (cells; the three counts before and after; how many
cells fail with the repair out); the case of the removed piece; the sentences, word for
word; what a recorded file now builds that it did not; the Circular Pattern's axis; the
suites, the volumes and the demos with counts from the logs; the two cases on the window;
what is left.
