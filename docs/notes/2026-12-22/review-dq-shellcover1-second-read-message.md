# Review DQ, second read: `shellcover1`'s repair of your Finding 1 (`83a1d926`). The message (to the same agy reviewer), 2026-12-22 (decisions N-709, N-701, N-101, N-103)

Your Finding 1 went back to the engineer and is repaired in two commits on the branch (`111d2019`, `83a1d926`: six files, 62 lines added, five removed; `git diff 2a7ca175..83a1d926`). Its report is `notes/shellcover1-stage4-report-codex.md`, with its probes, tables and logs in `notes/shellcover1-stage4-evidence/`. Read the report's sections 2 and 4 first.

The law it was held to: **"A picked face is still covered" is said only of a body whose triangles close.** Where they do not close, the refusal is the base's, in the base's words ("The shell walls do not close. Change the thickness or choose another opening."). Your Law 2 is not weakened: no Shell with a covered opening is built.

One hour. Your first line is the verdict again, "Clean" or "Not clean", for the branch as it now stands. A review is clean when it confirms no loss of work and no wrong part or number. A fault the base has too, the same, is listed apart.

## Where things are

Your worktree is now detached at `83a1d926`. The base is where it was, `f2009a8f`. Your folder is the same; the notes of this round are in `notes/` beside the earlier ones. This round's report is `report2.md` in your folder, written as you go, and your last message the same text.

## Asked, in this order

1. **The app's modules, first of all.** Nobody has run a test of the app on this head: its engineer cannot. On your worktree: `mass_properties::about::wall_sweep` alone; then `mass_properties::` whole; then `export::` whole. The count of runs of the app's tests before each, as in your first brief (start one only on a count of 0 or 1). A red test is written into `report2.md` at once, with its panic line, before you go on.
2. **Your finding, by your own recipe.** The four Loft cells (walls 1.1 and 1.6 at scale 1, 2.2 and 3.2 at scale 2) refuse in the base's words. A closed body whose mouth is covered by hand still says covered: the engineer's L with a 3 mm arm and two 2 mm walls, and one of your own.
3. **The repair taken out, in each of its three places alone:** the closure check before the opening check in `crates/engine/src/mesh_engine.rs`; the one in `crates/engine/src/shell/direct/mod.rs` with the change in `direct/cells.rs`; the one in `crates/engine/src/exact/recipe.rs`. For each: which test is red, with its panic line; restored, green. Say plainly which take-out no test catches.
4. **One step to the side: the exact route.** In `exact/recipe.rs` an exact Shell whose own triangles do not close now fails its exact attempt and goes to the triangle route. The base accepts such a body as exact without asking. The engineer found no natural case and made one by hand. Look for one: over your 164-row corpus, your far rows (the stocks 1e6 mm out and beyond, where triangles lose digits first) and every tracked part with a Shell, count the Shells that are exact on the base and say for each whether it is exact on `83a1d926` with the same written figures. **An exact build that the base has and this head has not is a finding**: name the document and what both write.
5. **The two rows that changed sentence.** Your `cyl_diagPPP_1e6` and `cyl_diagNPN_1e6` said covered on `2a7ca175` and now say the walls do not close. What does the base say or build for each, and is the mouth open by hand? The same as the base is no finding; a body the base builds right is.
6. **Law 2 again, short.** Your four stocks from both sides on this head: over the threshold nothing sealed is built, under it the volume is the hand figure. The engineer counts 251 of 253 covered rows still covered, each with closed triangles: check ten of them of your choosing, by hand.
7. **A stopped build.** In `direct/mod.rs` a stop now answers "cancelled" before the closure is asked. One probe: a covered Shell stopped at its first step answers cancelled and not a refusal a person would read as final.
8. **A figure to correct.** Your first report gives the body by hand for the Loft at a 1.1 mm wall as 2952.106667 mm³. The engineer gets 2952.234127 mm³ from the test's own `flat_shell(1.1, 1.0)`, and so does the architect by integrating the planes (stock 10906.666667 less a cavity of 7954.432540). Say where 2952.106667 came from, and which is right.
9. **Runs on the head:** the engine's `shell_flat` and `shell_far`; the model's `shell_documents`. The engine's whole crate and the other model binaries are the engineer's (555 passed; its table) and the node's.

## The report

The verdict first. Then each finding with the recipe that shows it, what both trees show and the figure by hand. Then items 1 to 9 in order, each take-out with its panic line, every run with its start from `date`, exit, counts and seconds, every window with how it was ended, what you did not run and why, and that both worktrees are clean at their heads and nothing of yours is running.
