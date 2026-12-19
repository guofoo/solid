# Review CH of entryomit1 (`bde1a4fd`) on the trial `fdf81b91`: the Opus reviewer's report

Handed back on 2026-12-19 at about 09:07; saved here at once (the hand-back is the only copy: the
harness did not let the reviewer write `report.md`). Kept as it came.

---

Not clean — on the trial, a free sketch whose followed edge a built feature really removed, with a failing Fillet or Chamfer above it, now reads "(waiting for Fillet 1)" with the advice "Press Use Pick, then click the new flat face". Main says, truly, "is gone … click the lost curve, then press Delete" (Law V (d) and (b)).

Review CH of `entryomit1` (`bde1a4fd`) on the trial merge `trial/entryomit1-main` = `fdf81b91` (main `b270558d` + `bde1a4fd`). I am an Opus subagent and wrote none of the code. My folder, R below, is `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-ch`. The copies under it are `git archive` extracts:
- `R/trial` and `R/main`;
- `R/probe-trial` and `R/probe-main`, which add my probe files `R/probe-src/review_ch.rs` and `R/probe-src/review_ch_model.rs`.

I built or edited nothing in the shared checkout or under `.worktrees/`, and committed nothing. **`R/report.md` was not written:** the harness refused the write ("Subagents should return findings as text"), so this message is the only copy.

## Findings

### Finding 1: a wrong sentence main does not have (why the review is not clean)

**The document.** A free sketch follows Box 1's front/right edge. A built Cut truly removes that edge, and a failing Fillet (r 200, all edges) sits on the Cut. Main reads `Sketch 1 (failed)`: "Sketch 1: Box 1 edge (front / right) is gone. Press Edit Sketch, click the lost curve, then press Delete to remove it". That is true. The trial reads:
- row: `Sketch 1 (waiting for Fillet 1)`;
- failure: "Sketch 1 waits for Fillet 1, which failed: The face of Box 1 is 20 mm wide beside this edge, Box 1 edge (bottom / left). Two 200 mm fillets need 400 mm.";
- Properties: the same, plus "Press Use Pick, then click the new flat face";
- after Edit Sketch, the bar says only "Pick: click an outline to edit it".

When an Extrude uses the same sketch, the trial says "is gone", so one row reads two ways. Repairing Fillet 1 cannot bring the edge back.

**A second case.** Fillet 1 r 1 on all edges is built and rounds the followed edge away, and Chamfer 1 r 200 fails above it. Main says "is gone", which is true. The trial's free row says "(waiting for Chamfer 1)" with the same Use Pick advice.

**Seen in:**
- the harness: `ch_routes`, cells `cut_removes_edge_fillet200 used=false` and `fillet1_chamfer200 used=false`;
- the harness: `ch_gone_free`, both kinds × Release and Delete;
- hidden windows: 3 openings per kind on each side with the same file (`R/out-main/route-<kind>-free.solid`). Trial showed the waiting sentence 3/3 at rest and after Edit Sketch; main showed "is gone" with the Delete advice 3/3.
- Logs: `R/win_routes.out`, `R/out/routes-trial.tsv`, `R/out-main/routes-main.tsv`, `R/out/gonefree-trial.tsv`, `R/out-main/gonefree-main.tsv`.

**Cause.** The path is `failure_note` → `failed_input` → `evaluated_inputs`, at `app/src/combine.rs:264`, which is now `self.doc.evaluated_support_ids(id)`. That calls `history_support_ids` (`crates/model/src/document/history.rs:58-69`), which calls `projection_stock(item.id, id, &empty)`. With the empty set, the walk climbs to the top of the stock chain whatever the history left out, so it lands on the failed Fillet or Chamfer. The sketch's own true "is gone" is then wrapped as Waiting.

**Confirmed by a take-out.** I put main's `support_ids` back at combine.rs:264 in `R/probe-trial`, ran it (`R/confirm-T5.log`, 09:02:42–09:03:23), then restored the file:
- both free truly-gone cells read "is gone" again;
- but cut_blind_empty, intersect_disjoint and fillet200_intersect_disjoint (free) went back to the false "is gone".

So the combine change makes (c) work and causes this fault. The walk needs to respect the history's left-out set, or stop at the stock the projection actually read.

`law_v_free_sketch_all_routes_and_non_passing_wait` has no free cell where the edge is truly gone, so nothing turns red.

**No loss of work.** In these cells Release Reference and Delete still work on the trial: receipts "Released the curve…" and "Deleted Line 1 and 1 relation", and the row is clean afterwards. All 6 `ch_gone_free` saves are byte-identical to main's.

