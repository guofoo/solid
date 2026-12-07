# Review AK, third read: `close1`, the delta for decision N-181

To reviewer AK (Fable 5.2, decision N-174), resumed. Your second read found AK-2 and
named both repairs; **decision N-181** in
/Users/edwardtan/git/solid-new/docs/DECISIONS.md (on `main`) takes them. Read it
first, then the engineer's brief `docs/notes/2026-12-07/close1-brief-6.md`. Your
worktree /Users/edwardtan/git/solid-new/.worktrees/reviewB is detached at the head I
name in my message; the code and its cells are `498d6482` (14:09; `relations.rs` 115
lines, `close_tests.rs` 192), and the delta is `git diff 89561224..<head>`. Clean
means what it meant: **no loss of work, no wrong part or number, no false sentence.**

## The rule you are reading against (N-181)

1. **The pick** (`gives_way`, one function for the cue and the commit's `trade`): a
   typed length can give way only where its side runs back across the closing axis by
   at least as much as it runs along it; the first of those that remain says which way
   is forward; of those that run back, the longest, the later of two equal.
2. **(c)**: a hair is square already only where the last corner is tied to nothing,
   the chain is typed in full, the pick finds a length, and the hair times that side's
   length over its run across the axis reads as nothing. Otherwise (d).
3. **The claim, with no exception for a named length:** at a close no corner is saved
   farther than reads as nothing from where it was drawn, except the last corner
   moved alone under (b), which is said. The engineer's check over every cell asserts
   it.

## What is asked, in this order

1. **AK-2 by your own four window scripts and `rak2_lean`, `rak2_c_lever`**: every row
   of your table, from the origin and a free start, by Return and by a click: the cue,
   the receipt, the saved corners, and the edit after. Is the leaning wall now what a
   designer would expect at 32 ((32, 0) (29.907, 39.945) (0, 39.945))? The triangles?
2. **The claim of 3, tried to break**: your sweep again with the tightened check; a
   chain whose pick is a side between 45 and 90 degrees to the axis with a hair near
   the edge of what reads; a free start; a chain begun on an older free corner; a
   horizontal closing axis. One corner saved farther than reads as nothing and unsaid
   is the finding.
3. **The pick, one step to the side**: a side at exactly 45 degrees and one a hair
   either side; a chain whose first typed side is the leaning one (which way is
   forward now?); two sides of equal length; a chain with no side left (what is said,
   for a hair and for an exact close); an arc among the sides. **Is it one function?**
   Try to make the cue's pick and the commit's part (a length typed and then given no
   relation; a side whose relation the commit leaves out).
4. **Older cells**: the engineer says no older cell's pick changes and none fails the
   tightened check. Check it: the L, the shaft, the diagonals, the rectangles, by your
   own list of "nothing undone".
5. **(1) out, (2)'s measure out, and AK-2 put back under the tightened check, by
   you**: each fails cells, and which. The engineer's counts reproduced. Expectations
   changed against `89561224`: each old and new value and whether N-181 requires it;
   no test lost by name.
6. **The changelog** (its own commit, when I pass you its hash): the two sentences
   you found false, now; the leaning wall's figures; every quoted sentence and number
   against what you ran.
7. **In two lines**: is (c) now one a designer can predict, and is there a sixth
   door.

## Rules

Every rule of your first brief (`review-ak-brief.md`, "Rules that are not
negotiable") and the two of the second (a run of more than a minute is a task you can
stop; "stand still" when I say it, at about 16:00 today) bind as before, all of them.
No whole run of the app's crate (the engineer makes it and you rely on it: say so).

## What to hand back

Add a section "Third read" to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAK/review-ak-close1.md . Your
final message, at most 200 words: **Clean** or **Not clean** first; items 1 to 7 each
in a line; findings worst first with steps an engineer can repeat and the saved file;
the runs with counts; what you did not run.
