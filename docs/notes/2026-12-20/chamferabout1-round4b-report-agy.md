# chamferabout1, round 4 go-on report: model crate run, tracked parts, repo grep, and 472-cell translation count (decision N-604)

- **Started:** `Sun Dec 20 03:05:29 PST 2026`
- **Finished:** `Sun Dec 20 05:12:11 PST 2026`
- **Worktree / branch:** `/Users/edwardtan/git/solid-new/.worktrees/new/meshS` on `chamferabout1` at `b0753126` (changelog commit on top of `d86cb939`)
- **Comparison `main`:** `7fef1abd` (private archive [round3/main_archive/solid](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round3/main_archive/solid))
- **Report folder:** `/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round4b/`

---

## 1. The model's whole crate on `d86cb939`

Command (`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, alone on the machine):
`cargo test --release --offline -p solid-model --no-fail-fast`

- **Exit:** `0`
- **Result lines:** `102` (all binaries including doc-tests)
- **Passed:** `919`
- **Failed:** `0`
- **Ignored:** `4`
- **Time:** `real 6606.04s` (`user 6946.27s`, `sys 84.53s`), `Sun Dec 20 03:21:13 PST 2026` – `Sun Dec 20 05:11:19 PST 2026`
- **Log:** [run_model.log](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round4b/run_model.log)
- **Red tests:** none (`0`).

---

## 2. Tracked parts (`every_tracked_part_round_trips` list), `main` against `d86cb939`, from triangles

Exact list from `git ls-files -- '*.solid'` (`1,345` files, `1,032` unique contents): [tracked_parts.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round4b/tracked_parts.txt). Built on `MeshEngine::mesh_only()` in both `main` (`7fef1abd`) and `d86cb939`:
- Root-body probe ([probe_tracked.rs](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round4b/probe_tracked.rs)), run on both `Document::tagged_solid_of` and `Document::solid_of` (identical counts and results): [tracked_main.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round4b/tracked_main.tsv), [tracked_head.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round4b/tracked_head.tsv), [tracked_diff.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round4b/tracked_diff.tsv).
- Full feature-history probe (`Document::build_history`, catching every intermediate feature row even when a later `OnFace`/`HoleToNext` stops the root body on `mesh_only`): [probe_tracked_hist.rs](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round4b/probe_tracked_hist.rs), [hist_main.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round4b/hist_main.tsv), [hist_head.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round4b/hist_head.tsv), [hist_diff.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round4b/hist_diff.tsv).

### Totals across all 1,345 tracked parts (`main` vs `d86cb939`, identical status/closure/sentence on every row)

| Corpus view | Rows | Shown (open) | Refused | `no_body` | Rows with finish | Rows with off-origin finish | Rows differing to any `f64` digit | Non-off-origin diffs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Root bodies (`tagged_solid_of` & `solid_of`) | 1,370 | 491 (`0` open) | 400 | 479 | 323 | 18 | **1** | **0** |
| All feature-history rows (`build_history`) | 5,956 | — | — | — | — | — | **13** *(incl. the 1 root row above, across 5 files)* | **0** |

### Every differing line (to the last IEEE-754 `f64` digit)

All **1** differing root-body row and all **12** additional differing intermediate history rows belong to the same `pillow` / `rib` geometry (`#3 Fillet 1` on an off-origin `#2 Extrude 1` whose box does not reach the origin). Every difference is **1 ULP** (`±7.28e-12 mm²` or `+2.91e-11 mm³`); `status`, `closed`, and `sentence` are identical on every row. **No other kind differs.**

| File | Root / Item | Off-origin finish? | Changed field | `main` (`7fef1abd`) | `head` (`d86cb939`) | Delta |
| --- | --- | --- | --- | ---: | ---: | ---: |
| `docs/notes/2026-12-05/review-w-work/parts/rib.solid` *(root body)* | `#5` (`Rib 1`) | **Yes** (`#3 Fillet 1`) | `area` | `36602.247833707115` | `36602.24783370711` | `-7.275958e-12` |
| `tools/gate/parts/pillow.solid` *(history)* | `#15` / `#5` (`Rib 1`) | **Yes** (`#3 Fillet 1`) | `area` | `36602.247833707115` | `36602.24783370711` | `-7.275958e-12` |
| `tools/gate/parts/pillow.solid` *(history)* | `#15` / `#6` (`Mirror 1`) | **Yes** (`#3 Fillet 1`) | `vol` | `220944.1033184108` | `220944.10331841084` | `+2.910383e-11` |
| `tools/gate/parts/pillow.solid` *(history)* | `#15` / `#14` (`Cut 2`) | **Yes** (`#3 Fillet 1`) | `area` | `37094.83186083192` | `37094.831860831924` | `+7.275958e-12` |
| `tools/gate/parts/pillow-160-approx.solid` *(history, 3 rows)* | `#15` / `#5, #6, #14` | **Yes** (`#3 Fillet 1`) | `area, vol, area` | *(identical to `pillow.solid` above)* | *(identical)* | `±7.28e-12 / +2.91e-11` |
| `docs/notes/2026-12-02/by-hand-4/pillow.solid` *(history, 3 rows)* | `#15` / `#5, #6, #14` | **Yes** (`#3 Fillet 1`) | `area, vol, area` | *(identical to `pillow.solid` above)* | *(identical)* | `±7.28e-12 / +2.91e-11` |
| `docs/notes/2026-12-02/by-hand-4/pillow-160-approx.solid` *(history, 3 rows)* | `#15` / `#5, #6, #14` | **Yes** (`#3 Fillet 1`) | `area, vol, area` | *(identical to `pillow.solid` above)* | *(identical)* | `±7.28e-12 / +2.91e-11` |

---

## 3. Repository grep for moved raw figures (N-595)

Searched the entire repository (`app/`, `crates/`, `demos/`, `tools/gate/`, `samples/`, `docs/`) with `git grep -n -F` for the first six significant digits of every moved figure from item 2 (`36602.2`, `220944`, `37094.8`, plus `219359`) and from item 4 (`31583.7`, `31459.5`):

- `git grep -n -F '36602.2'` — **0 matches**
- `git grep -n -F '220944'` — **0 matches**
- `git grep -n -F '37094.8'` — **0 matches**
- `git grep -n -F '219359'` — **0 matches**
- `git grep -n -F '31583.7'` — **0 matches**
- `git grep -n -F '31459.5'` — **0 matches**

No raw figure anywhere in the repository or in any test needs to move.

---

## 4. All 472 cells of the three class tables built at `(0, 0, 0)`, `(1e5, 1e5, 1e5)`, and `(-3e4, 7e4, 1e3)`

Probe: [probe_moved_all.rs](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round4b/probe_moved_all.rs); full 472-row table: [moved_all_472.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round4b/moved_all_472.tsv); log: [moved_all_472.log](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round4b/moved_all_472.log).

### Counts by table and by cause

| Table | Total cells | Identical at all 3 places | Differ | Cause (i) origin span vs near corner | Cause (ii) world-coord cutter precision | Cause (iii) other | Wrong body shown (open / unchanged / outside step) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Chain table (`252`) | 252 | 240 | **12** | **12** | 0 | 0 | **0** |
| Round 3 tiny table (`140` = 70 × `{app, mesh_only}`) | 140 | 138 | **2** | 0 | **2** | 0 | **0** |
| Round 4 table (`80`) | 80 | 80 | **0** | 0 | 0 | 0 | **0** |
| **Total** | **472** | **458** | **14** | **12** | **2** | **0** | **0** |

### Every differing cell (14 / 472)

| Table | Cell | Cause | Answer at `(0, 0, 0)` | Answer at `(1e5, 1e5, 1e5)` & `(-3e4, 7e4, 1e3)` (both identical) | Either side shown wrong? |
| --- | --- | --- | --- | --- | --- |
| `chain252` | `slot_cutout_R4` Fillet `s=4`, picks `S1`, `A1`, `S2`, `A2`, `S1+S2`, `S1+A1` (**6 cells**) | **(i)** stock spans `[-30..30, 0..20, -15..15]` at origin (`shift=[0;3]`) vs shifted to `[0..60, 0..20, 0..30]` when moved | `err`: `The 4 mm fillet could not be closed as a solid body.` | `ok` (`closed=true`, `vol=31583.705180`, hand `31551.772781`, written `32000`, step `1000`, all members cut `d=1.577`) | **No** (closed, changed, within step) |
| `chain252` | `slot_cutout_R4` Fillet `s=5`, picks `S1`, `A1`, `S2`, `A2`, `S1+S2`, `S1+A1` (**6 cells**) | **(i)** same stock-frame difference | `err`: `The 5 mm fillet could not be closed as a solid body.` | `ok` (`closed=true`, `vol=31459.526468`, hand `31407.602009`, written `30000`, step `10000`, all members cut `d=1.971`) | **No** (closed, changed, within step) |
| `tiny140` | `prism_60deg_bend` Fillet `s=1e-7`, `[app]` & `[mesh_only]` (**2 cells**, 1 geometry × 2 routes) | **(ii)** `straight_tool` builds the `1.55e-8 mm` fillet arc in world coordinates before the shift and loses its last digits | `ok` (`closed=true`, `vol=20784.609691`, stock `20784.609691`, written `20784.610`, step `0.001`, pick `d=2.517e-8` vs hand `1.547e-8`) | `err`: `The 0.0000001 mm fillet did not change one of the selected edges.` | **No** (closed, changed, within step) |

---

## 5. Changelog commit (`git log --oneline d86cb939..HEAD`)

```text
b0753126 (HEAD -> chamferabout1) changelog: note finish Boolean frame, world cutter precision, and world-origin Properties allowance (N-604)
```

```text
 CHANGELOG.md | 18 ++++++++++++++++++
 1 file changed, 18 insertions(+)
```

Added three still-open items under `**Approximate Fillets and Chamfers must close as a solid body**` in `CHANGELOG.md`:
1. Cause (i): origin-straddling stock vs moved near-corner frame (`slot_cutout_R4` Fillet 4 mm example, 12 of 472 tested cells, none showing a wrong body; tracked as `oneframe1`).
2. Cause (ii): world-coordinate cutter construction before stock-frame shift (`prism_60deg_bend` 0.0000001 mm Fillet example, 2 of 472 tested cells).
3. Properties' finish allowance summed about the world's origin (`7999.99957 mm3` at the origin vs `8000 mm3` at `(100000, 100000, 100000)` on a 0.01 mm Fillet on a 20 mm box; tracked as `spreadplace1`).

### `git status --short`

```text
(empty)
```

---

## 6. Probes not run

- None of the asked probes were skipped. `solid-engine` whole crate, `tools/gate/volumes.sh`, app `finish::`, and the seven source guards were already run green on `d86cb939` in round 4 and no source or test file changed in this go-on (only `CHANGELOG.md`).
