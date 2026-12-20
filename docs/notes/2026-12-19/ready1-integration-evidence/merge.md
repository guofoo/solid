## Merges

The clean `ready1` checkout started at `991bbb95`, two documentation-only commits after `30dac0bd`. All three merges used `--no-ff` and stayed local.

| Branch | Tip | Merge |
|---|---|---|
| dimvalue1 | 3050d3aa | 29ee0398 |
| repeattoggle1 | f4bfa2f8 | a25b6ebd |
| copysay1 | c3310ae7 | 18ac259f |

Only `app/src/fields/tests.rs` conflicted. The first test types `19.98765432109`, expects `19.987654` in the field and checks the original value after JSON round-trip. The second clicks a curve of that length and expects `19.987654` both stored and shown. I kept both bodies and all assertions. The resolution from `git show --remerge-diff -U0` follows.

```diff
--- a/app/src/fields/tests.rs
+++ b/app/src/fields/tests.rs
@@ -116 +115,0 @@ mod dimensions_from_geometry {
-<<<<<<< a25b6ebd (Merge branch 'repeattoggle1' into ready1)
@@ -128 +127,2 @@ mod dimensions_from_geometry {
-=======
+    }
+
@@ -132 +132 @@ mod dimensions_from_geometry {
-    fn a_measure_loses_only_the_solvers_noise_and_the_edit_field_shows_every_stored_digit() {
+    fn a_clicked_curve_stores_and_shows_the_rounded_length() {
@@ -140 +139,0 @@ mod dimensions_from_geometry {
->>>>>>> c3310ae7 (Keep Hole copy notices and restore main's pick words and owner records (N-532))
```

The old name is in the N-069 file-and-test-name inventories. See `docs/notes/2026-12-19/copysay1-merge-evidence/pre-names.out` and `copysay1-merge-report-codex.md` lines 38–46. The earlier comparison flagged the rename to `…uses_six_places`. No executable guard references the literal name. Only the typed test's comment mentions the historical name. The old name, the six-place formatter test and the newly named clicked test remain at lines 119, 143 and 132.

## Shared files

I compared each branch's changes from its merge base with the corresponding merge against its first parent. Every file's added and removed lines matched in order except the resolved test file.

| File | What survived |
|---|---|
| `app/src/fields.rs` | `aboutdigits1` formats bounded measurements and adds stock to status. `dimvalue1` routes invalid and applied dimensions through the ask receipt. `copysay1` removes the obsolete copy-name claim from the tolerance comment. |
| `app/src/main.rs` | The narrower fields import remains alongside the new ask state, input filter and event checks. |
| `app/src/refresh.rs` | The ask receipt goes into earlier messages before selected stock is recorded. Both the wait prefix and stock refresh remain. |
| `app/src/replies.rs` | Independent blur handling uses the ask worker exit. Selection receipts still refresh on counts and failures. |
| `app/src/tests/sources.rs` | The existing locked loft-plane guard remains alongside the ask caller, tap reader, sender, finger-state and queue checks. |
| `crates/engine/src/names.rs` | `repeattoggle1` qualifies inserted originals and resolves saved marks against built faces. `copysay1` adds and initializes `NodeTag.instance_kinds`. |
| `crates/engine/tests/absent_original_instance.rs` | `copysay1` names the earlier Mirror and Pattern fixtures. The later `repeattoggle1` test is intact but its third `Repeat` initializer in the file lacks `name`. |
| `crates/model/src/document/patterns.rs` | `repeated_by` passes the label and kind. `set_whole_body` groups the change and pick rewrite for Undo. |
| `crates/engine/src/exact.rs` | The supported-length export remains alongside face-origin recording and merged originals passed to `Makers`. |
| `crates/engine/src/exact/recipe.rs` | The shared length check and Shell cavity validation remain. Both parallel drill cuts receive origins. |
| `crates/engine/src/finish.rs` | Blend bounds and uncertainty still feed measurement allowances. Miss notices now use the named entry's subject. |
| `crates/engine/src/lib.rs` | Both the `finish_spread` module and the `EntryName` and `Place` exports remain. |
| `crates/engine/src/mesh_engine.rs` | Finish allowances still propagate through lowering, cache keys and facets. The measurement test names its linear repeat. |
| `crates/engine/tests/finish.rs` | Open-shell wall and turned-block tests remain alongside the revised seed and copy expectations for cancellation and misses. |
| `CHANGELOG.md` | Dimension entry and limitations (+112), repeat insertion and toggles (+43/−3), and Hole notice wording (+20/−10) match their branches. The corrected Shell text from `30dac0bd` remains. No conflict markers. |

Two files listed against `aboutdigits1` already matched on both sides of `ba2b65b1`. The source guard came from `d4ac7a51` and the open-shell tests from `3762f0e6`.

## Test inventory

| Branch | Added | Changed | Present with matching bodies |
|---|---:|---:|---:|
| dimvalue1 | 79 literal + 21 generated | 4 | 104/104 |
| repeattoggle1 | 13 | 3 | 16/16 |
| copysay1 | 23 | 22 | 45/45 |

Across 78 changed Rust files the four parents contributed 588 distinct file/name pairs. All are present, plus the renamed test, for 589. The counts compare source, independent of compilation. I checked the 21 `cells!` rows and their generator. The two updated `save_with_work_in_hand` rows are `Field("bad-dimension")` and `Toolbar("bad-dimension")`. They remain in `cells.txt`.