### Finding 2: a wrong cause, where main has a different wrong sentence

A free sketch follows Box 1. Fillet 1 (r 200, fails, can pass) is on Box 1, and Intersect 1 (with a far box, fails, cannot pass) is on Fillet 1:
- the trial's free row reads `(waiting for Fillet 1)` … "Press Use Pick…";
- the trial's used row reads `(waiting for Intersect 1)`, which is (c)'s answer;
- main says "is gone", false, in both.

The reason: `failed_input` walks down from Intersect 1 to its deepest failed input, Fillet 1, which (b) leaves out. The engineer's `NonPassingIntersectWithFilletWalkUp` has the Fillet above the Intersect, so it does not catch this. Windows showed it 3/3 on the trial; main showed "is gone".

## 1. The replay

**In the model** (`ch_walkup_hand_figures_and_files`). My steps:
1. Box 40×20×30.
2. Sketch on XY at z=30 following the line x=20.
3. A 10×10 rectangle centred (15,0), its corner PointOn that line, with two Length 10 relations (1 degree of freedom left).
4. Extrude 3, in the used case only.
5. Box width set to 40 or 60.
6. Fillet 200.

The four files are byte-identical when built on main and on the trial.

| Case | Main | Trial | Hand figure |
|---|---|---|---|
| w40, used | Part 1 omits the Fillet, Box 24000. Part 2: Sketch 1 "is gone", Extrude waits, no volume | Part 1 the same. Part 2 omits nothing, the sketch has no row, Extrude 300.000, bounds [[10,-5,30],[20,5,33]] | 300, x 10..20 |
| w60, used | Box 36000. Sketch 1 "is gone" | Box 36000. Extrude 300.000, bounds [[20,-5,30],[30,5,33]] | 300, x 20..30 |
| free | Part 1 omits the Fillet. The free sketch with that set: `Ok(None)` | the same | — |

**In windows** (walk-up w60, 10 openings each, read at rest with three equal `settled` reads, after clicking the row, and after Edit Sketch). Logs: `R/win_all_run1_trial_tainted.out` (main part) and `R/win_trial.out`.
- **Main, used:** 10/10 show `Sketch 1 (failed)`, Extrude `(waiting for Sketch 1)`, and the bar and Properties "Sketch 1: Box 1 edge (front / right) is gone. Press Edit Sketch, click the lost curve, then press Delete…". After Edit Sketch, 10/10 show "…Click the lost curve, then press Delete…".
- **Main, free:** 10/10 say "is gone" at rest; 0/10 after Edit Sketch.
- **Trial, used and free:** 0/10 gone or failed at rest, after the click and after Edit Sketch. The row is `Sketch 1` (and `Extrude 1`); the bar reads "Fillet 1 failed. … Two 200 mm fillets need 400 mm. Showing Box 1"; Properties read "Under-constrained: 1 degree of freedom … area 100 mm2"; after Edit Sketch the bar reads "Pick: click an outline to edit it".

**A file main saved while showing the false failure.** The receipt was "Saved … Sketch 1 failed. 1 feature waits for it", and the bytes equal the file it opened. On the trial that file opens right: 0 gone or failed.

## 2. Take-outs

Each repair was put back alone in `R/trial`, then restored. Logs: `R/takeouts.out`, `R/takeouts2.out`, `R/takeout-*.log`.
- **T1a, projection back to main's inline walk (the same code):** none red, which is expected.
- **T1b, projection reads the stored author:**
  - model `projection_history.rs:732:34` "Sketch 1 must report lost edge";
  - app `law_v.rs:666:9` "Transitive_free: history with omission must ask once";
  - app `law_v.rs:628:17` "NonPassingIntersectWalkUp: row=Sketch 1".
- **T2, history walk by stored author:**
  - model `:685:9` "with_modifier_above=false: expected waiting_for=Some(5), got None (Sketch 1: Box 1 edge (front / right) is gone.)";
  - model `:231:9` "width=40: Part 2 history must omit failing Fillet 1 on followed stock";
  - model `:635:21` "FollowedEdgeWalkUp on=true used=true: sketch row failed in history…";
  - app `jobs.rs:168:5` "Sketch 1 must not fail in history: Some(\"Sketch 1: Box 1 edge (front / right) is gone.\")";
  - app `law_v.rs:225:13` "WalkUp used=true NestedRawThenDisplayThenHistory: false failure at rest…is gone";
  - app `law_v.rs:666:9`;
  - app `law_v.rs:633:17` "TransitiveWalkUp on=true: unexpected failure: … Sketch 2 waits for Fillet 1…".
