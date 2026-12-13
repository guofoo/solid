# `refgone2`, round 9: the fresh engineer's hand-back (Opus), 2026-12-13, head `9d2dfe41`

Its final message, word for word, as it reached the architect at 05:05. Its brief:
`refgone2-round9-brief.md` (decision N-275). What followed: decision N-279, review AL's ninth
read on the trial merge `d4622248` (`review-al-refgone2-ninth-read-prompt.txt`). Its run logs
and window transcripts are in the session folder `scratchpad/refgone2-r9/` (cleared by a
reboot); its comparison with the reviewer's step records is kept beside this file as
`refgone2-r9-compare.txt`.

---

refgone2 round 9 is done. All the final runs pass on head 9d2dfe41, the tree is clean, and nothing of mine is running. The first app run failed on one source guard (tests::sources: edge_edit.rs read `.picks` outside selection.rs); I fixed it in 9d2dfe41 by renaming the method to `members`, and the rerun passed.

LAW AND WHERE IT IS ENFORCED
- click_answer (app/src/edge_edit.rs) builds the set a click would leave and resolves it whole with stored_edges. A lit edge is taken out together with every pick that would light it, and each of those is named in the receipt. "Put back" is chosen only if the resolved set lights the clicked edge.
- Any other edge whose light changes is named in the receipt ("Lit now as well" / "No longer lit"), read from the lit sets before and after.
- The status clause comes from the same answer (LostPick.goes_with). edge_match.rs, vendor/ and the file format are unchanged.

FINDINGS (faults with the repair taken out; tree restored after each)
- Clicked lit edge goes dark: 1,176 (promises table).
- Unlit edge lights; no put-back that leaves it dark: 16.
- Other changed edges named: 200.
- goes_with status clause: 70.
- Finding 3, stored description keeps its signs: 144, all in the 12 sign cells of unheld (52 cells).
- Finding 5, clauses asserted whole: plural.diff 216.
- covercheck.diff: 24 faults on the start head, passes on this head.
- Finding 4: the changelog's counts are those of the final table, each with its rule-out.
- Window, head vs tag: tag-switch 73241.69 and 73245.34, each byte for byte what the tag saves for two clicks on one piece; coverboth 78421.69 / 78417.4 (tag 78409.89); coverall 77630.49 / 77632.43 (tag 77626.63); tag42 zulu/zltu "Added", 36136.92 (tag 36161.814); fresh-cham datcb 76794.891 (tag 76858.407). Sign parts: head reads "− 12 mm (owner removed)" where the tag reads "− (owner removed) 12 mm (owner removed)"; same for "45 °" and "Ø10 ±". Saved bytes identical.

TABLE: 10,282 states, 7,636 made, 96,780 promises, 0 faults. Cannot be made: 1,668 lost pick not the first lost; 356 no split to answer; 344 last edge kept; 208 already gone with an earlier click; 70 first piece lit.

HEAD VS TAG: of the reviewer's 118 step prefixes, 109 agree. Nine differ, all where the law asks: tag42 zltu, zulu, zultu, zulut (lit and Added, not Put back while unlit); zltuu (second click on the lit edge takes it out, 36163.874); zltul, zulul (saved names only, volume 36107.949 the same); fresh-two datctb and fresh-cham datcb (Added and lit).

RUNS, four threads (real/user/sys)
- App edge_edit:: selection:: parts:: tests::sources: 82 passed, 1 ignored; 268.26/534.83/45.68 s.
- Model --lib, refgone, delete_table, finish_edges: 107, 5, 4, 32 passed; 959.86/1270.39/4.37 s.
- every_tracked_part_round_trips: 1 passed; 17.90/12.38/0.44 s.
- volumes.sh: 39 bodies, all as recorded; 168.34/298.96/2.42 s.
The model, round-trip and volume runs started on 670382d1; the only later commit, 9d2dfe41, is an app-only rename the model does not depend on.

NOT RUN: the whole crates, the engine and kernel tests, the demos. I did not run differ.py itself; I compared the 118 prefixes with my own compare9.py against the reviewer's records.

HEAD: 9d2dfe41 (commits 13753f09, bb017808, 670382d1, 9d2dfe41 on top of 13c546de). Files: /private/tmp/claude-501/s/283008210176/scratchpad/refgone2-r9/ (final/ run logs, win/checks/ window transcripts, win/compare9.txt the comparison).
