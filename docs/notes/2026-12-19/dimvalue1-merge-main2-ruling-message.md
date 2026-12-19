# dimvalue1, second merge: rule (iii) is ruled; go on (message to the engineer), 2026-12-19 (decision N-487)

You stopped where the message told you to, with the table. The stop was
mine to have spared you: the question was ruled on 15 December and I
wrote a stop over my own ruling.

## The ruling (N-396, N-401; `docs/DECISIONS.md` in the main checkout)

**A numeric field and every sentence that repeats it show six decimals,
by the model's `field_number`; the dimension's Value is such a field.
This is display only, never storage.** N-396 put it back after the rule
"a number a person gave is shown whole" could not be built (a field does
not know who gave its number: "9.999999999999972", "0.30000000000000004"
and "7.619999999999999" were what it showed). N-401 said of this very
meeting: whichever branch merges second makes this branch's calls the
field's function, and its numbers table reads "0" for a stored
0.000000001 and "12.345679" for 12.3456789, a change of expectation by
a ruled law, written by hand.

So, in the merge:

1. `ask::value_text` is one call of the model's `field_number`. It stays
   the single place that the Value row and every sentence of the ask take
   a number's text from (law C2 of N-405 is that one place, not the
   digits). `full_number` goes if nothing else calls it (`main` has
   already removed it); its assertions in `app/src/fields/tests.rs` follow
   `main`'s version of that test, and if a test name of either side
   would vanish with it, say so by name instead of dropping it.
2. The numbers table (`dimensions/ask_ends.rs`, the two stored numbers
   0.000000001 and 12.3456789) keeps both numbers. Its sentences are
   written again by hand with "0" and "12.345679". Each of the changed
   expectations is named in the hand-back with this law.
3. **What the table must now hold, because the field no longer shows
   every digit:** for both stored numbers and for every end made
   *without* typed text (Return, Tab, a click, Save, a command, Escape,
   on both paths), the number in the saved file is the stored number,
   whole: 0.000000001 and 12.3456789, read from the file's bytes. This
   is where rule (i) of the first message earns its keep: whether the
   person typed is `main`'s record, so the six-decimal text that the
   field shows is never taken as a value. **If any end writes 12.345679
   or 0 into the file with nothing typed, stop and report it:** that is
   a wrong saved number, and no merge.
4. With text typed that equals what the field shows ("12.345679" typed
   over a stored 12.3456789): the person typed it and it is taken; the
   file holds 12.345679. One cell says so.
5. A stored length below 0.000001 mm can only come from a file edited by
   hand. Its ask reads "... or Escape to keep 0" while a typed 0 is
   refused. It goes into the changelog's still-open list in one
   sentence of yours; no code for it.

Everything else stands as in the first message
(`followup6.txt` in your folder): rules (i), (ii), (iv), (v), the stop if
two tables cannot both be green, the cell of N-463, the count of test
names, the runs, the windows, the hand-back as `report-merge2.md`. Your
`merge2_numbers.tsv` goes into the hand-back as measured, with the 567
differences counted as the rule's and not as faults.
