# Review AK, second read: `close1` at `89561224` (decision N-177)

To reviewer AK (Fable 5.2, decision N-174), resumed. Your first read found AK-1 and
named its class: a close that is called square already hands the solver a hair, and the
solver does with it the hair over the sine of whatever leaves the last corner one
freedom. **Decision N-177** in /Users/edwardtan/git/solid-new/docs/DECISIONS.md (on
`main`) is my answer to it; read it first, then the engineer's brief
`docs/notes/2026-12-07/close1-brief-5.md`. N-172 (3)'s accepted limit is withdrawn.
Your worktree /Users/edwardtan/git/solid-new/.worktrees/reviewB is now detached at
`89561224`, the head of `close1`: three commits on `b5d4f334`. `b76d8926` (12:56) is the
code and its cells (`relations.rs` 120 lines, `close_tests.rs` 388); `d4e2386b` (12:59)
adds tests only, 4 cells where the side before the close has a typed length and a typed
angle; `89561224` (13:01) is the changelog. The delta is `git diff b5d4f334..89561224`.
Clean means what it meant:
**no loss of work, no wrong part or number, no false sentence.**

## The rule you are reading against

With d the last corner's distance from the closing axis through the first corner:
(a) d within the model's smallest length: square already. (b) The last corner moved
alone to a place found without a solve, within N-168's bound: along an untyped line
before it (as before), or, only where d reads as nothing, swung about the corner before
it where that side has a typed length and no held direction; made always, said where it
reads as more than nothing. (c) Otherwise square already only where d reads as nothing,
the last corner is tied to nothing and the chain is typed in full (every side before
the closing one its typed length and a held direction). (d) Otherwise not squared, no
corner moved, and said; a difference that reads as nothing both ways is "less than
0.001 mm off vertical".

## What is asked, in this order

1. **AK-1 and its rows, by your own probes and scripts** (`rak_typed_slant_far`,
   `rak_more`, `slant3015-ret.act`, `slant3015-click.act`): for each, the cue word for
   word, the receipt, the saved corners. Is every move of more than reads as nothing
   now said by the cue and by the receipt, and is the typed 30.15 still 30.15 in the
   file? S1 (the fixed circle), S3 (the 0.5 mm side), S2 (the Path's four refusals,
   and the changelog's sentence on them), S5 (rule (a) out now fails cells?).
2. **The class, not its members.** N-177 claims the solver is never handed a move
   whose size the close has not worked out. Read every place `close_square` still
   answers `Already` or `Moves` and ask what the solver is then asked for. In (c): over
   chains typed in full, **including sides held at typed angles a few degrees off the
   closing axis**, what is the largest move of any corner, and is each move either one
   that reads as nothing or one the receipt names a length for? In (b)'s new arm: the
   nearer of the two points, a side that only just reaches the axis, a side almost
   along the axis, the bound's edge: is the corner saved where the cue said, to the
   last decimal the words use, and does anything else move? One counter-example is the
   finding.
3. **"Typed in full" and "held direction" as built**: how does the code read them
   (where `close_square` is asked there is no solve)? A typed angle; a side squared by
   a relation added later by hand; a side whose length was typed and then cleared; a
   chain begun on an existing corner; a chain typed in full whose first corner is tied
   to something that is not fixed. Does the cue ask the same test as the commit?
4. **(d)'s words** at their edges: degrees where they read, else millimetres where
   they read, else "less than 0.001 mm off ..."; the cue and Return's receipt the same
   form for the same close; no sentence that reads as square or as nothing for a close
   left unsquared. And the reverse: no "less than 0.001 mm" for a close whose saved
   side is exactly on the axis.
5. **What N-177 took away from designers**: the cell of the withdrawn limit, and three
   closes of your own choosing that were squared at `b5d4f334` and are now left
   unsquared and said (a tied corner a hair off; a chain with one side clicked; a D).
   For each: is the result a part a designer would expect at the first edit after
   (by the saved file), and would they know from the words what to do?
6. **Nothing of the earlier rounds undone**: your own list of item 6 of the first
   read, in short (the typed rectangles and "follows from the close", the stepped
   shaft's 65282.30 mm3, the L, the D by Return, F1 to F3 of review Z).
7. **Each of (a), (b)'s new arm, (c)'s "typed in full" and (d)'s third form out, by
   you**, in your private copy: each fails cells, and which. The engineer's counts
   reproduced. Expectations changed against `b5d4f334`: each old and new value and
   whether N-177 requires it; no test lost by name.
8. **The changelog** (its own commit): line 524's sentence, the limit's bullet gone,
   the count of (a), the Path's refusals: every quoted sentence and number against
   what you ran.
9. **In two lines**: is the rule as it now stands one a designer can predict, and is
   there a fifth door.

## Rules

Every rule of your first brief (`docs/notes/2026-12-07/review-ak-brief.md`, "Rules
that are not negotiable") binds as before, all of them. Two more: **a run of yours
that takes more than a minute is started as a task you can stop, never as a detached
script** (decision N-179); and v0.34.2's release check will start this afternoon: when
I say "stand still", finish the command you are in and start no build, test or app
until "go on". The machine is shared with four other workers: one heavy run at a time;
no whole run of the app's crate (the engineer makes it and you rely on it: say so).

## What to hand back

Add a section "Second read" to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAK/review-ak-close1.md . Your
final message, at most 250 words: **Clean** or **Not clean** first; items 1 to 9 each
in a line; findings worst first with steps an engineer can repeat and the saved file;
the runs with counts; what you did not run.
