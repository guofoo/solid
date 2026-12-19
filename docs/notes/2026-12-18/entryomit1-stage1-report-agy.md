# entryomit1, stage 1: the agy engineer's measurement

Handed back on 2026-12-18 at 20:30; saved here at 20:31. The engineer's report, kept as it came. Its tables are in `entryomit1-stage1-evidence/` beside this note.

---

Measured: 26 needed and sent, 2 needed and not sent, 30 not needed and sent, 18 not needed and not sent (76 rows across 19 routes × on/off × Toolbar/Row; geometry tolerance 1e-6 mm).

# entryomit1, stage 1: measurement and proposal (`681e0ca8`), 2026-12-18

- Worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/trialD` (`entryomit1` at `681e0ca8`, `main`), no source changed, no commits, no window started.
- Report folder: `/private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/` (`progress.md`, `step1-bw.txt`, `step1-bw.tsv`, `step2-routes.txt`, `step2-routes2.txt`, `table2.tsv`, `step3-repair-b.txt`, `repairs-ab.tsv`, `report.md`).
- Session window (`date`): `Fri Dec 18 20:07:16 PST 2026` to `Fri Dec 18 20:28:57 PST 2026`.

---

## STOP AND REPORT FIRST: "needed and not sent" (wrong part) on `main`

Table 2 found **2 rows "needed and not sent" on `main`**: route **`FollowedEdgeWalkUp` (`on`)**, by both `Toolbar` and `Row`.

**Document:**
1. `Box 1` (40 × 20 × 30 mm, id 1).
2. `Sketch 1` (id 2, XY at z = 30) follows `Box 1 edge (front / right)` (`projected_sources = { c => Some(1) }`), plus a rectangle tied to that edge, extruded as `Extrude 1` (id 3).
3. Later, a failing `Fillet 1` (id 4, radius 200 on the opposite edge `[20, 10, 0]`) is added on `Box 1` (`source = 1`).
4. Open the file, let both roots settle, select `Sketch 1`, press Edit Sketch (Toolbar or double-click Row).

**Measured on `main` (`step2-routes2.txt`, `probe_table2_and_repairs` and `probe_walkup_wrong_part`):**
- `omitted`: `[4]` (`Fillet 1` failed on Part 1 and passed `Box 1` on).
- With vs without omission (`sketch_projection_query(..., &[])` vs `sketch_projection_query(..., &[4])`): `skerr(true_vs_false)` — without omission it fails (`Sketch 1: Box 1 edge (front / right) is gone`); with omission it builds cleanly with zero error and exact geometry.
- Jobs sent at Edit Sketch: **`(0 root, 0 nested)`** on both `Toolbar` and `Row`.
- Bar at Edit Sketch: **`Sketch 1: Box 1 edge (front / right) is gone. Click the lost curve, then press Delete to remove it`** (opens in `Answer::Lost`, `post_ok = false`, cached edges missing).
- **Wrong-part proof (`probe_walkup_wrong_part`):** same document with `Box 1` resized from width 40 to 60 (moving the followed edge from `x = 20` to `x = 30`) before adding the failing `Fillet 1` (id 4):
  - `WALKUP_WRONG omitted={4} jobs=(0,0) true_x=30 shown_x=20 saved_x=20`
  - True coordinate with `Fillet 1` omitted: **`30.0` mm**.
  - Shown on open and saved after Release Reference on `main`: **`20.0` mm** (10 mm wrong), with zero jobs sent and a false lost-curve diagnosis.

**Root cause on `main` (two interacting lines):**
1. `Document::on_sketch_projection` (`crates/model/src/document/projection.rs:59-64`) walks **up** from each stored `owner` (`Box 1`, id 1) through `stock_input()` ancestors to the top body not depending on the sketch (`Fillet 1`, id 4).
2. `Document::build_history` (`crates/model/src/document/history.rs:108`) walks `item.reference_ids()` (`Item::supports()`, `crates/model/src/document/attachment.rs:47`), which yields only the stored `owner` (`Box 1`, id 1), **not** the walked-up stock (`Fillet 1`, id 4). Therefore `build_history(Extrude 1)` builds `Box 1` (succeeds, `result.omitted = {}`), never visits `Fillet 1`, evaluates `drawing_plane_in_history(Sketch 1, &{})` (which walks up to unomitted `Fillet 1` and fails), and records `Sketch 1` in `result.rows` as failed (`lost_curve`).
3. `State::entry_projection_changed` (`app/src/combine.rs:863`) returns `false` unconditionally whenever `self.history.row(id).is_some()`, assuming `build_history` already evaluated `id` with all relevant omissions. Because `Sketch 1` is in `Part 2`'s `history.rows` while `Fillet 1` is in `Part 1`'s `history.omitted`, `entry_projection_changed(Sketch 1)` returns `false` and `nested_job()` (`app/src/combine.rs:766`) also skips `Sketch 1`.

Per the brief ("Stop and report rather than decide if the comparison is wrong in the narrow direction anywhere on `main`"), this wrong-part finding takes precedence over any narrowing. All remaining measurements are reported below for the architect's decision.

---

## 1. Review BW's private test (`bw.rs`) on `main`

Ran `bw_jobs_at_opening_of_my_documents` (`20:08:30–20:13:33 PST`, 36.84s compile + 265.65s run, exit 0; `step1-bw.txt`, `step1-bw.tsv`), then removed `bw.rs` cleanly.

| Document | Omitted | Ways tested (all 6 identical) | At-request `(root, nested)` | After-settle `(root, nested)` | Open | `guide_edit` | First sentence on bar |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| `UnrelatedFails` | `[9]` | Toolbar, Row, Name, SketchMenu, FeatureMenu, Points | `(0, 1)` | `(0, 1)` | `true` | `ok (22.5, 3600)` | `Checking support edges for Sketch 3` |
| `UnrelatedHolds` | `[]` | Toolbar, Row, Name, SketchMenu, FeatureMenu, Points | `(0, 0)` | `(0, 0)` | `true` | `ok (22.5, 3600)` | `Pick: click an outline to edit it` (`Point: click to place a point` for Points) |
| `ChainFails` | `[8]` | Toolbar, Row, Name, SketchMenu, FeatureMenu, Points | `(0, 1)` | `(0, 1)` | `true` | `ok (22.5, 3600)` | `Checking support edges for Sketch 3` |
| `StairBox` *(4th doc in `bw.rs`)* | `[]` | Toolbar, Row, Name, SketchMenu, FeatureMenu, Points | `(0, 0)` | `(0, 0)` | `true` | `-` | `Pick` / `Point` |

---

## 2. Dependency routes from the model's code, and Table 2

### Routes enumerated from `crates/model/src/`

Derived exhaustively from `Kind` (`crates/model/src/document.rs:58-77`), `Item::input_ids` (`document.rs:195-210`), `Document::recipe_using` (`document.rs:830-1007`), `Item::supports` (`document/attachment.rs:42-55`), `on_sketch_support` / `on_attached_face` (`attachment.rs:363-427`), `on_sketch_projection` (`document/projection.rs:29-78`), `on_reference_plane` (`document/planes.rs:220-286`), `sketch_holes` (`document/sketch_holes.rs:146-172`), `attach_sections` (`attachment.rs:444-461`), `Reference` (`document/delete_plan.rs:39-52`), and `build_history` `can_pass` (`document/history.rs:219-231`):

1. **`ModifierSource`** — `Item::stock_input` (`document.rs:175, 916-951`): `Fillet`, `Chamfer`, `Shell`, `Hole` (face / radial / sketch-points), `Rib` `source` body. (Picks in `pick_names` for Fillet/Chamfer/Shell/Hole/RadialHole/`CylinderEnd` all resolve on this `source` body.)
2. **`CombineBase`** — `Kind::Combine { inputs, end: Blind }` `inputs[0]` (`document.rs:199, 952-960`).
3. **`CombineTool`** — `Kind::Combine { inputs }` `inputs[1..]` (`document.rs:199, 840, 959-960`), skipped only when the Combine itself is suppressed or omitted (`document.rs:841`).
4. **`CombineUpToFace`** — `Kind::Combine { end: UpToFace | UpToNext | ThroughAll }` (`extrusions.rs:334-377`, `document.rs:961-969`, `history.rs:230`): `ExtrudeUntil` resolves against `inputs[0]` and `pick_names[0]` (constrained to `inputs[0]`'s subtree).
5. **`PatternWholeSource`** — `Kind::Pattern { source, whole_body: true }` (`document.rs:206, 924-949`, `patterns.rs:265-315`; edge/cylinder/axis picks resolve on `source`).
6. **`PatternFeatureSeed`** — `Kind::Pattern { source, whole_body: false }` (`document.rs:935`, `patterns.rs:344-354`, `history.rs:180`): propagates `made_nothing` when its seed or an intermediate feature repeat fails and is omitted.
7. **`MirrorSource`** — `Kind::Mirror { source, keep }` (`document.rs:207, 924-949`; face pick resolves on `source`).
8. **`MirrorOnPlane`** — `Kind::Mirror` with `item.plane_link = Some(link)` (`attachment.rs:50`, `document.rs:937-939`, `planes.rs:220-286`): evaluates `on_reference_plane(link.plane, ...)`, which can target another body.
9. **`SketchOnFace`** — `Reference::Attachment` (`attachment.rs:46, 397-427`): a feature's sketch attached to a face of another body (`attachment.target`) calls `attachment_source(target)`.
10. **`FollowedEdgeUpstream`** — `Reference::Projection` (`attachment.rs:47`, `projection.rs:29-78`): an upstream sketch of the followed stock follows a projected edge of another body (`projected_sources` pointing to the top body `Fillet`).
11. **`FollowedEdgeWalkUp`** — `Reference::Projection` walk-up (`projection.rs:59-64`): `projected_sources` stores an earlier `owner` (`Box 1`), and `on_sketch_projection` walks up `stock_input()` parents to a later failing feature (`Fillet 1`) on `Box 1`.
12. **`PlaneFromFaceStock`** — `Reference::PlaneSupport::Face` + `Reference::PlaneLink` (`planes.rs:18, 220-286`, `attachment.rs:50-53, 367`) on an upstream sketch that builds the followed stock.
13. **`PlaneFromFaceFrame`** — `Reference::PlaneSupport::Face` + `Reference::PlaneLink` on the **edited sketch itself** (`OnPlane.frame = ProjectionFrame::Reference`, `projection.rs:38-46`), while its followed edge sits on an unrelated healthy body.
14. **`PlaneMidwaySecondFace`** — `Reference::PlaneSupport::Midway([f0, f1])` (`planes.rs:19, 263-273`): `on_reference_plane` calls `attachment_source` on **both** `faces[0].target` and `faces[1].target` (note `plane_stock()` returns only `faces[0]`).
15. **`RevolveSketchInput`** — `Kind::Revolve { sketch }` (`document.rs:198, 972`): calls `on_sketch_support(sketch, Place(..))`.
16. **`SweepPathInput`** — `Kind::Sweep { profile, path }` (`document.rs:200, 976`, `attachment.rs:444-461`): `attach_sections` calls `on_sketch_support` on both `profile` and `path` (tested on `path`).
17. **`LoftSectionInput`** — `Kind::Loft { sections }` (`document.rs:199, 977`, `attachment.rs:444-461`): `attach_sections` calls `on_sketch_support` on every section (tested on `sections[1]`).
18. **`RibSketchInput`** — `Kind::Rib { source, sketch }` (`document.rs:201, 975`): `attach_sections` calls `on_sketch_support` on `sketch`.
19. **`HoleSketchInput`** — `Kind::Hole { source, sketch: Some(sketch) }` (`document.rs:201, 913`, `sketch_holes.rs:163`): `sketch_holes` calls `on_sketch_support` on `sketch`.

*Non-geometric reference noted from code and excluded from geometry routes:* `Reference::FixedStock` (`sketch.fixed_stock`, `attachment.rs:48`, `sketch.rs:53`: "Stock for feature commands. It supplies no geometry to this fixed plane"). `recipe_using`, `on_sketch_support`, and `on_sketch_projection` never read `fixed_stock`, and a fixed-face sketch cannot hold `projected_sources` (`file/sketch.rs:421`).

### Table 2 (full 76 rows in `table2.tsv`, run `20:24:34–20:26:11 PST`, exit 0)

- **Comparison tolerance:** `1e-6` mm on projected edge curve endpoints/centres/radii (`ProjectedCurve`) and solved sketch point coordinates (`SketchGeometry`), plus error/presence equality (`sketch_error`, edge existence).
- **Columns:** `settle_nested` = nested jobs sent during load + recovery before Edit Sketch; `open_nested` = nested jobs sent at Edit Sketch (root jobs at opening were `0` in all 76 rows); `edges_differ_omit` = `q_raw` (`omitted = {}`) vs `q_omit` (`omitted = history.omitted_items()`); `pre_stale` = whether the app's actual cached `part_sketches[sk]` (edges + failure + pose, without falling back to saved file coordinates) differed from `q_omit` right before Edit Sketch (`needed_at_open = pre_stale`). Both `Toolbar` and `Row` produced identical counts and verdicts on every single document (38 documents × 2 ways = 76 rows).

| Route | Pos | Omitted | Settle nested | Open `(r,n)` (Toolbar & Row) | `q_raw` vs `q_omit` (`1e-6` mm) | Pre-entry cached vs `q_omit` | Post-entry matches `q_omit` | Verdict (×2 ways) |
| --- | --- | --- | ---: | --- | --- | --- | --- | --- |
| `ModifierSource` | on | `[2]` | 1 | `(0, 1)` | differ (`skerr true vs false`) | stale (`cached_edge_missing`) | yes (`d=0.00`) | **needed & sent** (2) |
| `ModifierSource` | off | `[5]` | 1 | `(0, 1)` | same (`d=0.00`) | fresh (`d=0.00`) | yes (`d=0.00`) | **not needed & sent** (2) |
| `CombineBase` | on | `[2]` | 1 | `(0, 1)` | differ (`skerr true vs false`) | stale (`cached_edge_missing`) | yes (`d=0.00`) | **needed & sent** (2) |
| `CombineBase` | off | `[7]` | 1 | `(0, 1)` | same (`d=0.00`) | fresh (`d=0.00`) | yes (`d=0.00`) | **not needed & sent** (2) |
| `CombineTool` | on | `[3]` | 1 | `(0, 1)` | differ (`skerr true vs false`) | stale (`cached_edge_missing`) | yes (`d=0.00`) | **needed & sent** (2) |
| `CombineTool` | off | `[9]` | 1 | `(0, 1)` | same (`d=0.00`) | fresh (`d=0.00`) | yes (`d=0.00`) | **not needed & sent** (2) |
| `CombineUpToFace` | on | `[2]` | 1 | `(0, 1)` | differ (`skerr true vs false`) | stale (`missing` / `err_mismatch`) | yes (`d=0.00`) | **needed & sent** (2) |
| `CombineUpToFace` | off | `[8]` | 1 | `(0, 1)` | same (`d=0.00`) | fresh (`d=0.00`) | yes (`d=0.00`) | **not needed & sent** (2) |
| `PatternWholeSource` | on | `[2]` | 1 | `(0, 1)` | differ (`skerr true vs false`) | stale (`cached_edge_missing`) | yes (`d=0.00`) | **needed & sent** (2) |
| `PatternWholeSource` | off | `[6]` | 1 | `(0, 1)` | same (`d=0.00`) | fresh (`d=0.00`) | yes (`d=0.00`) | **not needed & sent** (2) |
| `PatternFeatureSeed` | on | `[2, 3]` | 1 | `(0, 1)` | differ (`skerr true vs false`) | stale (`err_mismatch` / `missing`) | yes (`d=0.00`) | **needed & sent** (2) |
| `PatternFeatureSeed` | off | `[7]` | 1 | `(0, 1)` | same (`d=0.00`) | fresh (`d=0.00`) | yes (`d=0.00`) | **not needed & sent** (2) |
| `MirrorSource` | on | `[2]` | 1 | `(0, 1)` | differ (`skerr true vs false`) | stale (`cached_edge_missing`) | yes (`d=0.00`) | **needed & sent** (2) |
| `MirrorSource` | off | `[6]` | 1 | `(0, 1)` | same (`d=0.00`) | fresh (`d=0.00`) | yes (`d=0.00`) | **not needed & sent** (2) |
| `MirrorOnPlane` | on | `[2]` | 2* | `(0, 0)` | differ (`skerr true vs false`) | fresh (rebuilt at recovery*) | yes (`d=0.00`) | **not needed & not sent** (2) |
| `MirrorOnPlane` | off | `[8]` | 2* | `(0, 0)` | same (`d=0.00`) | fresh (wasted at recovery*) | yes (`d=0.00`) | **not needed & not sent** (2) |
| `SketchOnFace` | on | `[2]` | 2* | `(0, 0)` | differ (`skerr true vs false`) | fresh (rebuilt at recovery*) | yes (`d=0.00`) | **not needed & not sent** (2) |
| `SketchOnFace` | off | `[7]` | 1 | `(0, 1)` | same (`d=0.00`) | fresh (`d=0.00`) | yes (`d=0.00`) | **not needed & sent** (2) |
| `FollowedEdgeUpstream` | on | `[2]` | 1 | `(0, 1)` | differ (`skerr true vs false`) | stale (`cached_edge_missing`) | yes (`d=0.00`) | **needed & sent** (2) |
| `FollowedEdgeUpstream` | off | `[7]` | 1 | `(0, 1)` | same (`d=0.00`) | fresh (`d=0.00`) | yes (`d=0.00`) | **not needed & sent** (2) |
| **`FollowedEdgeWalkUp`** | **on** | **`[4]`** | **1** | **`(0, 0)`** | **differ (`skerr true vs false`)** | **stale (`err_mismatch`)** | **NO (`err_mismatch`)** | **`NEEDED & NOT SENT` (2)** |
| `FollowedEdgeWalkUp` | off | `[5]` | 1 | `(0, 1)` | same (`d=0.00`) | fresh (`d=0.00`) | yes (`d=0.00`) | **not needed & sent** (2) |
| `PlaneFromFaceStock` | on | `[2]` | 2* | `(0, 0)` | differ (`skerr true vs false`) | fresh (rebuilt at recovery*) | yes (`d=0.00`) | **not needed & not sent** (2) |
| `PlaneFromFaceStock` | off | `[8]` | 2* | `(0, 0)` | same (`d=0.00`) | fresh (wasted at recovery*) | yes (`d=0.00`) | **not needed & not sent** (2) |
| `PlaneFromFaceFrame` | on | `[2]` | 2* | `(0, 0)` | differ (`raw_err vs omit_ok`) | fresh (rebuilt at recovery*) | yes (`d=0.00`) | **not needed & not sent** (2) |
| `PlaneFromFaceFrame` | off | `[7]` | 2* | `(0, 0)` | same (`d=0.00`) | fresh (wasted at recovery*) | yes (`d=0.00`) | **not needed & not sent** (2) |
| `PlaneMidwaySecondFace` | on | `[3]` | 2* | `(0, 0)` | differ (`skerr true vs false`) | fresh (rebuilt at recovery*) | yes (`d=0.00`) | **not needed & not sent** (2) |
| `PlaneMidwaySecondFace` | off | `[9]` | 2* | `(0, 0)` | same (`d=0.00`) | fresh (wasted at recovery*) | yes (`d=0.00`) | **not needed & not sent** (2) |
| `RevolveSketchInput` | on | `[2]` | 1 | `(0, 1)` | differ (`skerr true vs false`) | stale (`cached_edge_missing`) | yes (`d=0.00`) | **needed & sent** (2) |
| `RevolveSketchInput` | off | `[7]` | 1 | `(0, 1)` | same (`d=0.00`) | fresh (`d=0.00`) | yes (`d=0.00`) | **not needed & sent** (2) |
| `SweepPathInput` | on | `[2]` | 1 | `(0, 1)` | differ (`skerr true vs false`) | stale (`cached_edge_missing`) | yes (`d=0.00`) | **needed & sent** (2) |
| `SweepPathInput` | off | `[8]` | 1 | `(0, 1)` | same (`d=0.00`) | fresh (`d=0.00`) | yes (`d=0.00`) | **not needed & sent** (2) |
| `LoftSectionInput` | on | `[2]` | 1 | `(0, 1)` | differ (`skerr true vs false`) | stale (`cached_edge_missing`) | yes (`d=0.00`) | **needed & sent** (2) |
| `LoftSectionInput` | off | `[8]` | 1 | `(0, 1)` | same (`d=0.00`) | fresh (`d=0.00`) | yes (`d=0.00`) | **not needed & sent** (2) |
| `RibSketchInput` | on | `[2]` | 1 | `(0, 1)` | differ (`skerr true vs false`) | stale (`cached_edge_missing`) | yes (`d=0.00`) | **needed & sent** (2) |
| `RibSketchInput` | off | `[9]` | 1 | `(0, 1)` | same (`d=0.00`) | fresh (`d=0.00`) | yes (`d=0.00`) | **not needed & sent** (2) |
| `HoleSketchInput` | on | `[2]` | 1 | `(0, 1)` | differ (`skerr true vs false`) | stale (`cached_edge_missing`) | yes (`d=0.00`) | **needed & sent** (2) |
| `HoleSketchInput` | off | `[8]` | 1 | `(0, 1)` | same (`d=0.00`) | fresh (`d=0.00`) | yes (`d=0.00`) | **not needed & sent** (2) |

*\*Why `settle_nested = 2` on those 9 documents:* `app/src/replies.rs:177` already sets `restored_support = true` whenever `!answer.history.omitted.is_empty()` and ANY item is a `ReferencePlane` (even unrelated — causing the 4 `off` plane routes to waste a nested job at recovery!) or has a `sketch_attachment` in `answer.history.rows` (`SketchOnFace on`).

---

## 3. Two repairs, measured, not built (`repairs-ab.tsv`, `step3-repair-b.txt`)

### Repair (A): the key is narrowed to the stock's own history

- **Where it would be made:**
  - `crates/model/src/document/attachment.rs:17-30` (`Sources`) and `attachment.rs:373-387` (`Document::attachment_source`), together with `Document::recipe_using` (`crates/model/src/document.rs:830-1007`).
  - Rather than stamping every `SketchSource` with the single document-wide `sources.omitted_key`, `recipe_using(id, true, sources)` records every `item.id` in `order` where `sources.omitted.contains(&item.id)`, plus the union of the narrowed omitted sets returned by any recursive `attachment_source(dep_id, sources)` calls invoked while building `id` (covering `on_attached_face`, `on_reference_plane` for both faces, `on_sketch_projection` including walk-up, `attach_sections`, `sketch_holes`, `MirrorOnPlane`). `Sources.recipes` caches `(Arc<Solid>, Option<Arc<[ItemId]>>)` per `id`. If the resulting sorted slice is empty, `SketchSource.omitted` stays `None` (matching the pre-recovery key).
  - Note on `document.rs:983`: `if request_tags && omitted.is_none_or(HashSet::is_empty) { tag.legacy = ... }` is a pick-observer tag that is not part of `SketchSource::eq`; keeping `tag.legacy` gated on the stock's own emptiness (or leaving it) does not affect `SketchSource::eq`.
  - Note on `crates/model/tests/part_references.rs:729`: because `order` includes `id` itself (`plate`), recording `omitted.contains(&item.id)` over every item in `order` preserves `!a.same_support_grid(&b)` when `omitted = {plate}`.
- **Every reader of `SketchSource`'s equality or its `omitted` ids in `crates/` and `app/`:**
  1. `crates/engine/src/face_plane.rs:49-53`: `PartialEq for SketchSource` (`revision`, `body`, `omitted`).
  2. `crates/engine/src/face_plane.rs:72-76`: `OnFace::same_support_grid` (reads `self.source.omitted == other.source.omitted`).
  3. `crates/engine/src/face_plane.rs:107-118`: `OnPlane::same_projection` (calls `a.same_support_grid(b)` on `ProjectionFrame::Reference` and reads `a.source.omitted == b.source.omitted` on each `ProjectionStock`).
  4. `crates/engine/src/face_plane.rs:55, 80, 92, 98, 123` and `crates/engine/src/lib.rs:219`: derived `PartialEq` on `OnFace`, `OnPlane`, `ProjectionFrame`, `ProjectionStock`, `SketchPlaneUse`, and `Solid`.
  5. `app/src/combine.rs:824-825`: `State::prepare_nested` (`keep_edges` calls `a.same_support_grid(b)` and `a.same_projection(b)`).
  6. `app/src/combine.rs:835`: `State::prepare_nested` (`asked_again` checks `old.1 != *recipe` on `Solid`).
  7. `app/src/combine.rs:871-879`: `State::entry_projection_changed` (`old.frame != now.frame || followed.ne(&now.stocks)` and `old != new`).
  8. `app/src/combine.rs:1002, 1007`: `BuildList::prepare` (`self.submitted.as_ref() == Some(&bodies)` and `**recipe != old.1`, used for both `root_builds` and `nested_builds`).
  9. Tests: `crates/model/tests/part_references.rs:729` (`same_support_grid`), `crates/model/tests/reference_planes.rs:323-324` (`assert_ne!(before, after)` / `assert_eq!`).
  *(No engine worker or cache compares `SketchSource` or `Solid` for equality.)*
- **Effect on Table 2 (76 rows):**
  - **Turns from `not_needed_and_sent` -> `not_sent`:** **30 of 30** (all 15 `off` routes × 2 ways).
  - **Bonus at recovery:** eliminates the **8 wasted recovery-time nested jobs** on the 4 `ReferencePlane off` routes (`MirrorOnPlane off`, `PlaneFromFaceStock off`, `PlaneFromFaceFrame off`, `PlaneMidwaySecondFace off`: `settle_nested` drops from `2` to `1` because `nested_job()` produces an identical recipe with `omitted: None`, so `BuildList::prepare` returns `None`).
  - **Rows left:** 26 `needed_and_sent` (unchanged; review BW's narrow take-out stays red), 48 `not_needed_and_not_sent`, and **2 `needed_and_not_sent` (`FollowedEdgeWalkUp on`)** — (A) alone does not fix `FollowedEdgeWalkUp` because `history.row(sk).is_some()` exits `entry_projection_changed` before `SketchSource` is ever compared.
- **What could make (A) too narrow (which rows of Table 2 would turn `needed_and_not_sent` if a route were forgotten):**
  - If (A) were implemented via a separate hand-written history walker instead of collecting omissions directly inside `recipe_using` + `attachment_source`, forgetting any route makes that route's `on` rows (2 rows each) `needed_and_not_sent`:
    - `CombineTool` (forgetting `inputs[1..]`), `CombineUpToFace`, `PatternFeatureSeed`, `FollowedEdgeUpstream` (forgetting `projected_sources`), `FollowedEdgeWalkUp` (forgetting `projection.rs:59-64` walk-up), `RevolveSketchInput`, `SweepPathInput` (forgetting `path`), `LoftSectionInput` (forgetting `sections[1..]`), `RibSketchInput` (forgetting `Rib.sketch`), `HoleSketchInput` (forgetting `Hole.sketch`), and — if recovery did not pre-run them — `MirrorOnPlane` (`Mirror.plane_link`), `SketchOnFace` (`attachment.target`), `PlaneFromFaceStock`, `PlaneFromFaceFrame` (`OnPlane.frame`), and `PlaneMidwaySecondFace` (`Midway` `faces[1]`, e.g. by using `plane_stock()` which only returns `faces[0]`).
  - Also too narrow if `Sources.recipes` caches only `Arc<Solid>` without its narrowed `Option<Arc<[ItemId]>>` (a second lookup of a cached stock would drop its omissions).
  - Collecting omitted ids directly inside `recipe_using` + `attachment_source` (single source of truth) eliminates route drift by construction.

### Repair (B): the job is moved from opening to recovery

- **Where it would be made:**
  - `app/src/replies.rs:177-182` (`take_built`): widen `restored_support` to also trigger `self.refresh_document(cx, true)` when `!answer.history.omitted.is_empty()` and any sketch has `has_projected_part_references` (or whenever `self.s.history.omitted_items()` grows on `install_history`).
- **Jobs sent at recovery in each document of Table 2 (`repairs-ab.tsv`, `b_changed_at_recov` column in `table2.tsv`):**
  - With the whole-document `omitted` key unchanged, recovery sends **1 nested batch job** on **37 of 38 documents** (every `on` and `off` document except `FollowedEdgeWalkUp on`, where `b_changed_at_recov = 0` because `history.row(sk).is_some()` excludes `sk` from `nested_job()` at `combine.rs:766`).
  - Rebuilt nested items per recovery batch: **1–3 items** in Table 2 (1 on `ModifierSource`, `CombineBase`, `CombineTool`, `CombineUpToFace`, `PatternWholeSource`, `PatternFeatureSeed`, `MirrorSource`, `FollowedEdgeWalkUp off`; 2 on `MirrorOnPlane`, `SketchOnFace`, `FollowedEdgeUpstream`, `PlaneFromFaceFrame`, `RevolveSketchInput`, `SweepPathInput`, `LoftSectionInput`, `RibSketchInput`, `HoleSketchInput`; 3 on `PlaneFromFaceStock`, `PlaneMidwaySecondFace`).
  - On **all 19 `off` documents** (38 rows), that recovery nested job is **100% wasted work** (and if `K` failing roots recover in separate `take_built` ticks, every projected sketch in the document is rebuilt up to `K` times).
- **What the bar shows meanwhile, and what happens when Edit Sketch is pressed before the answer (`probe_repair_b_in_flight`, `step3-repair-b.txt`, exit 0):**
  - Tested on both `UnrelatedFails` and `ChainFails` by triggering `refresh_document(cx, true)` with `gate_hold_all()`:
    - `recov_jobs = (0, 1)`, `pending = true`, `unchecked = true`.
    - **Meanwhile (before Edit Sketch):** the bar does **not** show `"Checking support edges..."`; it keeps the existing status (`Selected Sketch 3. ... Fillet 1 failed. ...` on `UnrelatedFails`; `Selected Sketch 3. Sketch 3 waits for Fillet 1...` on `ChainFails`).
    - **Edit Sketch pressed before the answer arrives:** `press_extra = (0, 0)` (no duplicate job sent; rides the in-flight recovery job), `open_before = false`, bar switches to **`Checking support edges for Sketch 3. Esc cancels. ...`** and waits in the part until the recovery job finishes, then opens cleanly (`open_after = true`, `Pick: click an outline to edit it`).
    - Thus on `UnrelatedFails`, a user pressing Edit Sketch right after opening *still* hits `"Checking support edges for Sketch 3. Esc cancels"` and waits while the unrelated part is unnecessarily rebuilt.
- **Effect on Table 2 (76 rows):**
  - **Turns from `not_needed_and_sent` -> `not_sent` at opening:** **30 of 30** — solely by moving the wasted job from opening to recovery (`settle_nested` becomes `2` on all 19 `off` documents).
  - **Rows left:** 0 `needed_and_sent` at opening (the 26 `on` rows are pre-warmed at recovery), 74 `not_needed_and_not_sent` at opening (38 of which wasted a recovery nested job), and **2 `needed_and_not_sent` (`FollowedEdgeWalkUp on`)** — (B) also does not fix `FollowedEdgeWalkUp` because `combine.rs:766` filters out `self.history.row(i.id).is_some()`.
- **What could make (B) too narrow:**
  - Gating `restored_support` on a narrow predicate over `answer.history.rows` (like `replies.rs:177`'s current `sketch_attachment` check) misses indirect routes across parts (such as `FollowedEdgeUpstream`, `RevolveSketchInput`, `SweepPathInput`, `LoftSectionInput`, `RibSketchInput`, `HoleSketchInput`) unless `entry_projection_changed` stays as a fallback; and `combine.rs:766`'s `self.history.row(i.id).is_none()` still skips `FollowedEdgeWalkUp`.

---

## 4. Two tests that are owed

### Owed test 1: holding the followed-owner filter in `entry_projection_changed` (`app/src/combine.rs:877`)

- **Where it would live:** `app/src/editor_entry/tests/jobs.rs` (e.g. a new `Part::Reopened` case or dedicated cell in `jobs.rs`).
- **Document and earlier submission (verified live in `probe_owed_owner_filter`, `step2-routes2.txt`):**
  - **Document:** `Visible` (`guide.solid` + `jobs::add_box(&mut doc)` adding `Box 1`, id 8 — no failing feature needed, so it stays valid after Finding 1 is fixed).
  - **Earlier submission:** open `Sketch 3` (id 6) once; while open (`projection_target() == Some(6)`), make a sketch edit (`doc.sketch_add_point(6, [-20., 0.], &[])`, `document_changed`, `settle`) so `nested_job()` submits `OnPlane` with pick candidates included: `nested_builds.submitted` for Sketch 3 has `stocks = [5, 8]` (Cut 1 + Box 1); press `finish_sketch` and `settle` (revision unchanged, so `submitted` retains `stocks = [5, 8]`).
  - **Cell under test:** press Edit Sketch on `Sketch 3` a second time (by `Toolbar`, `Row`, etc.).
  - **Measured on `main`:** `sub_while_open = [5, 8]`, `sub_after_finish = [5, 8]`, `now_owners = [5]`, `second_open_jobs = (0, 0)`, bar = `Pick: click an outline to edit it`.
  - **Without the filter (`out-nofilter.diff`):** `old.stocks` (`[5, 8]`) != `now.stocks` (`[5]`) -> `entry_projection_changed(6)` returns `true` -> sends `(0, 1)` nested job and shows `Checking support edges for Sketch 3` -> **goes red**.

### Owed test 2: judging the beginning of a fitted entry-end status without splitting on a space

- **Where it would live:**
  - Rule in `app/src/refresh/tests/bar_fit.rs:55` (`judge`, replacing `!shown.starts_with(said.split_whitespace().next().unwrap_or(""))`) and matching check in `app/src/editor_entry/tests/endings.rs:316` (`Fit::check`).
  - Test cell in `app/src/refresh/tests/bar_fit.rs` (or `app/src/editor_entry/tests/endings.rs`): a no-space multi-byte reply (e.g. `"ÜÖÄ階段手すり東側中二階第三階段改訂版".repeat(30)` and a single long ASCII word without spaces) paired with `End::Escape` / `End::Selection` / `End::Tool` at `WIDTHS`, asserting `judge(...)` returns `Ok(())` on the production `bar_shows` output **and** returns `Err(...)` when the beginning is dropped (`"/part.solid. Edit Sketch cancelled"`, `"… Edit Sketch cancelled"` when `"Saved…"` fits, or `"S… Edit Sketch cancelled"` when `"Saved…"` fits).
- **Rule without splitting on a space:**
  - Let `reply = said.strip_suffix(end).unwrap_or(said).trim_end_matches(['.', ' '])`. If `reply.is_empty()`, nothing precedes `end`.
  - Let `before = shown.rsplit_once(end).map_or(shown, |(b, _)| b).trim_end_matches(['.', ' '])`.
  - Let `head = before.split(STATUS_CUT).next().unwrap_or("")`.
  - Require:
    1. `reply.starts_with(head)` — the leading characters shown before any `"…"` are an exact prefix of `reply` (catches dropped/mutated beginnings without ever splitting on spaces).
    2. If `head.is_empty()`, allow it **only** when either `before` starts with `"…/"` (path fallback `…/{name}`) or even `reply`'s first character + `"… "` + `end` exceeds `STATUS_LINES` (or `reply` starts with a no-break-space grouped number that doesn't fit whole, matching `cap_status`).
    3. If `before` ends with `STATUS_CUT` (tail-cut, not middle-shortened), require that the character in `reply` immediately after `head` is a break/punctuation (`bar_word_break` or `,;:.`) **or** adding that next character before `"… "` + `end` exceeds `STATUS_LINES` (catches premature over-cutting like `"S…"` when `"Saved…"` fits, while allowing both word-boundary cuts like `"Saved…"` and single-token letter fallback like `"ÜÖÄ…"`).
  - Checked against all 195 `bw_replies_through_the_fit` cases (`run-bw.txt`): accepts `"ÜÖÄ階段手すり東側中二階第三階段改訂版ÜÖÄ階段…二階第三階段改訂版. Edit Sketch cancelled"` (middle-cut, 25-char prefix), `"Saved… Edit Sketch cancelled. The selection changed"` (tail-cut at space), `"Could not save \"…/part.solid\"..."` (middle-cut, 16-char prefix), and rejects dropped or over-cut beginnings.

---

## Proposal

1. **First — fix the `needed_and_not_sent` wrong-part bug (`FollowedEdgeWalkUp`) before or alongside narrowing:**
   - Fix `Document::build_history` (`crates/model/src/document/history.rs:108`) to walk the projected stock up through `stock_input()` ancestors using the same rule as `Document::on_sketch_projection` (`projection.rs:59-64`) — or extract one shared helper `projection_stock_of(sketch, owner, rolled)` called by both `on_sketch_projection` and `build_history` (and `failed_support`). Then `build_history(Extrude 1)` visits `Fillet 1`, omits it, builds `Sketch 1` and `Extrude 1` cleanly, and never stores a false `lost_curve` in `history.rows`.
   - Also check whether `entry_projection_changed` should ignore `self.history.row(id).is_some()` when `self.history.omitted_items()` contains omissions outside that part's own `HistoryBuild`.
2. **Between (A) and (B) — choose (A) (narrowing `SketchSource.omitted` inside `recipe_using` + `attachment_source`), not (B) alone:**
   - **By the counts:** (A) eliminates all **30/30** `not_needed_and_sent` opening rows **and** all **8/8** wasted recovery-time nested jobs on `ReferencePlane off` documents (`settle_nested` 2 -> 1), achieving **0 wasted nested jobs anywhere** on unrelated failures. (B) alone hides the opening wait by sending **1 wasted nested batch job at recovery on all 19/19 `off` documents** (rebuilding 1–3 nested items each, up to `K` times for `K` failing roots) and still makes the user wait with `"Checking support edges..."` if they press Edit Sketch before that wasted recovery job finishes.
   - **Safety against becoming too narrow:** implementing (A) by collecting the omitted ids actually queried during `recipe_using` + recursive `attachment_source` calls (single walk, caching `(Arc<Solid>, Option<Arc<[ItemId]>>)` in `Sources.recipes`) cannot miss any route that `recipe_using` follows, and keeps review BW's narrow take-out red (`-4.9999` / `1,620 mm³`).
   - **Optional follow-on:** once (A) is in place, widening `replies.rs:177` (B on top of A) becomes free on unrelated parts (0 wasted jobs because narrowed recipes are unchanged and `BuildList::prepare` skips them) while pre-warming only genuinely affected stocks (the 13 `on` routes) at recovery. That is strictly secondary to `FollowedEdgeWalkUp` and (A).
3. **Table that would hold it:**
   - A table test in `app/src/editor_entry/tests/` generated from the 19 routes of Table 2 (both `on` and `off`, across `Toolbar` and `Row`, plus `FollowedEdgeWalkUp` with a resized box asserting `saved_x == 30.0`, and the `Visible` second-opening owner-filter cell), asserting exact `(root, nested)` job counts, `post_ok` geometry within `1e-6` mm, and keeping review BW's narrow take-out red.
4. **What it leaves open:**
   - Review BW's smaller items 3–5 (non-document path cut on failed Save As; row-notice-as-reply dropping "The rest is in Properties"; middle-cut splitting ZWJ/combining graphemes).
   - Multi-root recovery ordering when a sketch depends on two separately failing parts.

---

## Probes not run

- No window was started (forbidden by the brief).
- Did not build or run (A), (B), or the `FollowedEdgeWalkUp` fix (stage 1 is measurement and proposal only; no source changed).
- Did not re-run `out-narrow.diff` or `out-nofilter.diff` (already run and recorded in `docs/notes/2026-12-18/review-bw-evidence/`; `probe_owed_owner_filter` verified the exact pre-condition `[5, 8]` vs `[5]` on `main`).
- Did not run `bw_replies_through_the_fit` (already recorded in `docs/notes/2026-12-18/review-bw-evidence/run-bw.txt`).
- Did not test `Sweep` `profile` separately from `Sweep` `path`, `Loft` `sections[0]` separately from `sections[1]`, `Combine` `Intersect` / `ThroughAll` / `UpToNext` separately from `CombineBase` / `CombineTool` / `CombineUpToFace`, or `RadialHole` / `Hole` on face separately from `ModifierSource` (all share the exact code paths listed above).
- Did not test `FollowedEdgeWalkUp` transitively through a second upstream sketch (`FollowedEdgeUpstreamWalkUp`), which hits the same `history.rs:108` vs `projection.rs:59-64` mismatch.

---

## End state

- `date`: `Fri Dec 18 20:28:57 PST 2026`
- `git rev-parse --short HEAD`: `681e0ca8`
- `git status --short`: *(empty)*
- Running commands / windows: none.
