**Both CR regressions are fixed on `shellwalls1` at `3155ae4f`.** All 30 lost chevron readings and all 37 previously refused draft recipes in CR’s range now build to hand. No previously right reading was lost. The mirrored block is fixed. A covered opening remains possible.

Start Sun Dec 20 00:54:11 PST 2026. End Sun Dec 20 04:42:34 PST 2026.

## Mitres

`r9_chev.tsv` compares `main` at `cb91d740`, the incoming `1d1879a0` and the repaired engine. I used tagged documents, 20° to 170° by tens, paired 40°/110° and 120°/60° notches, three scales, four walls and one or two open ends. The fourth wall is 99.9% of the first shoulder’s closing thickness. I subtracted the notch from the inset rectangle, clipping at the opposite side, and used section area times height and perimeter times height plus exposed ends.

| 1,296 route readings | Before | After |
|---|---:|---:|
| Right on both main and branch | 790 | 820 |
| Right on main, refused on branch | 30 | 0 |
| Outside hand on both | 365 | 365 |
| Refused on both | 111 | 111 |

108 refusals exceed the 100000 mm wall limit. The other three are one 20° recipe with a positive hand cavity. I cannot call those justified. The recovered rows are 30°, 40° and 50° at wall 4 times scale. Twelve command answers also move from exact rescue to right triangle previews. The 50° example gives 40041.957 and 30576.642 mm³ at scale 1. All 17 lip controls including 2170 and 6630 (lipR, local index 5958) still refuse on all three routes with the requested sentence.

**V5’s measure** (`shell/verify.rs:87–112`) admits a material point as evidence of a missing cavity only if it lies more than the wall plus tolerance from every kept face’s extended plane. An unmeasurable normal gives no evidence. A sampled wall still needs all deep probes to lack air.

## Documents and wrappers

Right means the unrounded Properties volume and area each agree to 10⁻⁶ relative and both written figures are within one step. Routes 0, 1 and 2 mean final, command and mesh only. In `r9_draft.tsv`, each route goes from 257 right, three digit misses, one wrong body and 75 refusals to 300 right and 36 refusals. CR’s 278 eligible recipes are all right, including the 37 recoveries per route. Cell 3409 moves from 9832.236 to 10852.808 mm³ and 20256.774 to 22248.257 mm². Centre X moves from −4.014 mm to zero at display precision.

`r9_wrap.tsv` and `r9_rib.tsv` use a box, straight extrusion and drafted extrusion, four walls, two opening sets and three routes. Counts are per 72 readings. A2 and V5 count the outer Shell. Remaining routes answered exactly. Before, the fallback bypassed V5 on unrecognised stock.

| Wrapper | Right before → after | A2 before → after | V5 after |
|---|---:|---:|---:|
| Tagged | 69 → 72 | 32 → 56 | 0 |
| Placed | 66 → 72 | 32 → 56 | 0 |
| Pattern | 72 → 72 | 32 → 56 | 0 |
| Mirror | 69 → 72 | 0 → 56 | 0 |
| Chamfer | 46 → 46 | 38 → 38 | 24 |
| Shell | 66 → 72 | 32 → 32 | 24 |
| Boolean | 69 → 72 | 32 → 56 | 0 |
| Rib | 48 → 48 | 0 → 32 | 24 |

`shell.rs:26–42,313` follows the wrapped stock and checks every Boolean operand. Straight outlines qualify with or without draft. Placed was tested inside an intersection retaining the moved stock. The extra mirrored four-chamfer block moves from raw 17028.042 to 17025.141 mm³ on all three routes. Its coarse written volume stays 17000. All 50 wrapper misses predate the repair, including 24 drafted chamfers, 24 drafted ribs and two exact chamfers.

A second Shell on a 12 mm drafted tube exposed an open erosion after A2 rebuilt the input. At wall 2 with one opening its apparent cutter volume was 6856.411. Reversing the same sweeps closed it at 69166.299 and returned 39928.395 mm³. I added one retry for an open cutter on nested flat stock only (`shell.rs:369,444–465`). Closure and V5 still apply.

## Covered openings and gates

`covered9.tsv` records **13 recipes, 39 route readings**, unchanged. I compared oriented cap area on each picked plane before and after, counting an unchanged cap within 10⁻⁹ relative. Refusal would remove 12 numerically right readings per route, lips 2176–2177 and drafts 3525 and 3533 through 3549 odd. Eleven keep a second opening. The two sealed cases are 2176 and CR’s L. For the L, 17200 − 16 × 36 × 16 = 7984 mm³, area 7736 mm². No opening repair was made.

