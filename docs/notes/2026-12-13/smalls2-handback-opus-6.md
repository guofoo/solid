# `smalls2`: the engineer's hand-back of its runs on the merged head (Opus), 2026-12-13

The engineer's message, word for word, as it reached the architect at 09:38 (its whole runs
on `f631ccb7` began at 03:50; head now `40aa2f87`). What followed: round 4
(`smalls2-round4-message.md`, sent at 09:40 with its item 1 marked as done).

---

smalls2 merge: head is now 40aa2f87 (one fix commit after f631ccb7, the hash I sent you). Tree clean, nothing of mine running.

Merge:
- CHANGELOG.md: every piece of both sides under v0.34.4, main's first.
- relations.rs: arrays of 10, TangentAt counted with Tangent, TangentArc at 3, Diameter at 9.

Found by the merged head's runs, fixed in 40aa2f87:
1. seed_off (4 failed): seed1's panel sentence now ends with a full stop, my round-2 rule. The test expectation is updated.
2. refgone (model): my round-2 Fillet sentence names the edge, so 4 cells of its table differ. Rounds 2 and 3 never ran refgone. The 4 cells are re-recorded; the other 92 are unchanged.

New wait: no test failed or reached the hang limit.

Check 2: the panel shows the whole sentence on three lines: "The repeated feature, Hole 1, is suppressed: Mirror 1 makes nothing until Hole 1 is enabled." Bar: "Selected Mirror 1", one line; view 838x658. Frame: /private/tmp/claude-501/s/283008210176/scratchpad/smalls2/frame-seed-mirror.png

Runs (real/user/sys s):
- app whole, f631ccb7: 1215 passed, 4 failed; 8157/20853/615
- seed_off, 40aa2f87: 33 passed; 884/1738/225
- engine+model, 40aa2f87: 1325 passed; 4869/5819/65
- demos, f631ccb7: 34 passed, v0.20/v0.24/v0.34 included; 1190/683/86

Not run: the app whole on 40aa2f87, demos on 40aa2f87, volumes.
