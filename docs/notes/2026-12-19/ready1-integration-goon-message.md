# ready1: go on (message to the integration engineer), 2026-12-19 (decision N-567)

Your stop was right, and the merges are taken as you made them
(`18ac259f`; the one conflict kept both tests, the second under the
name `a_clicked_curve_stores_and_shows_the_rounded_length`).

**Ruled: the fixture is yours to repair, as the integrating engineer
(N-069), and it does not go back.** `repeattoggle1`'s test
`marked_repeats_supersedes_t3_fixes_idle_outer_tag_and_blocks_keep_false`
(`crates/engine/tests/absent_original_instance.rs:251`) builds a
`Repeat` that `copysay1` gave a required field, `name`. No assertion
of that test reads a name. Give it one as `copysay1` named the others
in the same file (line 147: `RepeatName { label: "Linear Pattern
1".into(), kind: RepeatKind::LinearRow }`; the fixture is a linear
Pattern), in a commit of its own on `ready1`, its diff in your report.

**The rule for anything like it that the build shows next:** a
fixture or a call in one side's new code that lacks a field or an
argument the other side made required, where no assertion of that
test reads the value, you supply as the other side's own code does,
one commit, each named in the report with its diff. **You stop**, with
the cells, if an assertion, an expected value or any file outside
`tests` would have to change, or if a test of either side fails once
it compiles.

Then the runs, one at a time, release, offline, four threads:

1. The seven guards again (an engine test file changed, N-551).
2. The engine's whole crate, `--no-fail-fast`.
3. The app's filters you listed as not run (`dimensions::`,
   `editor_entry::tests::transition::`, `fields::`,
   `refresh::tests::bar_fit::`, `visit::tests::savehand::`,
   `combine::`, `patterns::`), both conflict tests among them by name.
4. The model's targets you listed (`removealone1`, `repeatin1`,
   `repeattoggle1`, `copykept`, `copysay`, `copywords`, `hole_copies`,
   `repeat_history`, `round_part_dimensions`).
5. `tools/gate/volumes.sh`.

The whole of the model's and the app's crates and the demos run once
on a node after your hand-back; say what you did not run.

As before: the sandbox is on (no window, no demo script, no process
listing); `git apply` or `/usr/bin/patch`, never the bare `patch`;
nothing pushed. Hand back `report2.md` in your folder and your last
message the same text: start and end from `date`; a stop first if
there was one; each fixture you repaired with its diff; the table of
runs with exit, passed, failed, ignored; what was not run;
`git log --oneline --first-parent main..HEAD`; `git status --short`.