- **T3, `failed_support` by stored author:** model `:685:9` (same message as T2's). The app stays green, so only the model test holds this repair.
- **T4, (f) removed:** `law_v.rs:225:13` "WalkUp used=true DisplayThenHistoryThenNestedRaw: false failure at rest: Some(BuildError { message: \"Sketch 1 waits for Fillet 1, which failed: …\" …})".
- **T5, combine back to `support_ids`:** `law_v.rs:627:17` "NonPassingIntersectWalkUp: wrong failed_input None".
- **T6, (g) removed:**
  - `law_v.rs:666:9` "WalkUp_free: history with omission must ask once";
  - `law_v.rs:633:17` "ModifierSource on=true: unexpected failure: …waits for Fillet 1…";
  - `law_v.rs:225:13` "WalkUp used=false NestedRawThenDisplayThenHistory: false failure at rest…".

**Two mishaps:**
- At first, restoring with `copy2` kept the old mtime, so T4–T6 first ran with T3 still compiled in. I reran them clean (08:08:44–08:10:54) with the same results.
- `cargo test -p solid` rebuilt the trial's `solid` binary with a take-out inside while my first trial windows ran (08:01:49–08:02:37). Those 20 readings are discarded. I rebuilt the binary clean and reran the windows (08:13:46–08:14:29).
- At the end, `R/trial` was checked identical to `fdf81b91` with `diff -rq -x target`.

## 3. Orders and routes I added

**Routes** (`ch_routes`): 13 kinds × used/free = 26 cells per side.
- Where (b) applies (fillet, chamfer, shell, hole, two failures on one stock; 10 cells): main 0/10 right (all "is gone"), trial 10/10 clean.
- Unrelated failure and no failure: 4/4 clean on both sides.
- Non-passing (empty Cut, disjoint Intersect; 4 cells): main "is gone"; trial 4/4 "waits for Cut 1 / Intersect 1".
- Fillet below an Intersect: trial used names Intersect 1, free names Fillet 1 (finding 2).
- Truly gone by a Cut: right on both sides, "is gone" with the Delete advice.
- Truly gone under a failing passable feature: main right; trial free wrong (finding 1).
- Correction to my own table: it marked `fillet1_chamfer200 used` as wrong, but the edge really is rounded away there, so "is gone" is right.

**Unordered deliveries** (`ch_orders_random`): 20 seeds on three documents (two parts, one failing; a chain of three parts; two failures on one stock), each used and free. Trial: 0/120 wrong at rest. Main: 120/120 wrong.

**The route list.** The 19 routes plus 3 (41 free cells, 23 ordered cells) match the code's readers. Routes it lacks:
- walk-ups through Chamfer, Shell, Hole and an empty Cut (I ran them; they are right);
- the truly-gone free cell (finding 1);
- a passable failure below a non-passing one (finding 2).

**(g) does not loop.** Each history answer with a left-out set costs nested +1 and revision +1 (root +0). Replies and extra settles cost +0. I checked this with:
- two parts with two failures: one refresh per answer;
- one stock with two failures;
- repaired (r 1): +0, and "is gone", which is right;
- made again (r 200): +1;
- Undo: +0;
- Redo: +1;
- Edit Sketch open before the history: +0 on the press, then +1, and the editor stays open.

Main shows +0 throughout (it has no refresh).

## 4. Job counts at an opening

`jobs_at_opening --nocapture`: main "P jobs 42, 0 red" (201.06 s), trial "P jobs 42, 0 red" (131.40 s). All 42 `opening …` lines are identical between the two sides.

## 5. The scan of tracked parts

All 1345 tracked files; 866 of them have part rows. Main and trial agree on the totals: 5231 rows, 5003 built, 42 failed, 138 failed_passed, 48 waiting. Times and exits are in section 8.
- **First pass: 8 files differ:** `channel.solid` (by-hand-5), `stair.solid`, `shelled-fillet.solid`, `sphere-plane-x-3.solid`, `sphere-plane-z-3.solid`, `torus-plane-x10.solid`, `channel-chain20-head.solid`, `channel-staircase-head.solid`. Every difference is "Exact geometry timed out" against built, or a volume that differs in the 3rd–4th figure.
- **Rerun of those 8 on both sides** (09:00:25–09:02:32, exit 0): 6 now agree, and 2 differ in a different row (35433.63 against 35441.84).
- None of the 8 has projected part edges (`R/projected-files.txt`, 74 files), so the branch's code cannot reach them. I judge these differences to be run-to-run timing noise.
- No row went from built to failed on a projected file. Files: `R/scan-cmp.txt`, `R/scan-rerun-*.tsv`.

## 6. The three merged files

Git merged three files automatically:
- **`app/src/combine.rs`:** main wraps `size_heading` in `fields::qualified`; the branch changes `evaluated_inputs` at line 264.
- **`app/src/editor_entry/tests.rs`:** main changes `pending()` to `pending_with(doc)`; the branch adds `mod law_v;`.
- **`app/src/replies.rs`:** main changes the blur loop (`panel_text.edited`, and drops `shown`); the branch adds (g) at lines 177-182 and (f) at 202-207.

The two sides touch different functions and share no state. `git diff b270558d fdf81b91 --stat` equals the branch's own diff (9 files).

The changelog entry is true as far as it goes. It is silent on finding 1, and the build it describes shows that fault.

## 7. Main has it too (kept apart)

- Main's false "is gone" in every (b)/(c) walk-up: 120/120 orders and 16 route cells. This is the fault the branch repairs.
- Main's free walk-up reads "is gone" at rest but not after Edit Sketch (10/10 against 0/10).
- The "Press Use Pick, then click the new flat face" advice on a waiting sketch is main's sentence for that form (for example, a sketch waiting on an empty Cut).

## 8. The runs (times from `date`)

| Run | Start–end | Exit | Passed | Failed | Ignored | Seconds |
|---|---|---|---|---|---|---|
| trial: `projection_history` | 07:50:18–07:50:22 | 0 | 4 | 0 | 0 | 3.31 |
| trial: seven guards | 07:50:22–07:52:15 | 0 | 43 | 0 | 0 | 73.05 |
| trial: `law_v::` + `jobs::` | 07:52:15–07:57:01 | 0 | 5 | 0 | 0 | 283.67 |
| probe-trial: `review_ch::`, first run | 08:14:43–08:16:47 | 101 | 3 | 1 | 0 | 21.95 |
| probe-trial: `ch_orders_random`, after fixing my own probe | 08:17:13–08:18:23 | 0 | 1 | 0 | 0 | 58.57 |
| probe-main: model probe | 08:18:38–08:21:29 | 0 | 1 | 0 | 0 | — |
| probe-main: `review_ch::` | 08:21:29–08:24:10 | 0 | 4 | 0 | 0 | — |
| probe-main: `jobs_at_opening` | 08:24:10–08:27:31 | 0 | 1 | 0 | 0 | 201.06 |
| probe-trial: `ch_gone_free` + `ch_write_docs` | 08:27:53–08:28:20 | 0 | 2 | 0 | 0 | 12.66 |
| probe-trial: `jobs_at_opening` | 08:28:20–08:30:32 | 0 | 1 | 0 | 0 | 131.40 |
| probe-main: `ch_gone_free` | –08:30:46 | 0 | 1 | 0 | 0 | 8.67 |
| scan, trial | 08:31:02–08:45:08 | 0 | 1 | 0 | 0 | 845.41 |
| scan, main | 08:45:08–09:00:07 | 0 | 1 | 0 | 0 | 898.95 |
| confirm take-out, T5 put back | 09:02:42–09:03:23 | 0 | 2 | 0 | 0 | 28.24 |

- The first probe run's one failure was my own probe's fault: in the three-part chain it picked a corner point from the first sketch.
- There are 43 guards rather than the engineer's 40 because main has added guards since.

## 9. Windows I started

All were hidden, used private data and lock folders under R, ended with `solid-remote N quit` and exit 0, and were confirmed gone with `pgrep`.
- Main walk-up: 10 used, 10 free.
- Trial walk-up, discarded (tainted binary): 10 used, 10 free.
- Trial walk-up, clean: 10 used, 10 free.
- Main: 1 window, Save of a copy that has a path.
- Trial: 1 window opening main's saved file.
- Routes: 18 windows.

That is 80 windows in all. No Open, Import, Save As or Export was pressed.

One lapse: an until-loop I backgrounded with `&` (zsh pid 35983, waiting on my own log). It ended by itself, and `pgrep` confirmed it gone. Nothing of mine is running now.

## 10. Probes not run

- The demos (left for the node's whole run). The whole crates, the volumes and all demos are not mine.
- A rolled-back walk-up. `history_support_ids` uses an empty rolled set while the projection uses the real one.
- Mirror with keep=false, Pattern, Rib and repeat as the failing feature in a walk-up.
- Properties read in the harness (read only in windows).
- A frame of finding 1 in Edit Sketch, to see whether the lost curve is still marked.
- `R/report.md` (refused by the harness).

## `git status --short` of `/Users/edwardtan/git/solid-new/.worktrees/new/trialD`

Empty (exit 0). Its HEAD is `bde1a4fd`. Read only.
