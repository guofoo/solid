# Review CM of chamfersize1, addendum: the (d1) and (d2) take-outs (the reviewer's hand-back, the only copy)

Saved by the architect from the reviewer's last message (the same Opus 5.5 reviewer,
resumed in its own session with `review-cm-chamfersize1-takeouts-message.md`), 2026-12-19.
The text below is the reviewer's.

---

Review CM, addendum: the (d1) and (d2) take-outs (N-574). Started 18:32:31, ended 18:34:54, 2026-12-19 (from `date`).

**Neither take-out leaves every test green: each turns one facade test and one engine test red. But in all 122 cells, each take-out changes only the count of unmeasured targets. No verdict changes and no body changes: every cell keeps its status, its exact flag and its volume (still equal to the hand figure).** What keeps the bodies is (d3): since round 4 an unmeasured target no longer refuses. So as long as (d3) is in, (d1) and (d2) protect the count, and only the tests' `unmeasured == 0` assertions hold them. With (d3) out as well, they would protect the verdict, as in round 3's 13 lost cells.

**How:** both take-outs were env switches added to `tess.rs` in my instrumented copy `tri/` (a trial copy). Off by default, so the same binaries ran the default before and after.
- `CM_NO_D1` skips the whole Pass 2 loop of `measure_chamfer_rails` (the rail that shrank to a vertex is not measured).
- `CM_NO_D2` makes `smooth_target_components` return each target alone (`[c]`).

## Take-out (d1): Pass 2 off
- Facade `--test chamfer_size`: exit 101, 12 passed, 1 failed (`shrunk_vertex_rails_split_edges_and_consumed_faces_law_c_d`). Panic: `vendor/csg_brep_model/tests/chamfer_size.rs:1251:17: assertion left == right failed: R=1 S=1: shrunk-vertex arc rail must be measured (unmeasured=0)`.
- Engine `--test chamfer_size`: exit 101, 12 passed, 1 failed (`fillet_tangent_chain_chamfer_under_at_and_over_radius_through_engine`). Panic: `crates/engine/tests/chamfer_size.rs:1243:17: assertion left == right failed: R=1 S=1: shrunk-vertex arc rail must be measured (unmeasured=0)`.
- The 122-cell probe: exit 0. The census moves from 173 measured / 8 unmeasured to 164 / 17 (181 targets). Rails off Size (12), gaps (11) and refused verdicts are unchanged.
- The eight Fillet cells with Size equal to the radius: all stay exact at the hand figure. Only the unmeasured column moves:

| Cell | Volume | Unmeasured |
|---|---|---|
| `box_fillet_r1_chain_s1` | 7976.184364 | 0→1 |
| `box_fillet_r3_chain_s3` | 7794.234502 | 0→1 |
| `box_fillet_r5_chain_s5` | 7452.249235 | 0→1 |
| `box_2fillet_r3_chain5_s3` | 7678.469005 | 0→2 |
| `box_fillet_r3_both_chains_s3` | 7627.097336 | 0→2 |
| `pattern_2x_fil3_ch3` | 15588.469005 | 0→2 |
| `mirror_keep_fil3_ch3` | 15588.469005 | 0→1 |
| `rev_fil3_3` | 7794.234502 | 0→1 |

  The last two reuse bodies the engine cached from earlier cells, so the census counts their measure in those cells.
- Also, outside the eight: `box_fillet_r2_chain_s2` measures 2 of 3 instead of 3 of 3, and it stays approximate on main's own triangle check as before.

## Take-out (d2): every target alone
- Facade `--test chamfer_size`: exit 101, 12 passed, 1 failed (`shrunk_vertex_rails_split_edges_and_consumed_faces_law_c_d`). Panic: `vendor/csg_brep_model/tests/chamfer_size.rs:1277:13: assertion left == right failed: split_sym_s2: merged bevel must measure both targets (unmeasured=0)`.
- Engine `--test chamfer_size`: exit 101, 12 passed, 1 failed (`split_edge_and_consumed_face_chamfers_stay_exact_through_engine`). Panic: `crates/engine/tests/chamfer_size.rs:1316:9: assertion left == right failed: split_sym s=1: merged bevel must be measured (unmeasured=0)`.
- The 122-cell probe: exit 0. The census moves from 173 / 8 to 168 / 13. Rails off Size, gaps and verdicts are unchanged.
- The five split-edge cells: all stay exact at the hand figure. Only the unmeasured column moves (0→1 each):

| Cell | Volume |
|---|---|
| `split_vertex_sym_s1` | 7990 |
| `split_vertex_sym_s2` | 7960 |
| `split_vertex_sym_s5` | 7750 |
| `split_vertex_sym_plus_back_s2` | 7920 |
| `split_vertex_asym_s2` | 7960 |

## Default runs of the same binaries, before and after the take-outs: green
- Facade 13 passed and engine 13 passed, both times.
- The probe's TSV is byte-identical to my earlier trial run (and so to the engineer's `pop_change.tsv`). The census is 181 targets: 173 measured, 8 unmeasured, 12 off Size, 11 gaps, 0 non-finite.

## Runs
All release, `RUST_TEST_THREADS=4`, one at a time. The rebuild of the three binaries (`CARGO_BUILD_JOBS=4`, offline) exited 0. Every run was waited for and has ended.

| Run | Exit | Passed | Failed | Ignored | s |
|---|---|---|---|---|---|
| facade `chamfer_size`, default (before) | 0 | 13 | 0 | 0 | 13 |
| engine `chamfer_size`, default (before) | 0 | 13 | 0 | 0 | 5 |
| 122-cell probe, default (before) | 0 | 1 | 0 | 0 | 6 |
| facade `chamfer_size`, (d1) out | 101 | 12 | 1 | 0 | 10 |
| engine `chamfer_size`, (d1) out | 101 | 12 | 1 | 0 | 5 |
| 122-cell probe, (d1) out | 0 | 1 | 0 | 0 | 5 |
| facade `chamfer_size`, (d2) out | 101 | 12 | 1 | 0 | 12 |
| engine `chamfer_size`, (d2) out | 101 | 12 | 1 | 0 | 4 |
| 122-cell probe, (d2) out | 0 | 1 | 0 | 0 | 6 |
| facade `chamfer_size`, default (after) | 0 | 13 | 0 | 0 | 11 |
| engine `chamfer_size`, default (after) | 0 | 13 | 0 | 0 | 4 |
| 122-cell probe, default (after) | 0 | 1 | 0 | 0 | 6 |

## Not run
- (d1) and (d2) taken out together with (d3) (refuse when unmeasured), which would show them guarding the verdict.
- The two take-outs on my 26 own cells and on the tracked parts.
- The two take-outs as source edits in a fresh `git archive` copy; I used switches in `tri/`.

No window was started, the repository was not touched, and the logs are under `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-cm/out/d_*`.
