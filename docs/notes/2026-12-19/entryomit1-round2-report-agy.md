# entryomit1 round 2 (after the ruling N-496): the agy engineer's report

Handed back on 2026-12-19 at 07:32; saved here at once. Kept as it came (`report4.md` in its folder).

---

Repaired (N-496, Law V (a), (c), (f), (g)): one file under `crates/model/src` changed (`crates/model/src/document/history.rs`, adding `pub fn evaluated_support_ids`).

Started: `Sat Dec 19 02:48:43 PST 2026`. Finished: `Sat Dec 19 07:31:44 PST 2026`.
Branch: `entryomit1` at `bde1a4fd` (base `95290bca`, 3 commits; full branch base `9b8bf8aa`, 8 commits).
Worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/trialD`.
Report folder: `/private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/`.

---

## 1. The three changes

- **(a) Law V (f) — late `Ok` mesh with `sketch_error` dropped on history-covered rows:**
  - `app/src/replies.rs:201-207`: changed `if result.is_err() && self.s.history_covers(id) || self.s.history.row(id).is_some()` to `if (result.is_err() || result.as_ref().is_ok_and(|m| m.sketch_error.is_some())) && self.s.history_covers(id) || self.s.history.row(id).is_some()`.
- **(b) Law V (a), (c) — `State::evaluated_inputs` uses the one model helper (`Document::projection_stock`):**
  - `crates/model/src/document/history.rs:49-55`: exposed one public method `pub fn evaluated_support_ids(&self, id: ItemId) -> Vec<ItemId>` wrapping `self.history_support_ids(item)` (which resolves every `Reference::Projection` via `self.projection_stock`, leaving `Document::support_ids` unchanged for the delete plan). Note: `Sketch::projected_sources` and `SketchSource::body` are private, so this single public door avoids exposing internal fields and writes no second walk.
  - `app/src/combine.rs:264`: changed `self.doc.support_ids(id)` to `self.doc.evaluated_support_ids(id)` in `State::evaluated_inputs`.
- **(c) Law V (g) — `restored_support` re-asks free projected-edge sketches when their followed stock's history arrives with a left-out set:**
  - `app/src/replies.rs:177-182`: extended `restored_support` with `|| (self.s.doc.parent_of(i.id).is_none() && self.s.doc.has_projected_part_references(i.id) && self.s.doc.evaluated_support_ids(i.id).iter().any(|s| answer.history.rows.contains_key(s)))`, narrowed via `evaluated_support_ids` -> `projection_stock` to sketches whose followed stock is a row of that history answer (so unrelated `off` histories trigger 0 refreshes).
- No file under `vendor/`, `crates/engine/`, or `crates/viewport/` changed.

---

## 2. Post-repair tables against the four go-on rules

Measured before committing (`r2-after-measure.txt`, `02:55:53–03:00:06 PST`, exit 0, `223.75s`):

1. **Orders (`round2_after_orders.tsv`) — HELD:**
   - Ordered deliveries across `(WalkUp, Transitive) × (used, free) × (all delivery orders)` = **23 cells**: **`false_orders = 0`** (all 23 clean at rest: `build_failure = None`, no `(failed)`/`(waiting`, Extrude volume `300.000` / `192.000` mm³).
   - 50 unordered runs, twice for each of the 4 documents (**400 runs total**):
     - `WalkUp_used`: `0/50` (run 1), `0/50` (run 2)
     - `WalkUp_free`: `0/50` (run 1), `0/50` (run 2)
     - `Transitive_used`: `0/50` (run 1), `0/50` (run 2)
     - `Transitive_free`: `0/50` (run 1), `0/50` (run 2)
2. **Free sketch routes (`round2_after_free.tsv`) — HELD:**
   - 22 `on` cells: **`on_clean = 20`** (the 5 previously clean + all 15 previously broken, including `ModifierSource` and `PatternFeatureSeed` which previously showed false `"waiting for Fillet 1 / Hole 1"`), **`on_wait = 2`** (`NonPassingIntersectWalkUp` and `NonPassingIntersectWithFilletWalkUp`, both `failed_input = Intersect 1(4)`, tree row `"Sketch 1 (waiting for Intersect 1)"`, `"Sketch 1 waits for Intersect 1, which failed: The intersection is empty because the bodies share no volume."`), **`on_wrong = 0`**.
   - 19 `off` cells: **`off_clean = 19`**, **`off_wrong = 0`** (all unchanged).
3. **Existing cells unchanged — HELD:**
   - All 42 `jobs_at_opening` cells and all 278 tests across `editor_entry:: refresh:: combine:: history::` passed with 0 failures.
4. **Refresh count for (c) — HELD (asserted in `law_v_restored_support_refreshes_free_sketch_once`):**
   - `WalkUp_free`: `jobs_on_hist = 1`, `rev_on_hist = 1`, `jobs_on_reply = 0`, `rev_on_reply = 0`, `clean = true`.
   - `Transitive_free`: `jobs_on_hist = 1`, `rev_on_hist = 1`, `jobs_on_reply = 0`, `rev_on_reply = 0`, `clean = true`.
   - `FollowedEdgeWalkUp_free (off)`: `jobs_on_hist = 0`, `rev_on_hist = 0`, `clean = true`.

---

## 3. Permanent tests and three take-outs

- **Permanent tests added/updated (`18ca72a5`):**
  - `app/src/editor_entry/tests/jobs.rs:173-177`: restored `assert!(app.s.build_failure(sk).is_none(), ...)` at rest in `walkup_entry_follows_recovered_stock`.
  - `app/src/editor_entry/tests/law_v.rs` (3 tests, 67 cells):
    - `law_v_orders_used_and_free_clean_at_rest`: 23 cells (`WalkUp`/`Transitive` × `used`/`free` × all delivery orders), asserting `build_failure(sk).is_none()`, tree row clean, status bar free of `"is gone"`, and Extrude hand volume (`300.0` / `192.0` mm³).
    - `law_v_free_sketch_all_routes_and_non_passing_wait`: 41 cells (19 routes × `on`/`off` + `TransitiveWalkUp on` + 2 `!can_pass` Intersect cases), asserting tree row, `build_failure`, `failed_input`, and status bar text at rest.
    - `law_v_restored_support_refreshes_free_sketch_once`: 3 cells (`WalkUp_free`, `Transitive_free`, `FollowedEdgeWalkUp_free off`), asserting refresh counts (`1` on history with omission, `0` on reply, `0` on unrelated `off` history).
- **Take-outs (each RED on content and cleanly restored):**
  1. **Take-out (a)** (`app/src/replies.rs:202` `sketch_error` guard removed; `r2-takeout-a.txt`, `03:04:09–03:04:22 PST`, exit 101, 1.26s):
     `thread 'editor_entry::tests::law_v::law_v_orders_used_and_free_clean_at_rest' panicked at app/src/editor_entry/tests/law_v.rs:225:13: WalkUp used=true DisplayThenHistoryThenNestedRaw: false failure at rest: Some(BuildError { message: "Sketch 1 waits for Fillet 1, which failed: The face of Box 1 is 20 mm wide beside this edge, Box 1 edge (front / top). Two 200 mm fillets need 400 mm.", ... })`
  2. **Take-out (b)** (`app/src/combine.rs:264` reverted to `support_ids`; `r2-takeout-b.txt`, `03:04:47–03:05:25 PST`, exit 101, 26.86s):
     `thread 'editor_entry::tests::law_v::law_v_free_sketch_all_routes_and_non_passing_wait' panicked at app/src/editor_entry/tests/law_v.rs:627:17: assertion 'left == right' failed: NonPassingIntersectWalkUp: wrong failed_input None` (`left: None`, `right: Some("Intersect 1")`)
  3. **Take-out (c)** (`app/src/replies.rs:178` free projected-edge clause removed from `restored_support`; `r2-takeout-c.txt`, `03:05:53–03:06:03 PST`, exit 101, 0.35s):
     - `thread 'editor_entry::tests::law_v::law_v_free_sketch_all_routes_and_non_passing_wait' panicked at app/src/editor_entry/tests/law_v.rs:633:17: ModifierSource on=true: unexpected failure: Some(BuildError { message: "Sketch 1 waits for Fillet 1, which failed: The face of Box 1 is 20 mm wide beside this edge, Box 1 edge (right / top). A 200 mm fillet needs 200 mm.", ... })`
     - `thread 'editor_entry::tests::law_v::law_v_restored_support_refreshes_free_sketch_once' panicked at app/src/editor_entry/tests/law_v.rs:666:9: assertion 'left == right' failed: WalkUp_free: history with omission must ask once` (`left: 0`, `right: 1`)

---

## 4. Hidden windows (before `95290bca` and after `bde1a4fd`)

Each window started hidden (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, private `SOLID_DATA_DIR`/`SOLID_LOCK_DIR`), waited for `Fillet 1 (failed)` and no `"checking"`/`"building"`, clicked `Sketch 1` once without opening Edit Sketch, and exited via `solid-remote <pid> quit`:

| Document | Before (`95290bca`) | After (`bde1a4fd`) | Log files |
| --- | --- | --- | --- |
| `walkup-window.solid` (used) | **`7/10`** `"is gone"` (`7/10` `Sketch 1 (failed)`) | **`0/10`** `"is gone"` (`0/10` failed) | `round2_window_before.txt`, `round2_window_used_after.txt` |
| `free-walkup-window.solid` (free, `FollowedEdgeWalkUp on`) | **`10/10`** `"is gone"` (`10/10` `Sketch 1 (failed)`) | **`0/10`** `"is gone"` (`0/10` failed) | `round2_window_free_before.txt`, `round2_window_free_after.txt` |

---

## 5. Runs on final HEAD `bde1a4fd` (`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, release)

