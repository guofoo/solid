# Repeated observations after v0.34.3

The merged source is `f9051983` on `testtime1`, including `a8d0d7cd`. The test list grew from 1,154 to 1,174, all 20 additions under `sketch_tools`. Both measured binaries match the merged list byte for byte. The changelog matches main.

## Changed takes between consecutive settlements

* D is `refresh::tests::meanings::a_typed_value_belongs_to_the_sketch_hole_as_it_was`.
* E is `refresh::tests::orders::the_status_counts_the_waiting_rows_in_every_order`.
* F is `refresh::tests::health_table::a_notice_is_said_in_the_take_the_tree_shows_it_while_a_long_build_is_pending_chamfer`.

A pair is the literal status plus all ordered tree captions, scoped to a test and its one-based settlement interval. Each interval includes every changed take up to its closing settlement. Multiplicity is ignored. The two sets in the middle count states seen at least once on just one side. The last two require every run on that side and none on the other. All corresponding settled status and caption sequences were compared directly.

| Test | Repetitions each way | Settlements per run | Either method | Poll only | Notice only | Always poll only | Always notice only |
|---|---:|---:|---:|---:|---:|---:|---:|
| D | 5 | 77 | 195 | 0 | 12 | 0 | 0 |
| E | 5 | 84 | 473 | 32 | 96 | 0 | 0 |
| F | 5 | 36 | 72 | 0 | 0 | 0 | 0 |
| Named case | 3 | 84 | 2 | 0 | 0 | 0 | 0 |

Across the five runs of D, E and F per method, 740 interval-specific pairs were observed. 32 appeared only in polling and 108 only with notices. None was systematic. [All one-sided pairs](one-sided3.md) names each state with its witnessing runs.

## Twelve waiting rows with Sketch 5 unmarked

The earlier table and raw records locate this case in E, interval 60. A is the five-failing-parts grid. Three extra full executions of E per method isolate the two named pairs without editing a table or restricting an order. The original five passes of E are also shown. The two pairs differ in the Extrude 4 caption.

* E, Extrude 4 (checking). Polling p1, p2, p4, p5. Notices n4.
* E, Extrude 4. Polling none. Notices none.
* Named case, Extrude 4 (checking). Polling pe1, pe2, pe3. Notices ne1, ne2.
* Named case, Extrude 4. Polling pe2, pe3. Notices ne1.

## Systematic pairs in either direction

None.

## Reproduction

The counter build at `fa4c9ded` records worker replies alongside the original take traces. The polling control is a private archive with only the wait commit reversed. It retains identical counters. All foreground runs used the release test binary through the project runner with four test threads and four Cargo jobs. Each paired group alternated starting method. Each raw directory under `post/` has the same ID as its run, p for polling and n for notices, e for the extra E-only runs. See `post/pairs.tsv` for every interval, literal pair and witnessing runs. `post/answers.txt` lists consumed replies near systematic pairs.

| Run | Tests | User s | System s | Real s |
|---|---|---:|---:|---:|
| p1 | D E F | 487.91 | 30.81 | 166.16 |
| n1 | D E F | 286.94 | 3.56 | 145.52 |
| p2 | D E F | 490.86 | 29.00 | 137.72 |
| n2 | D E F | 287.05 | 3.29 | 141.17 |
| p3 | D E F | 544.09 | 62.07 | 172.19 |
| n3 | D E F | 287.51 | 3.64 | 180.79 |
| p4 | D E F | 530.27 | 38.98 | 138.16 |
| n4 | D E F | 285.08 | 3.77 | 157.46 |
| p5 | D E F | 529.14 | 45.30 | 133.49 |
| n5 | D E F | 288.01 | 2.89 | 137.56 |
| pe1 | E | 163.43 | 18.91 | 93.65 |
| ne1 | E | 99.25 | 1.12 | 98.43 |
| pe2 | E | 172.50 | 17.89 | 94.82 |
| ne2 | E | 98.40 | 1.06 | 90.22 |
| pe3 | E | 156.25 | 13.96 | 81.52 |
| ne3 | E | 87.80 | 0.80 | 76.15 |