`r9_flat.tsv` adds the non-draft document controls. Thirty collapsed or crossing sketches were rejected before evaluation. The other 13,353 route outcomes were unchanged, including 798 exact misses and 35 exact digit misses. `r9_cr.tsv` has 1,482 readings including 39 unchanged polygonal prism discrepancies in unrounded Properties. `r9_later.tsv` has 180 unchanged Shell and downstream readings. All 30 saved documents round-tripped byte for byte.

`round9.tsv` has zero differences from round one across 24,184 comparable readings, including 465 older readings and 109 tracked Shells × three routes. I reran the curved rows too.

| Route | Comparable | Body right | Reading right | Refused |
|---|---:|---:|---:|---:|
| Final | 7798 | 5561 | 5526 | 1199 |
| Command | 7797 | 5328 | 5328 | 1199 |
| Mesh only | 7797 | 4552 | 4552 | 1976 |

The two previews of 1592 lacked an original baseline. I reran all four formerly oversized recipes separately. All 12 readings matched round one, including both previews of 1592.

## Commits and take-outs

- `c9078725` measures mitres in `shell/verify.rs`.
- `81ad845e` shares planar recognition across `shell.rs`, `shell/direct/mod.rs` and `shell/verify.rs`.
- `77159452` retries nested erosion in `shell.rs`.
- `c701121d` shares `shell_flat/{main,table}.rs` with `shell_documents/{main,chevrons}.rs`.
- `3155ae4f` updates `CHANGELOG.md`.

Each removal exited 101. Without the mitre change one test failed, without wrapper recognition four failed, and without the nested retry its new test failed. Selected panic lines follow.

```text
chevron [50] scale=1 t=4 openings=1 The shell did not leave the requested walls and cavity. Try another thickness.
draft 3409 raw volume 9832.236055455649 expected 10852.808485941263
mirror raw volume 17028.041866003077 expected 17025.141029780265
cell 3366 draft scale=1 wall=0.5 c=0.275 open=1 The shell did not leave the requested walls and cavity. Try another thickness.
```

All ten document tests passed restored. The first test draft also exceeded the new-sketch coordinate limit. The billion-mm controls now load those coordinates through the document reader.

## Repository search and runs

I used `git grep` over all tracked text and matched numeric tokens against old and new volumes, areas and centre coordinates, including raw and three-decimal forms and the prior round. `grep9-numbers.tsv` maps 31,748 spellings to cells. `grep9-hits.tsv`, `grep9-demos.tsv` and `grep9-specific.tsv` list hits. The initial large fixed-pattern search was interrupted and replaced by the numeric scan. No moved Shell assertion needed changing. 17025.141 occurs in the changelog and engine test. The 30000 matches at `demos/v0.21.sh:263,269` are a different blank. The 24000 in `app/src/finish/tests.rs:511` is stock. No demo changed.

| Release, offline | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| Engine | 0 | 495 | 0 | 0 | 440 |
| Seven guards | 0 | 44 | 0 | 0 | 61 |
| Volume gate, bodies | 0 | 39 | 0 | 0 | 131 |
| Model, no-fail-fast | 0 | 932 | 0 | 4 | 6430 |

The resized pillow blocks passed first time, so no isolated rerun. No window, demo script, process listing or vendor suite ran. I did not separately exercise unresolved sketch planes, end conditions or deferred repeats as flat wrappers. They resolve before triangle construction. Cap area screens for complete coverage. It cannot prove connectivity.

## `git diff --stat 1d1879a0 HEAD`

```text
 CHANGELOG.md                                   |  20 +-
 crates/engine/src/shell.rs                     |  45 ++++-
 crates/engine/src/shell/direct/mod.rs          |   8 +-
 crates/engine/src/shell/verify.rs              |  27 ++-
 crates/engine/tests/shell_flat/main.rs         | 238 +----------------------
 crates/engine/tests/shell_flat/table.rs        | 255 +++++++++++++++++++++++++
 crates/model/tests/shell_documents/chevrons.rs | 107 +++++++++++
 crates/model/tests/shell_documents/main.rs     | 218 +++++++++++++++++++++
 8 files changed, 660 insertions(+), 258 deletions(-)
```

`git status --short` was empty.
