# Review AM of `close2`, second read (Opus 5.5, on `b2b374a1`), handed back 2026-12-12 at about 00:12

The same reviewer as the first read (`docs/notes/2026-12-11/review-am-close2.md`). Its
hand-back, word for word; its figures are `review-am-close2-r2-figures.txt` beside this
file (a copy of `reviewAM/r2-figures.txt` in the scratchpad).

---

close2, second read at b2b374a1: **not clean**, on one finding. It breaks N-191 ruling 4 ("no true older answer changes").

**Finding.** The new head refuses true trades where a typed angle is a hair off 180. Window steps: Front sketch from the origin, 30 right, 40 up, then type "30 179.9999" and close by Return.
- e2c44c40 and 89f453d0 squared the close and said Line 3's length "follows from the close". Freedom is 0, which is true.
- b2b374a1 says "was not squared", also freedom 0.
- Then set Length 1 from 30 to 32. On e2c44c40 the outline stays a rectangle. On b2b374a1 the closing side leans 2 mm (4:(2.0,40.000052)).
- "30 179.99999" behaves the same. "30 180" is unchanged.
- On the grid this is 272 cells: 1e-6 rad on every size, and 1e-4 rad at width 5, height 120 or 200.
- Cause: the clause `|| held.lengths >= left.lengths` in `add_only_what_holds`. With it taken out, the 272 agree again and all 3,960 drops pass the freedom and first-edit checks. But the exact-contact test then fails (freedom 3 against 2), so the clause needs a sharper test, not removal.
- No table has a typed angle near 180, so nothing caught it.

**Confirmed:**
1. **Grid:** 32,764 closes. 30,916 agree, 1,848 differ and say so, 0 move unsaid. 3,688 end with a typed length dropped; none has more freedom than with the length kept, and none fails the first edit.
   - AK-3 by Return and by click, alever-ret, row 406 and row 409 match the engineer's replays to the digit. Each saves its corners as drawn, keeps every typed length, and leaves freedom 3. After Length 2 → 50, Line 4 stays 30.000 mm (it leans 7.5°, since nothing holds its direction).
2. **Tests:** the 12 changed Swing expectations now match the OldCue answer (lengths [30, 40, 30], corners as drawn, plus the new contact check). They are required by rulings 2 and 3, and stronger than before, not weaker. Every close table row carries the freedom check and, where a length is kept, the first edit.
3. **Twenty window scripts:** all 20 logs and all 20 saved files are byte-identical to e2c44c40, so none differs.
4. **Rule-outs:** each one fails tests: N-191 out (3 tests), the note out (1), old points skipped (2), the corner check out (3), the old cue order back (2).
5. **Cue:** 1,016 cues announce a move the commit does not make. All 1,016 receipts, and all 1,848 refused closes, say "was not squared". The changelog's known limit is as wide as that.
6. **For the ruling:** after AK-3's commit, adding Vertical by hand moves only the last corner, 0.0029 mm, and freedom goes from 3 to 2. Then Length 2 → 50 leaves Line 4 at 30.000 mm with a rise of 0.000475 mm, which reads as nothing. On the changelog's example (harness only) the corner moves 0.007 mm and freedom goes from 1 to 0; the Alt side stays 30 mm, rising 0.0003 mm.
7. My earlier findings 2 and 3 are closed.

**Runs:** the model's two file tests passed (3 and 7). The app's whole crate passed: 1,087, with 4 ignored, from 22:25 to 00:11, 1 h 46 min wall. It ran with 6 build jobs and no test-thread limit, so not under N-195; it started before that rule.

**Not run:** the 34 demos (time); the typed-angle case by click on the window (harness only).

Worktree clean at b2b374a1; no app of mine running. Figures are in /private/tmp/claude-501/s/283008210176/scratchpad/reviewAM/r2-figures.txt.
