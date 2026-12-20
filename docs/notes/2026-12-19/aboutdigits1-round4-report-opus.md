# aboutdigits1 round 4: the Opus engineer's hand-back

Handed back on 2026-12-19 (the work ran from 23:08 on 18 Dec to 02:40 on 19 Dec); saved here at once, because the hand-back is the only copy. Kept as it came.

---

## aboutdigits1, round 4: hand-back (Opus engineer, worktree `.worktrees/new/trialB`, branch `aboutdigits1`)

I did items 1 and 4 and the changelog. Items 2 and 3 are **stopped by their go-on rule**: each table shows the check refusing documents whose figures are right today. Neither check is wired in, and only my private copy ever held them. The tree matched the brief at the start (`12d24a41`, clean).

**At a glance**
- Item 1 (law H (c)): repaired. The unit test and 12 hidden-window replays show the same bar whether the click comes before or after the failure.
- Item 4 (closure asked of the triangles the display keeps): repaired. `flat_3K500100T0.05` builds again with its volume and area within their step. The reviewer's weld probes still fail.
- Item 2 (law S1): STOPPED. It refuses 209 approximate builds that are right today, all for rounding.
- Item 3 (law D (f)): STOPPED. It refuses 3 documents that are right today on both routes (6 builds).

Times come from `date` (PST). The work ran from 23:08 on 18 Dec to 02:40 on 19 Dec.

---

### Item 2: law S1, measured first. STOPPED.

