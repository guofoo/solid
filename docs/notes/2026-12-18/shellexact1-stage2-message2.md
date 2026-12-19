# shellexact1, stage 2, continued: your session ended while you waited; nothing in the worktree is lost (second message to the agy engineer), 2026-12-18

Your run ended at 18:13 after 105 minutes, while you were waiting for a
background task (your last line: "Running Measurement (b) … Waiting for
completion"). No report was written and nothing was committed. The worktree
(`/Users/edwardtan/git/solid-new/.worktrees/new/agyD`, branch `shellexact1`)
holds your eight modified files, uncommitted, as you left them; no process of
yours is running, so the measurement you were waiting for did not finish. One
write of yours was refused by the tool's permissions during the run: say in
the hand-back which file it was, if you know.

Go on from where you were. The task is unchanged
(`docs/notes/2026-12-18/shellexact1-stage2-message.md` in the main checkout).
Four things first, so that an ended session cannot cost the work again:

1. **Keep your state on disk.** Write `progress.md` in your report folder now
   (what is done, what is measured with its figures, what is next) and bring
   it up to date after every step. Each measurement's table goes into the
   folder as a `.tsv` the moment it exists (`measure-a.tsv`,
   `measure-b.tsv`), not only into your messages.
2. **Commit as you go**, in the order the message asked: the change under
   `vendor/csg_brep` as a commit of its own, the facade's, then the engine's,
   then the tests. Commit the kernel's and the facade's change now, before
   anything else, if the Loft tests you already ran passed with them.
3. **Do not end your turn while a command of yours is still running.** Run a
   long command in the foreground, or wait for it, and report only when you
   have its output.
4. **Measurement (a) and (b) come back to me before the tables are written
   only if a stop condition is met** (a body exact today turning approximate
   or refused, a figure moving by more than its written doubt other than the
   seven, a recorded volume changing, a tracked part reading coarser);
   otherwise put both tables in the hand-back and go on.

## Three things I read in what you have so far

I read your uncommitted change under `vendor/` in person.

a. **The kernel's part is as ruled**: `put_planar_face_on_its_plane` made
   public and `put_planar_face_on_its_plane_simple` beside it, nothing else.
   Keep it to that.
b. **The facade's switch is one flag for the whole process**
   (`PROMOTE_LOFT_PLANES`, `set_promote_loft_planes`). Tests run several at
   once in one process: a test that turns it off turns it off for every Loft
   another test is building at that moment. So: the switch is used only from
   test files of their own (each file is its own process); in those files
   every test takes one lock for its whole length through a guard that puts
   the switch back when it is dropped, a panic included; no other test and no
   production code calls it, and a source check holds that. If you see a
   cleaner seam that reaches the engine's worker thread without a flag for
   the whole process, propose it in the hand-back; do not build a second one.
c. **A promotion that fails must not cost the Loft.** `loft` now returns the
   routine's error with `?`, so a Loft that builds today would be refused if
   one face's promotion failed. Show what the body is after a failed
   `replace_surface` (is the face left as it was?). The rule: a face whose
   promotion fails stays as the kernel made it and the Loft is returned
   whole (part (2) then counts that face's doubt); if a failed promotion can
   leave the body damaged, promote on a copy and take it only when every face
   went. Measurement (a) says how often a promotion fails in the corpus: put
   the count in it.

## Hand-back

As the first message says (`report2.md` in your report folder, and your last
message), with `progress.md` beside it.
