# `points1`, round 4 (Codex, `gpt-6.3-astra`), 2026-12-12: `main` merged and resolved against `close2`; the join's note travels with the receipt (N-222)

The engineer's final message, word for word, as its run ended at 11:02 (its `report4.md`
holds the same words). Its session was resumed at 10:09 with
`points1-codex-followup-3.txt`. Head `1c34c2b1` (`cae3a7f8` the merge of `main` at
`fa64b7e3`, `f20e2ce6` the cells of the meeting with `close2`, `b5a1fca4` the receipt,
`1c34c2b1` the changelog). The fourth read is review AO's (Opus), on the trial merge
`592ef3dd` of `main` and this head; decision N-225.

---

**Ready for independent review on `points1` at `1c34c2b13e5e135fe89ae5d9a773007b924a50ce`.** All requested runs passed.

I merged `main` at `fa64b7e3` in `cae3a7f8`. `choose_sizes` passes `swing` and `holds` through and reads `Trial.freedom`. Closing directions and the length trade come first. `holds` checks the joined geometry and every accepted size, including the final relations. Unjoined chains take no extra trials. No solver counts or existing expectations changed.

- `joined_closes` covered click, Return and typed 12 mm, with and without a trade. All six reopened with corners unchanged to three decimals, joined length retained and angle omission reported. Only the trade omitted and reported Line 4’s 10 mm. Each extrusion matched 3,800 mm³.
- `joined_budget` counted the free start’s connected points. At 32, 64 drags allowed the trade. At 33, zero drags, length retained, “was not squared”.
- `joined_order` confirmed that joining an existing point ends Line and preserves curve insertion order even when the outline traverses backwards.

`finish_chain` returns a `DrawingReceipt`. Commands replacing its words include only that commit’s omissions. Both pending fields and the `App::status` append are gone. `refresh.rs` matches `main`.

Restoring the pending note failed 6/60 `no_old_note` cases on stale words for Rib, Sweep and Hole, with and without Undo. All 60 now pass, alongside 124 `joined_receipts_by_exit` and 15 `consecutive_notes` cases.

Hidden replays confirmed A’s angle omission, B’s join despite two refused sizes, C’s clean Rib receipt and the 3,800 mm³ trade.

App passed 1,085 in 1,055.68 s real, 5,287.55 user, 272.70 sys. Engine passed 459, model file tests 10, demos 34. Skipped 70 across `refresh::tests::{health_table,orders,meanings}`, four ignored app tests, full model suite and volume gate.