**How it was measured.** The check sat in a private copy (`git archive` of `12d24a41`, its own target), behind an environment flag in `mesh_engine.rs` just before `check_volume`. The function was `shell::r4_table`. A scanner (an ignored test in the copy's model crate) built every Shell item on both routes and wrote 700 rows. The documents:
- the 3 documents of finding 1, plus `flat_3K4000T0.49` and `flat_3K500100T0.05`
- the engineer's 188 (`range.list`)
- the reviewer's 48 (`limits`)
- every tracked `.solid`: 1,345 files scanned, 59 with a Shell, 109 Shell items

The six differences are:
- shell lower bound minus stock lower bound, and
- stock upper bound minus shell upper bound,

taken over the triangles' vertices, compared exactly with no tolerance. A positive value means the Shell falls short of the bound; a negative value means it lies beyond it.

At each bound the table also records the faces that touch it: flat kept, flat opened, edge kept, edge opened.

On this route the exception ("an opened face that is not flat") never applies: `finish::outer_face` opens only flat outer faces.

Table: `/private/tmp/claude-501/s/283008210176/scratchpad/opus/aboutdigits1-r4/round4_outside.tsv`

| Set | Evaluations | Built approximate | S1 refuses an approximate build | Exact | Refused today |
|---|---:|---:|---:|---:|---:|
| Finding 1 + the two named docs | 10 | 8 | 8 | 0 | 2 |
| Engineer's 188 | 376 | 310 | **190** | 63 | 3 |
| Reviewer's 48 | 96 | 40 | **19** | 13 | 43 |
| Tracked parts with a Shell | 218 | 3 | 0 | 109 | 106 |

**The three documents are refused** (both routes):
- `box_2K5000000T0.057`: +0.057 short on X and Z, and −0.057 beyond on both Y ends.
- `box_3K5000000T0.057`: the same pattern, with +X also beyond.
- `box_3K5000000T0.05`: +0.04999999702 short on +Z.

**But 209 approximate builds that are right today are refused too.** The reviewer found all their figures within one step. Every one is refused because some vertex lies beyond the stock's bound by rounding:
- `slotK1T0.05` (forced route): −3.55e-15 on +Y
- `box_3K30000T99999.99999`: −6.4e-10
- `Copies-3-100-0.05`: −2.75e-8 (the largest)

Some right Shells also fall short by rounding, for example `Box-2-1-0.06` at +8.9e-16.

The wrong Shells miss by about 0.05 at 1.2e8 mm; the right ones by up to 2.7e-8. Separating them needs a tolerance, which is a new number. So I stopped.

---

### Item 3: law D (f), table first. STOPPED.

The doubt is `display_mesh(m).shown_volume(0.).error` of the stock plus the same of the Shell. "With spread" adds twice the finish spread; the spread was 0 on every row, so it changes nothing.

Table: `/private/tmp/claude-501/s/283008210176/scratchpad/opus/aboutdigits1-r4/round4_cavity.tsv`

**`flat_3K4000T0.49` is refused** on both routes: difference 0.0625 mm³ against a doubt of 8635.94 mm³.

**These are refused as well, and their figures are right today** (both routes each):

| Document | Stock less Shell (mm³) | Doubt (mm³) | What it writes today |
|---|---:|---:|---|
| `RangeLocalCone-1-1-5` (engineer's 188) | 391.996 | 487.46 | a full readout, within one step by the reviewer |
| `RangeLocalCone-1-0.01-0.05` (engineer's 188) | 0.000459 | 0.00217 | sizes only, "volume unavailable"; the reviewer checked the sizes right |
| `LocalCone-1-1K0.01T0.05` (reviewer's 48) | 0.000459 | 0.00217 | sizes only; the reviewer checked the sizes right |

`box_2K1T5` (forced route) is refused today and would stay refused, with a different sentence.

The same cone at 0.01 is refused however the two doubts are combined: the Shell's doubt alone, 0.00217, is more than the cavity. Going on would need a ruling that a Shell whose volume is already withheld, or `LocalCone-1-1-5`, may be refused. So I stopped. The refusal sentence was not changed.

---

### Item 1: law H (c). Repaired.

**Commits:** `cf2272a5`, then `568c0184`.

**The change.** All of it is in `app/src/replies.rs`. `refresh_selected_hole_count` became `refresh_selected_receipt` and is now called once, inside `publish_notices`. While the bar still begins "Selected X", it makes the receipt again through `gesture_status`, which stays the one place the failed-selection record is made. It does so when either:
- the row's failure has arrived and the receipt does not hold it, or
- the failure's words have changed since (see below).

It then recomposes the health and the stock name.

**Why the second condition.** The first commit fixed the replay in the unit test, but the real window still differed. There the display's failure arrives first as "Checking the input to Chamfer 1. Press Use Pick…", and the history's words replace it. A click after both reads the history's words.

**The test.** `refresh::tests::bar_answers::a_click_before_the_failure_names_the_measured_stock`. It covers 2 and 3 failures at 483, 760 and 1320 points, with a fresh app per order:
- It starts with no history and a drawn revision, then selects Chamfer 1: "Selected Chamfer 1".
- An interim failure arrives, then the history.
- The bar must equal the bar of a click made after the history, contain "Loft 1", and Properties must read 5760.

The existing `several_failed_rows_name_the_measured_stock` was refactored onto shared helpers and is unchanged in what it asserts.

**Take-outs** (private copy, own target, each restored afterwards):
- Whole failure clause out (`let failure = false`): exit 101, 0 passed, 1 failed, 0 ignored. Panic at `bar_answers.rs:442:5`: `483 2 before: ("Selected Chamfer 1. Chamfer 1 and Fillet 1 failed. Showing Hole 1", "…about 5760 mm3") after: ("Selected Chamfer 1. Properties measures Loft 1. The triangle model could not verify the 100 mm chamfer. Chamfer 1 and Fillet 1 failed. Showing Hole 1", …)`
- Words clause out: exit 101, 0 passed, 1 failed. Panic at the same line: `before: ("Selected Chamfer 1. Properties measures Loft 1. The input is being checked. Press Use Pick, … Showing Hole 1", …)` against the same "after".

**Window replays** (hidden, on the head). For each of `Between` and `TwoBetween` at 483, 760 and 1320 points I ran two orders:
- the plain "Chamfer 1" row pressed before it failed (the bar read "Selected Chamfer 1" just after the press);
- the row pressed after both failed marks and the end of the check.

All 12 ended the same: "Selected Chamfer 1. Properties measures Loft 1. The triangle model could not verify the 100 mm chamfer. Chamfer 1 and Fillet 1 failed. Showing Hole 1", with Properties "about 20 x 24 x 12 mm, about 5760 mm3".

---

### Item 4: closure asked of the triangles the display keeps. Repaired.

**Commit:** `248076bc`.

**The change.** In `crates/engine/src/shell/closure.rs`, a triangle whose corners meet at one position is now skipped instead of refusing the Shell. That is the display's own rule. The weld's "distinct" pairs come from the kept triangles only. With no triangle kept, the Shell is still refused.

**Effect on the table:** closure changes on `flat_3K500100T0.05` only (2 dropped triangles, both routes) and on no other row of the 700.

**Tests:**
- `shell::seams::closure_is_asked_of_the_kept_triangles`, at 5 scales. The reviewer's probes still fail, with and without collapsed triangles added: missing triangle, gapped T, reversed face, fin, open third sheet, duplicate. A closed skin and a T with collapsed triangles stay closed.
- `mass_properties::about::walls::a_right_shell_with_collapsed_triangles_is_built`: the document built on both routes, with volume and area within their written step of the hand figures 15606240563988 mm³ and 624249626360279.99 mm².

**Hidden window** of `flat_3K500100T0.05`, Shell 1 selected: "about 10002000 x 12002400 x 6001200 mm, about 15600000000000 mm3" and "about 624200000000000 mm2, centre (-1200000, 6000000, 0) (approximate)".

**Take-out** (put back `return false`):
- Engine test: exit 101, 0 passed, 1 failed. Panic at `seams.rs:215:5`: `closed with collapsed triangles at 0.01: closed false / T with collapsed triangles at 0.01: closed false …` (all 5 scales).
- App test: exit 101, 0 passed, 1 failed. Panic at `walls.rs:406:5`: `forced false: The shell walls do not close. Change the thickness or choose another opening.` and the same for `forced true`.

---

### Changelog (`3e965f1f`)

- The bar sentence now says it names the measured body "whether you select it before or after its failure arrives".
- A new "Still open on `main` too" list, with the reviewer's figures:
  - the three-section Loft Shells: "about 3516006.3 mm2" where 3418059 is right, and a volume 1.8 to 8.6 last digits out (`shellmesh1`);
  - **because I stopped**, the 100 km Box whose sides move;
  - **because I stopped**, the no-cavity Shell that reads the stock's 368640000000000 mm³.

---

### Runs on the final head `568c0184`

Both four-thread limits were exported for every cargo command.

| Command | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| `cargo test --release --offline -p solid-engine --no-fail-fast` | 0 | 475 | 0 | 0 | 399 |
| `cargo test … -p solid -- mass_properties:: measurement:: finish:: features:: patterns:: refresh:: health:: parts:: fields:: selection:: bar_answers::` | 0 | 550 | 0 | 1 | 9584 |
| The source guards (`tests::seam::` … `tests::demo_lines::`) | 0 | 39 | 0 | 0 | 42 |
| `tools/gate/volumes.sh`: 39 bodies, "all as recorded" | 0 | — | — | — | 85 |
| `tools/gate/demos.sh` v0.21, v0.4, v0.16, v0.23, v0.26, v0.28: "demos: 6 passed, 0 did not" | 0 | 6 | 0 | — | 170 |

The measurement scans were private and ran on `12d24a41`:

| Scan | Exit | Evaluations | Seconds |
|---|---:|---:|---:|
| Named documents | 0 | 10 | 1 |
| Reviewer's 48 | 0 | 96 | 119 |
| Engineer's 188 | 0 | 376 | 1105 |
| Tracked parts | 0 | 218 | 44 |

**Windows.** I started 16 hidden private windows, with their own `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`: pids 96438, 97518, 97939, 259, 647, 754, 884, 974, 1102, 1202, 1355, 1462, 1570, 1652, 1781 and 53887. Each answered `quit` with `{"ok":1}` and was confirmed gone with pgrep. The demo gate's windows were its own. Nothing of mine is running.

**Not run:**
- the app's whole crate, the model's whole crate, the other demos, and anything on the head merged with `main`;
- any code for items 2 and 3, since they were stopped;
- the reviewer's raw-mesh probe binary itself (its probes are ported into `seams.rs`);
- the centre of `flat_3K500100T0.05` against a hand figure;
- the Mesh-route window of item 1, beyond what the replays above cover.

The tree's `AGENTS.md` is older than `main`'s; I did not merge `main`.

### End state

```
git log --oneline 12d24a41..HEAD
568c0184 Make the selection's receipt again when its failure's words change after the click
3e965f1f Changelog: a click before the failure; the Shell faults still open on main too
248076bc Ask a Shell's closure of the triangles the display keeps
cf2272a5 Name the measured stock when a selected row's failure arrives after the click
```

`git status --short` is empty, and so is `git diff --check 12d24a41 HEAD`. Nothing under `vendor/` changed.

Everything is in `/private/tmp/claude-501/s/283008210176/scratchpad/opus/aboutdigits1-r4/`:
- `round4_outside.tsv`, `round4_cavity.tsv`, and the per-set tables `t-named.tsv`, `t-range.tsv`, `t-limits.tsv`, `t-tracked.tsv`
- the scan logs `scan-*.err`
- the run logs `run-*.log`
- the take-out logs `takeout1.log`, `takeout1b.log`, `takeout4e.log`, `takeout4a.log`
- the window scripts and logs, in `win/`
- the private copy with the instrumentation, `copy/`. Its sources now match HEAD except `crates/engine/src/shell/seams.rs`, `app/src/mass_properties/about/walls.rs` and `CHANGELOG.md`, which are still at `248076bc`.

The tool refused a `report.md`, so this message is the only copy of the report.
