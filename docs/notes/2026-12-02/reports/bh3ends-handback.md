# Up to Next, Mirror's plane, a cut that removes nothing, a prompt on close: hand-back of branch `bh3ends` (2026-12-02, about 12:02)

Begun by a Codex engineer (four commits and a commit of unfinished work), who was stopped by the
usage limit at 11:34, and finished by a Claude engineer (Opus). This is the architect's record
of the second engineer's report, which was delivered as a message.

**Can this be merged: Yes.** Branch `bh3ends`, last commit `485ac64`. On a release build the
whole suite passes (1,505 passed, 0 failed, 5 ignored), and `demos/v0.23.sh`, `v0.20.sh`,
`v0.30.sh`, `v0.29.sh` and `v0.1.1-checks.sh` pass.

## What was taken over

Items 1 and 2 were committed but unchecked. Item 3 was committed with a regression. Item 4 was
half done, in the unfinished commit. With the four commits and that one, two tests failed and
a third failed in the whole suite.

## The four items

1. **Up to Next.** It refused any body with a curved face. Now each outline is resolved against
   the flat wall it meets, and a curved face that the profile does reach is refused by name.
   Test: `up_to_next_uses_only_the_wall_met_by_vents_and_an_open_rim_notch` (the notch moved
   over the fillet is the neighbouring case). On the hidden window the tester's enclosure takes
   Up to Next on both the vents and the notch.
2. **Mirror asks for its plane (N-076).** It waits for a picked face, a reference plane, or
   Front, Top or Right. A copy that adds or removes nothing, or stands loose, says so. Tests:
   `mirror_without_a_plane_waits_without_changing_the_document`, `a_boss_mirror_warns…` (its
   test was wrong and was corrected), `a_row_of_cuts_reports…`,
   `a_mirrored_rib_says_when_its_copy_stands_loose_or_adds_nothing`. On the window, the
   tester's rib mirrored across Right says "leaves pieces that do not touch".
3. **A cut that removes nothing says so.** The cause of the silence: on rounded bodies the
   exact volumes differ by the noise of the integral. The first engineer's repair took the
   noise as 1e-9 of the stock's volume, so a 10 mm3 pocket in a 4 m cube read as "removes no
   material" and the suite failed. The allowance is now capped at 0.0005 mm3, half of the
   0.001 mm3 that the window shows. Tests:
   `exact_combination_uses_the_accuracy_of_the_volume_integral`,
   `a_reversed_blind_notch_reports_no_cut_on_a_rounded_enclosure`, `a_one_millimetre_pocket…`,
   `a_stocked_extrude_reports…`. Not checked separately: a boss reversed into the air.
4. **A prompt on close.** The window asks Save, Do Not Save or Cancel, in the window; its own
   close passes once Do Not Save has been answered. Tests:
   `a_dirty_window_close_waits_for_one_of_three_answers…`, `close_save_waits_for_publication…`.
   Quit still asks by a second Quit.

## Files and scripts

Functions of `app/src/main.rs` touched by item 4: the `script_mod!` layout, the `App` struct,
`answer_open_elsewhere`, `start_file`, `finish_file`, `handle_actions`, `handle_event`, and
tests. `handle_shutdown` and `allow_close` are untouched.

Files changed by the second engineer: `app/src/close_prompt.rs`, `app/src/main.rs`,
`app/src/patterns/tests.rs`, `crates/engine/src/combination.rs`, `CHANGELOG.md`.

Demo scripts changed: `v0.1.1-checks.sh`, `v0.29.sh` and `manual/dialogs.py` (the window exits
before it can answer Do Not Save, and the exit now counts as the answer); `v0.7.sh` (a step
that presses "Right plane", from the first engineer's commit).
