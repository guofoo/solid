# `facefirst1`, follow-up 1: the hand-back (Codex), 2026-12-13

The engineer's report, word for word, as it reached the architect at 13:38 (the follow-up
ran from 11:38; head `f82651be` on `facefirst1`). The message it answers:
`facefirst1-codex-followup-1.txt`. What followed: review AW (`review-aw-facefirst1-brief.md`).

---

**Sketch on Face stays active through view changes.** Local commit `facefirst1@f82651be`.

I ran Fillet through `TOOLBAR_COMMANDS`, `DISPLAY_BUTTONS` and On Face. Both pickers stay active through Front, Back, Left, Right, Top, Bottom, Iso, Fit, Perspective, Shaded Edges, Shaded and Wireframe.

Section ends both tools. With Section already enabled, On Face takes one section pick, then returns control to the picker.

On `7222ff6b`, all 117 changed cells dropped the tool (nine clicks × those twelve commands plus On Face). The separate On Face test also failed. All 855 cells now pass, including unchanged document, selection, Undo and identical saved bytes.

The sketch cue replaces “Sketch on Face cancelled” after each view message. On Face restores the cue after completion or cancellation. All 20 previous status responses matched. The hidden-window file matched select-first.

**Real/user/sys seconds**

- Old table failure 108.07/112.73/6.75
- Old On Face failure 9.19/8.50/1.25
- Narrow 204 passed 129.20/200.81/9.83
- Status probe passed 23.76/23.45/1.99
- Release build 12.31/4.87/1.00
- Window passed 4.92/1.49/1.64
- Demos 13 passed 293.33/242.37/26.26
- App 1,286 passed 4852.67/18373.64/488.32

Skipped volumes, other demos and four ignored checks (three timings, solver replay). Clean tree. Nothing left running.