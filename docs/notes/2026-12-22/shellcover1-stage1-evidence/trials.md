## 6. Independent trials

**A, stock coordinates** (`cea38700`). In `mesh_engine.rs` move the point of the stock box nearest zero to the origin, construct the single-opening Shell and translate back. This affects the sampled operation. Of 620 rows, 209 were exact, 322 triangles and 89 refused. All 50 covered curved rows opened, 25 refusals became clear and all 404 clear rows stayed clear. The L and lip still account for 52 covered rows. At X = 10⁷ the post now gives 3314.709021 raw and 3310.842439 ± 247.661259, with hits only at 18 and 20. All 220 bracket rows opened within both bounds, including 112 covered and eight refused before (`localbounds.tsv`).

**B, after construction** (`1f0b0e44`, A reverted). Before caching, refuse if all nine rays on any one picked face meet material in the test band. All 102 covered rows refused, the 404 clear rows remained clear and 114 refusals remained. That leaves 209 exact, 195 triangles and 216 refusals. On the brackets it caught 112 of 112 and preserved all 100 clear rows (`guardbounds.tsv`). The check uses the same ray stations as the measurement.

**Do not ship B’s fixed rays.** On the independent small-stock tables it refused 29 previously built recipes per route. Cap area removed (`caps.tsv`) confirms 12 covered and **17 false refusals**. Lip cells 2160–2165 lost 0.046 to 0.716 mm² from the cap, but the slot fell between rays. Even-numbered draft cells 3528–3548 had a real floor within the 2.2 mm test depth. The two refusal counts fell outside the tables’ allowed range.

