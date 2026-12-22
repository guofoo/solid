# Review CT, a short go-on: the changelog sentences not yet checked, 2026-12-20

Your read of round 7 is taken as clean (the ruling is in the next
decision row). Findings 1 and 2 are inside what was ruled at N-623: a
way out that never holds the text ends the visit, by design. Finding 1
is queued as a matter of words (the bar names a field whose Undo has
ended). Findings 3 and 4 are corrections to the engineer's report and
are recorded.

One thing is owed before the branch merges. Your first pass found
four sentences of the changelog entry untrue; the round rewrote the
entry; you confirmed nine sentences in the window and listed seven
as not checked. **Check those seven, in hidden windows on the trial
(`trialC`, `2427ee47`), each sentence against what the build does:**

1. the Circular Pattern 360 example;
2. Apply counting when it says "already has these settings";
3. leaving by a tree row;
4. a Path's free corner;
5. the first picks of Select and Dimension;
6. the name for a copy (never press Save As; the copy's name field
   alone, by Return, with a document that has a path, only if the
   route opens no system dialog; if it would, say so and leave it);
7. "Before the first such save the fallback is the value the form
   opened with."

For each: the sentence as the entry has it, the keys and clicks, what
the window showed, true or not. If one is false, what would be true.
Nothing else is asked; if you meet a loss of work or a wrong number on
the way, it goes first.

Runs and rules as in your message: windows hidden only
(`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, private
`SOLID_DATA_DIR` and `SOLID_LOCK_DIR`), ended by the remote client's
`quit`, never `kill` or `pkill`; `solid` has no `--help` (`solid
--help`, `solid` alone or an unknown flag opens a real window on the
owner's screen); never press Open, Import STEP, Save As, Export STL or
Export STEP and never Save a pathless document. No run of the app's
test binary is needed; if you make one, read
`ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`
first, start only while it prints 0 or 1, and write the count you
read beside the run. Both worktrees clean at the end.

Hand back: your last message is the report and its only copy: the
seven as a table, then anything else, then the windows you opened and
`git status --short` of both worktrees.
