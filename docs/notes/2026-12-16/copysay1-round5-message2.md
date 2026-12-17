# copysay1, round 5, second message: the app's test file is yours to change (to the Codex engineer), 2026-12-16

You stopped where the brief told you to, and you were right to: the brief said
nothing under `app/` should need to change, and the table it asks you to extend
lives in `app/src/patterns/tests/copy_sequences.rs`. That line of the brief was
mine and it was wrong: I took the returned-files harness for a test of the
model's crate without looking. Decision N-436.

## Go on, with this

1. **Test code under `app/` is in scope**: `app/src/patterns/tests/copy_sequences.rs`,
   its registration in `app/src/patterns/tests.rs`, and any other test file
   that holds an expectation law M (d) changes. **Production code stays in the
   model's crate**, as you plan; the stop rule for production code outside it
   stands.
2. **The three expectations you name change by law M (d), and only by it.** The
   ledger's saved sentence (`book.saved`) is, for a pick that carries a
   removed-repeat record, the sentence the document shows **at each Save**, not
   the one at the loss; after the older Save and the return, what is shown is
   what was shown at that Save. A pick with no removed-repeat record keeps the
   ledger's old rule. Where the ledger computes the shown sentence, it does so
   from its own hand-written phrases and its own book of names, as it does now,
   not by calling the function under test.
3. **Run the walk red first** with the three expectations changed and the model
   untouched, and give the count of prefixes and of distinct files that fail
   (that is finding 2 as a table). Then the repair.
4. In the hand-back: every expectation changed in the app's tests, old rule and
   new, with the line.

Everything else in the brief stands: the mixed-length variants for finding 1,
each repair alone taken out, the changelog's two lines, the runs (the app's
module list there already holds `patterns::`), the windows, the report.
