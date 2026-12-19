# copysay1, round 5: the fresh Codex engineer's stop before edits, 2026-12-16 (18:07)

The engineer's last message, kept as it came (no commits; `copysay1` clean at `86f62933`).

---

# copysay1 round 5 — paused before edits

**The required test change crosses the brief’s app boundary.** I’m requesting permission to edit only `app/src/patterns/tests/copy_sequences.rs` under `app/`. Both production fixes can stay in the model.

Round 4 added the returned-file checks in `a6640786`. The 88,002-prefix walk is in that app test, registered at `app/src/patterns/tests.rs:1970`. It already generates renames after losses. Its ledger updates `book.saved` at loss and keeps it through renames. Three checks enforce that old value.

- At line 383, the walk expects the loss-time description even on the reopened pick.
- At lines 529–536, the disk check requires the entire reopened pick vector to match the in-memory one, including any stale description.
- At line 553, the simulated older Save and return must show the loss-time words.

A model-only test would leave these assertions in place. For a removed pattern followed by a stock rename, M(d) requires the new stock name in the bytes. M(c) then replays those bytes. The conflict is with the test’s expectation. I found no evidence of a conflict between the laws.

**Root cause of finding 2 from source inspection** — In `crates/model/src/document.rs`, `pick_description` resolves names from live rows and removed records each time. `remember_removed_names` sets the stored sentence when a row leaves. `rename` changes just the live item’s name. `Document::to_json` passes the picks to `file/names.rs`, where the writer quotes the stored description unchanged. After an older Save drops the repeat kind, `saved_pick` faithfully replays the stale sentence. For finding 1, the reader checks for exactly three fields before counting the ID.

**Status** — Clean `copysay1` at `86f629335a4090cda6855b28c618365d0462c872`. No repository edits or commits. I stopped at the scope check before running reproductions, tests, builds, take-outs, gates or windows. No process of mine is running.