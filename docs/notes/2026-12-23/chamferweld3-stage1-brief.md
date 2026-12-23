# `chamferweld3`, stage 1: a centre written outside its doubt after welded copies that stand far apart are cut again. A measurement with trials, to a fresh engineer (Codex), 2026-12-23 (decisions N-755, N-751, N-733, N-694, N-717, N-109, N-085, N-103, N-688)

## Where this stands

A Chamfer whose rail lands within some tens of nanometres of an edge of the stock is welded to that edge by the exact kernel. Law W (decisions N-694 and N-733) charges that: the Chamfer keeps the figures of its planes (volume, area, first moment), they are carried exactly through placements, Mirrors and sums over copies, and the doubt that is written is the distance between those figures and the integral of the body that is built. The branch `chamferweld2` builds that and is on its way to `main`. Your branch `chamferweld3` starts at its head, `12cf659a`, which also holds the batch in front of it (`ready22z`: law R for Chamfers and Fillets cut from triangles, and a Shell repair).

The second read of `chamferweld2` (`notes/review-dw-chamferweld2-second-read-report.md`, with its probes and tables in `notes/review-dw-second-read-evidence/`) found a centre outside its doubt that the branch does not repair and `main` has too. It did not hold that branch's merge (N-751). It is yours.

## The fault, by the reviewer's figures

- **The smallest document** (`r2/probes/r2_item4_side.rs`, row `local_after_Z_20m_cut`). A sketch on the XY plane, the V-notch (0,0), (30,0), (30,6), (15,2), (0,6), extruded 20 mm. A Chamfer on the edge from (0,0,0) to (30,0,0) of Size 1.999955, which the kernel welds (the rail stands 4.5e-5 mm from the notch). A Linear Pattern of the whole body, 2 copies along Z, spacing 20,000 mm. Then a Cut of a 2 × 2 × 2 box at x 0 to 2, y 0 to 2, z 18 to 20, or a second Chamfer of 1 mm on the edge from (0,0,20) to (30,0,20).
- **By its hand** the body after the Cut is 4672.005399939 mm³ and 3323.641544805 mm², centre (15.0239726, 2.2036679, 10010.223828).
- **What is written:** volume and area within their doubts; **the centre 14.448 mm off for a doubt of 1.312**, on the exact route, built and reopened alike. At a spacing of 200 m the miss is 1,444.78 mm for a doubt of 13.108; at 2 km, 144,478 mm for 131.07. The second Chamfer in place of the Cut gives the same misses within a quarter of a percent. Twelve rows.
- **The same on a weld along a whole side**, on the batch without the branch too: two uprights turned 90° about Y, 20 m and 200 m apart along Z, then the same Cut: the centre 2.749 mm off for a doubt of 0.1293, and 274.94 for 1.292. Four rows.
- **Where it reads the cause:** the facade drops the carried figures at any later Cut or Chamfer (`vendor/csg_brep_model/src/engine.rs:961`, `_ => weld.local = None`); the engine then bounds the centre by the whole skin (`crates/engine/src/digits.rs:333-334`, `2 * (base_volume_error + weld_volume) * size / V`), which grows with the separation D, while the miss grows with D²: it fits S · D² / (8 V), with S the area of the strip the weld leaves open and V the volume.

My arithmetic on its first row, nothing run: 14.448 · 8 · 4672.005 / 20000² = 0.00135 mm², and 30 mm of rail times 4.5e-5 mm of weld is 0.00135 mm². So S is the rail's length times the weld's distance, and the D²/8 says the first moment is taken about the middle of the whole body, half the spacing from each copy.

## Asked: measure, then three trials. Nothing is merged from this stage

**1. The sixteen rows again** on your head, with the reviewer's probe unchanged: the same figures, or say what differs.

