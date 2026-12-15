# toolwrap1, round 2: rows that do not change within a mode (message to the same Opus engineer), 2026-12-15

Your repair does what N-357 asked, and the table is the right one. Decision **N-370**
(the last row of `/Users/edwardtan/git/solid-new/docs/DECISIONS.md`, main checkout) takes
it and adds one law before the review. Read it first.

## What is not taken, and why

In a sketch on a part at 1,320 points (the width the window opens at) the sketch's bar
is full to the last point, and the caption beside its size field changes with the tool:
"Size", "Diameter", "Radius" (`sketch_ui/picking.rs`), "Length / angle" between a line's
corners (`sync_sketch_tools` in `app/src/sketch_ui.rs`). So choosing Circle moves the
view 34 points; a line's corners would move it again, hence the hold through a gesture
on every path of `handle_event`, with buttons clipped meanwhile; hence four demos changed
to read the view before every click. Each step answers the one before it. The cause is
one label whose width changes.

## The law (N-370, added to N-357's)

**Within one mode (a part, a sketch, a sketch on a part) and one width, the toolbar's
rows and every control's place are the same whatever tool is in hand, whatever is
selected and wherever a gesture stands. A control that can appear has its room; words
that change have one room.**

1. **The size's caption keeps the room of "Size".** What the field takes (a diameter, a
   radius, a length and an angle) is said where it costs no width: the field's own hint
   already changes with the tool (`set_empty_text`), and the status bar says the tool's
   sentence. Choose the form that reads best and say what you chose; a person must still
   be able to tell that Circle's number is a diameter and Sketch Fillet's a radius.
   Tests that read the caption's text (`sketch_ui/picking/tests.rs`, your own line test)
   follow what you choose.
2. **Find every other thing in the bars whose width or presence changes within a mode**
   (a caption, a button that appears with a selection or a tool, a field that shows and
   hides: `sketch_copies/panel.rs` hides the size's label, for one) and give each its
   room, or say why it cannot move a row.
3. **The hold through a gesture goes.** The hold from a press to its release stays only
   if a row of the table needs it; say which.
4. **The four demos (v0.3, v0.8, v0.10, v0.12) return to `main`'s text, byte for byte,
   and pass unchanged.** That is the proof of N-357's last clause: at the widths where
   one row holds the buttons, nothing moves. If one still cannot pass unchanged, stop
   and say exactly what moves and why, before changing it.
5. **The table gains the law:** for each mode and each of your 59 widths, by every tool
   in hand, by a gesture in each of its stands (nothing placed, a first corner placed, a
   line between corners, Sketch Fillet picking), by nothing and something selected: the
   rows and every control's rectangle are the mode's own at that width. Red first where
   it is red (Circle at 1,320 in a sketch on a part is).

Taken as you made them: the fixed room for the words about the part's edges; no least
width for the window and a separator leading a wrapped row (both stay listed in the
changelog); the 3 points by which one row stands left of `main`'s at 1,320.

## `main` has moved

`barfit4` is merged (decision N-369): the status bar's words, with changes to
`app/src/main.rs`, `refresh.rs`, `fields.rs`, `sketch_ui.rs`, `picks.rs`, `selection.rs`,
`state.rs` and a new label in the tree's rows (`object_list.rs`: "(notice)" beside a
row's button). First `git merge main` in your worktree
(`/Users/edwardtan/git/solid-new/.worktrees/new/trialB`, branch `toolwrap1`); the
changelog's pieces all stand under "v0.34.6 (in work, untagged)" and no line of `main`
is lost.

## Runs, at your final head on the merged tree

Each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, as tasks you can stop: the
build; your table and the guards that read the sources
(`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines:: tests::toolbar_wrap::`);
the bar's tables that `barfit4` brought
(`-- bar_answers:: bar_fit:: bar_history:: finish::reach_table::`); `sketch_ui::` and
`sketch_tools::`; **the app's whole crate, once** (`cargo test --release --offline -p solid --no-fail-fast`;
this is the run on the merged tree that decision N-342 asks for, so the review will not
repeat it); `tools/gate/demos.sh` with the four demos as on `main`; `tools/gate/volumes.sh`.
Each take-out again where its code changed, and the new law's take-out (the caption's
room): its cells fail on content.

## Hand back

Your last message is the report, in full: the head and commits (the merge named); what
the caption says now and where the rest is said; every other thing you found that
changed width or presence, and what became of it; whether any hold remains and which
row needs it; `git diff main -- demos` (it should be empty); the table's size and its
red cells before; each run's command, passed, failed, ignored, seconds; pictures at
1,320 of a sketch on a part with Line, Circle and a line between corners; what you did
not run; the tree clean, every hidden window you started ended with `quit` and seen
gone, nothing of yours running. The rules of your brief hold, with one new rule at the
end of `/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`: read a value
from the window whole with the node's `json=1` form, never from the compact tree.
