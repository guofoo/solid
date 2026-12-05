# cpaxis: the engineer's hand-back, and the architect's reading

Branch `cpaxis`, worktree `.worktrees/v018`, head `e26b9aa9` (commits `b2af3f03`,
`e26b9aa9`, cut from `main` at `1e01e088`). A Codex engineer (`gpt-6.2-astra`, high;
session `01a246d8-4cf7-7751-ac61-bb8794951ee3`), from `cpaxis-brief.md`, 07:36 to
08:55. Its logs and pictures are in the scratch folder under `cpaxis/`.

## The engineer's message, as it came

> **Can this be merged: Yes**, after the required independent review. Commits `b2af3f03` and `e26b9aa9` are on `cpaxis`, current with `main`.
> 
> **Designer’s bushing.** Before the repair, “Hole 1 repeated 5 times” silently used world Y. Only three of six holes cut, leaving 42752.6 mm³. Afterward, both panel and status said “Circular Pattern of Hole 1: click a round face or a round edge to turn about its axis, or choose X, Y or Z”. Clicking the bore finished the command. Six holes cut, measuring **42229.916 mm³**. Independent calculations by Pappus and by washers both gave **42229.9156 mm³**. Reopening and saving preserved the bytes. [Reopened bushing](/private/tmp/claude-501/s/283008210176/scratchpad/cpaxis/last-reopen-six.png)
> 
> Properties names the picked face or edge and offers X, Y, Z and Use Pick. Each replacement takes one undo step. Legacy axes retain their saved meaning. The only overlap with another engineer’s files was rim resolution in `bindings.rs`.
> 
> **Regression evidence.** All 180 cells passed. Restoring the Y default failed 112. Test expectations changed from implicit to explicit Y, from straight corners to round rims for Circular, and from immediate creation to waiting, refusing invalid clicks, or cancelling. Linear still accepts straight edges. The generated exit and menu tables passed 2,604 and 2,997 cells.
> 
> **Demo edits.** v0.7:532, v0.11:457 and v0.26:186 now press Y after Circular Pattern. v0.7:34 documents that choice. v0.20:257,292 changed “Picked axis” to “the axis of the wall of Cylinder 1”.
> 
> Linear Pattern gave this bushing three instances along Y, 2.35 mm apart.  
> It still chooses the direction silently.
> 
> All targets built. App/model/engine tests passed, eight ignored. All 39 volumes matched and all 34 demos passed.

## The architect's reading (08:56)

- 34 files, 858 lines in and 253 out; the app's `patterns.rs` carries most of it, the
  visit's tables take the new waiting stage, three demos now press Y.
- **An error of the brief's, found in the diff and not the engineer's:** ruling 2 said
  a straight edge has no axis and is refused. On `main` a straight edge IS an axis of a
  Circular Pattern (the pattern turns about the edge's own line: "Pick a straight edge
  or a cylindrical face for the pattern axis"), as in SolidWorks, and a round edge was
  not. The branch, as briefed, takes round faces and round edges and refuses a straight
  edge at the click, while still building an older document that names one. A new
  pattern about a straight edge can no longer be made: a habit taken away by the
  architect's ruling. Corrected in the second round: a straight edge gives its own line,
  a round face or a round edge its axis.
- The Linear Pattern, as asked in two lines: on the same bushing it made three copies
  along Y, 2.35 mm apart, with no question. The same class ("a command does not build
  on a guess"), not ruled yet: it is put to the next by-hand session rather than
  changed now, because every demo that makes a row passes through it.
- Goes to review X (reviewer Q, who reviewed `picks` and knows the visit's rules).