**2. Where the centre comes from.** Which code integrates the first moment of an exact body (kernel, facade or engine), about what point, over which faces, and what a strip left open by a weld does to it. Then the law of the miss, derived and not fitted: its dependence on the spacing, on the weld's distance, on the rail's length, on the direction the open strip faces against the direction of the spacing (the reviewer's rows all space along Z with the strip facing Z: add spacing along X and Y, and a strip facing across the spacing), and on the number of copies (2, 3, 5). A table of at least forty rows: predicted miss, measured miss, doubt written. Say also why the volume holds its doubt on the same rows while the centre does not.

**3. Trial K, at the source** (the owner prefers a kernel fault repaired in the kernel, N-109): the first moment of each separate piece taken about that piece's own middle and then carried to the body's frame with the piece's volume, wherever the integral is made. If that is under `vendor/`, the trial is a diff file in your folder and commits of its own on a branch `chamferweld3-k` that I read myself (N-085); it is not merged into `chamferweld3`. Its table: the forty rows and the sixteen, the miss and the doubt before and after; every tracked part's roots on both routes, the same to the bit or each listed; `tools/gate/volumes.sh`; the kernel's and the facade's own tests.

**4. Trial B, the bound:** the engine's whole-skin centre bound gains the term your law gives, from what the facade already reports about the weld (say what it needs that is not reported). Its table: the same rows; and the price, which is the point: what the centre is then written as at 2 m, 20 m, 200 m and 2 km, and how many digits a person loses at spacings where today's figure is right.

**5. Trial C, the carried figures kept:** the carried figures taken through a later Cut and a later Chamfer where their change is known exactly (a Cut by a box that touches no welded face; a Chamfer on another edge), and dropped as today elsewhere. Its table: the same rows, and one step to the side: a Cut that crosses the welded strip, a Hole through it, a Shell after it, a second Pattern after the Cut.

**6. Two smaller things from the reviews, each measured and tried, with a table:**

- *The facade compares with carried figures on unwelded Chamfers.* `separated_union` (`vendor/csg_brep_model/src/engine.rs:817` and `:970`) tests `b.chamfered || b.chamfer_weld.distance > 0.`, so an ordinary Chamfer followed by a separated Pattern or Union takes the comparison too; the reviewer saw doubts move by 1e-11 to 1e-7 on six of fifty ordinary Chamfers. Trial: welded operands alone. What moves on the fifty, on the tracked parts and on the branch's own tests.
- *Law R's envelope turns a right welded cut away.* On a stock with a cross-bore, a Chamfer whose Size is 10 to 45 nm under the weld was exact, and right within the weld's charge, on `chamferweld2` before its join with the batch; on the joined head it is cut from triangles and written as "about 7000" at a step of 1000 for 7020.797 (`notes/chamferweld2-join-report-codex.md`, section 2, and `notes/chamferweld2-join-evidence/law-r.tsv`): the welded cut removes 0.0015 to 0.0067 mm³ more than the straight strip of Size allows (15 · Size² on a span of 30), and the guard's slack is 7e-6. Trial: the envelope allows what the weld is charged. Its table: the seven gaps on both passes; `chamfer_flare`'s counts (exact 274, one triangle volume outside its doubt, none newly refused) unchanged or each change listed; and whether any wrong exact cut is then let through, on bodies you make to try it (twenty at least, said one by one).

**7. Your recommendation**, one paragraph: which of K, B and C, alone or together, and what each leaves open. I rule stage 2 from your tables.

## Rules of this stage

- Trials only. Nothing is committed on `chamferweld3` except tests and probes that pass on its head as it is; a trial is a diff file in your folder, applied, measured and taken out again, with `git status --short` empty at the end. The one exception is trial K under `vendor/`, on its own branch as above.
- No threshold of the exact route moves in any trial, and no doubt is fitted to rows: a bound is derived, and the derivation is in the report.
- A figure by hand is computed in your probe from the document's own numbers (the polygon's integral, the Cut's box), never read from the engine.
- This stage needs no window and none of the app's tests.

## The report

`report.md` in your folder, and your last message is the same text. First line: the law of the miss in one formula, and which trial you recommend. Then items 1 to 7 in order, each table as a file in your folder and named; every run with its start from `date`, exit, counts and seconds; what you did not run and why; `git status --short`; and that nothing of yours is still running.

Ninety minutes.
