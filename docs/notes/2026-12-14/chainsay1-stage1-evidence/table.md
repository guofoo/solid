chainsay1 stage 1: parts by picks (main's release build at bad25e16; measured 2026-12-14 09:04-09:10)

(i) is the pick panel "Picked: <n> edge(s), <L> mm in all" (window-confirmed for rows 1, R and the Edges panel; the rest rendered from edge_info as parts.rs:165 does). Bar before: "Picked: <edge name>. Pick edges on one body ..." (Fillet tool) or "Selected <edge name>" (select first; the feature is then made at once).
(ii) FinishEdges::stored_words(input, finish_run) as the row's panel says it after the build.
(iii) Mesh::tangent_run(picks) on the exact input body: edges, mm.
(iv) Mesh::finish_runs of the built body: picked/edges.
geo = input display edges whose middle is no longer on the built body (taken by geometry).
(v) agree = (iii) == (iv) == geo, as sets where (iii)/geo.

| # | part, tool, picks | (i) before | (ii) after (row) | (iii) run | (iv) finish_runs | geo | (v) | volume |
|---|---|---|---|---|---|---|---|---|
| 1 | lug a-step1 (by-hand), Fillet r2, R vertical edge | 1 edge, 8 mm | 1 edge picked: (Line 1 / Line 2). Fillet 2 runs on ...: 7 edges in all | 7, 141.115 | 1/7 | 7, 141.115 | yes | 17344.726 = hand |
| 2 | lug, Chamfer 1, same edge | 1 edge, 8 mm | ... Chamfer 1 runs on ...: 7 edges | 7, 141.115 | 1/7 | 7 | yes | 17393.941 |
| 3 | lug, Fillet r2, both front verticals (one run) | 2 edges, 16 mm | 2 edges picked. ... 7 edges in all | 7, 141.115 | 2/7 | 7 | yes | 17344.726 |
| 4 | lug, Fillet r1, R vertical + bottom front (two runs) | 2 edges, 48 mm | 2 edges picked. ... 8 edges in all | 8, 181.115 | 2/8 | 8 | yes | 17425.076 |
| 5 | lug before Fillet 1, Fillet r2, Line 1/top | 1 edge, 40 mm | 1 edge picked: (Line 1 / top) | 1, 40 | 1/1 | 1 | yes | 17463.451 = hand |
| 6 | lug before Fillet 1, Fillet r2, Line 2/top | 1 edge, 30 mm | ... runs on ...: 3 edges | 3, 122.832 | 1/3 | 3 | yes | 17393.552 (hand 104.235 removed) |
| 7 | link of fillet_runs_on, Fillet r4 near | 1 edge, 70 mm | ... 4 edges in all | 4, 215.398 | 1/4 | 4 | yes | 19598.262 (= test) |
| 8 | link, Fillet r4 near + far (one run) | 2 edges, 140 mm | 2 edges picked. ... 4 edges | 4, 215.398 | 2/4 | 4 | yes | 19598.262 |
| 9 | link, Chamfer 1 near | 1 edge, 70 mm | ... Chamfer 1 runs on ...: 4 edges | 4 | 1/4 | 4 | yes | 20211.932 |
| 10 | link, Fillet r1 every edge | (Return takes every edge of Part 1) | every edge | - | none | 12 of 12 | n/a | 20203.958 |
| 11 | box 60x10x40, Fillet r2 front/top | 1 edge, 60 mm | 1 edge picked: Box 1 edge (front / top) | 1, 60 | 1/1 | 1 | yes | 23948.496 = hand |
| 12 | box, Chamfer 1 front/top + front/right (two runs) | 2 edges, 70 mm | 2 edges picked | 2, 70 | 2/2 | 2 | yes | 23965.333 |
| 13 | box, Fillet r1 every edge | (every edge) | every edge | - | none | 12 of 12 | n/a | 23906.914 |
| 14 | plate 80x40 r8 corners, Fillet r2 Line 1/top | 1 edge, 64 mm | ... 8 edges in all | 8, 226.265 | 1/8 | 8 | yes | 24968.677 (hand 191.81 removed) |
| 15 | plate, Fillet r2 two top straights (one run) | 2 edges, 128 mm | 2 edges picked. ... 8 edges | 8 | 2/8 | 8 | yes | 24968.677 |
| 16 | plate, Fillet r2 top + bottom straights (two runs) | 2 edges, 128 mm | ... 16 edges | 16, 452.531 | 2/16 | 16 | yes | 24776.859 |
| 17 | plate, Chamfer 1 Line 1/top | 1 edge, 64 mm | ... Chamfer 1 runs on ...: 8 edges | 8 | 1/8 | 8 | yes | 25048.410 |
| 18 | plate, Fillet r1 every edge | (every edge) | every edge | - | none | 16 of 16 | n/a | 25063.984 |
| 19 | slot 56x16, Fillet r2 Line 1/top | 1 edge, 40 mm | ... 4 edges in all | 4, 130.265 | 1/4 | 4 | yes | 8301.208 |
| 20 | a-link (notch cuts Line 1/top), Fillet r2 22 mm piece | 1 edge, 22 mm | 1 edge picked: (Line 1 / top) | 1, 22 | 1/1 | 1 | yes | 16978.902 = session |
| 21 | a-link, Fillet r2 Line 2/top (run the notch does not cut) | 1 edge, 30 mm | ... 3 edges | 3, 122.832 | 1/3 | 3 | yes | 16893.552 |
| 22 | a-link, Fillet r2 22 mm + 8 mm pieces (two runs) | 2 edges, 30 mm | 2 edges picked | 2, 30 | 2/2 | 2 | yes | 16972.035 |
| 23 | ring (Revolve 360 of a rectangle; exact), Fillet r1 rim | 1 edge, 94.248 mm | 1 edge picked: Revolve 1 edge (Line 3 / Line 4) | 1 | 1/1 | 1 | yes | 12546.446 |
| 24 | cone-like Revolve touching its axis (exact), Fillet r1 rim | 1 edge, 94.248 mm | 1 edge picked | 1 | 1/1 | 1 | yes | 4109.159 |
| 25 | same, Chamfer 1 rim / Fillet every edge | 1 edge / every | as 24 / every edge | 1 / - | 1/1 / none | 1 / 2 of 2 | yes / n/a | 4048.717 / 4105.361 |
| 26 | torus (circle revolved 360) + box: TRIANGLES; Fillet r1 box front/top | 1 edge, 60 mm | 1 edge picked | 1, 60 | NONE (no exact build) | 1 | differs: (iv) absent | 30230.700 |
| 27 | torus + box, Chamfer 1 | 1 edge, 60 mm | 1 edge picked | 1 | NONE | 1 | differs: (iv) absent | 30213.630 (=30243.630-30) |
| 28 | torus + box, Fillet r1 every edge | (every edge) | every edge | - | none | 13 of 13 | n/a | 30183.779 |
| 29 | plate r8 + torus: TRIANGLES; Fillet r2 top outline | 1 edge, 226.25 mm (the whole outline is one display edge) | 1 edge picked | 1, 226.25 | NONE | 1 | differs: (iv) absent | 31493.452 (removed 168.745; the exact plate's run removes 191.818) |
| R | window, rolled back before Fillet 1, Fillet r2 R vertical | 1 edge, 10 mm (window) | 1 edge picked: (Line 1 / Line 2) | (1) | - | - | - | 17489.203 = 17497.787 - 10 x 0.858407; at Roll Forward Fillet 1 goes from 1 edge to "5 edges in all", 17352.74, bar says only "Rolled forward to the whole part" |

Approximate bodies (first answer of the display worker, exact=false) hold other display edges: plate r8 2 edges (top outline one closed edge, 226.250 mm), link 6 edges (215.375 mm loop), ring 4, touch 2; their tangent_run is the pick alone. Raw: moments-out.txt.
Cells differing: 26, 27, 29 (finish_runs absent on a body of triangles; tangent_run and geometry agree). No cell where tangent_run and finish_runs are both present and differ. No edge taken outside the run, no run edge left untaken.
