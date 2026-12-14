# `savehand1`, stage 1: the hand-back (Codex, a fresh engineer), 2026-12-13

The engineer's report, word for word, as it reached the architect at 13:26 (the stage ran
from 12:55; head `5219e373` on `savehand1`, tests only). Its brief:
`savehand1-stage1-brief.txt`. Its full inventory, observations, window checks and proposal:
`savehand1-stage1-detail.txt` beside this file; two of its window pictures:
`savehand1-stage1-pics/`. What followed: decision N-297 and stage 2
(`savehand1-stage2-message.txt`).

---

**Save in hand, stage 1** · `savehand1` · `5219e373`

Tests only. I traced 88 toolbar entries, 15 shortcut keys, sketch A, 10 relation buttons, 17 visit tools and all field variants. Shared dispatch paths use representative states. **262 states × 3 starts** produced 777 reopened files. The inventory and proposal are in `detail.txt`.

```
Class       Rows Return Escape Both Neither Gaps Warned
Visit         49      0      7   42       0    0      0
Form          51      0     23   27       1    3      0
Panel         21      0      4   17       0    1      0
Field         21     17      0    1       3    4      0
Draw          50      7      5   36       2   31     24
Pick          56      0     11   45       0   39      0
Drag           3      0      0    0       3    3      0
Submitted      7      0      5    1       1    4      0
Toolbar        4      2      0    2       0    0      0
Total        262     26     55  171      10   85     24
```

Return and Escape are exclusive. Gaps include six refused writes. Discarded picks can leave window and file agreeing.

**Hidden Metal checks**

- “Saved … Fillet 1 failed…” closed Edges, dropping the 8 mm replacement. Disk retained the split pick.
- “Saved …” kept Sphere radius 25 in panel and file without Return. Focused Cmd-S left Fillet at 2 on disk. Toolbar Save wrote 25 and reported a failed fillet.
- “Saved …” closed Linear Pattern, clearing spacing 65 and its selection. Disk was unchanged.

“Saved …” leaves sketch picks and rejected Hole coordinates visible but unwritten. Seven builds landed after Save, including “Created Hole 1” absent from disk. Drags keep “Move 5, 0, 0 mm” or similar without writing. ‘"-" is not a number’ blocks direct Save but toolbar blur silently restores the old value. Standalone Save says “Saved … Path added…” while Save queued behind Return reverses that order.

Law A changes 202 rows, newly finishing 49 edits. Law B changes 195, preserving drafts. I recommend B with persistent warnings because reflex Save could otherwise fillet every edge.

Recovery can retain completed chain segments and live body positions, but excludes unentered text, picks and sketch previews.

Offline release builds passed. New tests passed 3/3, then 40/40 including 26 visit tests and 14 helper checks. Earlier compile, fixture and empty-record failures were resolved. No full crate, demos, volumes, crash or repair reversal. Clean tree, all five windows quit, no jobs left running.