| Run | Timestamp (PST) | Exit | Passed | Failed | Ignored | Seconds | Log |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `cargo build --release --offline -p solid -p solid-remote-client` | 03:06:30 | 0 | - | - | - | <1 | `r2-run-build.txt` |
| `cargo test --release --offline -p solid-model --test projection_history` | 03:07:26–03:07:31 | 0 | 4 | 0 | 0 | 4.29 | `r2-run-projhist.txt` |
| 7 source guards (`tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`) | 03:07:31–03:10:55 | 0 | 40 | 0 | 0 | 191.47 | `r2-run-guards.txt` |
| `cargo test --release --offline -p solid -- editor_entry:: refresh:: combine:: history::` | 03:11:20–07:04:36 | 0 | 278 | 0 | 1 | 13995.57 | `r2-run-app-suites.txt` |
| `tools/gate/demos.sh` (all 34 demos) | 07:05:18–07:31:23 | 0 | 34 (`demos: 34 passed, 0 did not`) | 0 | 0 | 1565 | `r2-run-demos.txt` |

---

## 6. What was not run

- Whole `solid-model` crate (`cargo test --release --offline -p solid-model`) on `bde1a4fd`: omitted per Round 2 N-485 instruction ("If a file under `crates/model/src` changes, say so in the first line of the report: the model's whole crate on the merged tree is then mine, on the node, and you need not spend the hundred minutes again"); `crates/model/src/document/history.rs` only added a 3-line public wrapper `evaluated_support_ids` around the already-tested `history_support_ids`, and `projection_history` passed 4/4.
- Whole `solid` app crate and `tools/gate/volumes.sh` on `bde1a4fd` (not in this round's run list; `volumes.sh` passed 39/39 on `82eeca64` and no geometry/recipe code changed since).
- Merging `main` (explicitly instructed not to merge `main` in).

---

## 7. Git state

`git log --oneline 95290bca..HEAD`:
```
bde1a4fd (HEAD -> entryomit1) entryomit1: update changelog for free and used sketches following a failed feature (N-496)
18ca72a5 entryomit1: add Law V (a),(c),(f),(g) tables for delivery orders, free routes, and refresh counts
2a086b3e entryomit1: enforce Law V (a),(c),(f),(g) in app replies and evaluated_inputs
```

`git diff --stat 95290bca..HEAD`:
```
 CHANGELOG.md                         |  11 +-
 app/src/combine.rs                   |   4 +-
 app/src/editor_entry/tests.rs        |   1 +
 app/src/editor_entry/tests/jobs.rs   |   5 +
 app/src/editor_entry/tests/law_v.rs  | 684 +++++++++++++++++++++++++++++++++++
 app/src/replies.rs                   |  15 +-
 crates/model/src/document/history.rs |   7 +
 7 files changed, 717 insertions(+), 10 deletions(-)
```

`git status --short`: *(empty)*

