# freeread1 (`b1fa2792`, law V (i)): the engineer's report (Codex, sandbox on; 19:52 on the 19th to 00:41, paused 20:41 to 23:08 for the machine's load), 2026-12-20

Saved by the architect from the engineer's `report.md`. Its tables, take-out diffs and logs are in `freeread1-evidence/`; the links below point into the engineer's session folder, which a reboot clears.

---

# freeread1 · Law V (i)

**Both faults are repaired on `b1fa2792`. All three final runs passed.** Free and used sketches agree in all 28 interim and final pairs and all 60 shared selection cases. All 106 used readings stayed unchanged. No worker request was added.

Started Sat Dec 19 19:52:31 PST 2026. Resumed Sat Dec 19 23:08:33 PST 2026. Finished Sun Dec 20 00:41:42 PST 2026.

## Before and after

The full tables compare `f8af345b` with the repair, with labels and sentences side by side. Zero table cells needed a window.

**[Interim readings](/private/tmp/claude-501/s/283008210176/scratchpad/codex/freeread1/interim.tsv)** cover 14 routes, three subjects and two stages, giving 84 readings per build. The display and nested replies arrived first.

| Stage | Free sketch before → after | Used sketch before → after | Unused plane before → after |
|---|---|---|---|
| Support history held, 11 routes | 11 named a feature → 11 checking | 11 checking → same | 11 named a feature → 11 checking |
| No pending support history, 3 controls | 1 clean, 2 gone → same | Same | Same |
| History delivered, 14 routes | 5 clean, 5 gone, 4 waiting for Intersect → same | Same | Same |

**[Selection readings](/private/tmp/claude-501/s/283008210176/scratchpad/codex/freeread1/selection.tsv)** cover 18 openings and 180 clicks per build, including part headings and a second pass over failing rows. Counts show incorrect reasons before → after. The two-stock route from `main` was already among the six.

| Route | Free | Used | Unused plane |
|---|---|---|---|
| Fillet then Intersect | 6/10 → 0 | 0/13 → 0 | 7/10 → 0 |
| Shell then Intersect | 6/10 → 0 | 0/13 → 0 | 7/10 → 0 |
| Hole then Intersect | 6/10 → 0 | 0/13 → 0 | 7/10 → 0 |
| Fillet on first stock, Intersect on second | 0/12 → 0 | 0/15 → 0 | 0/12 → 0 |
| Intersect alone | 0/8 → 0 | 0/11 → 0 | 0/8 → 0 |
| Intersect then Fillet | 0/10 → 0 | 0/13 → 0 | 0/10 → 0 |
| **Total** | **18/60 → 0** | **0/78 → 0** | **21/60 → 0** |

All 63 `ch2_routes` readings matched the reviewer's file byte for byte. All 42 `jobs_at_opening` counts held. Restoring a support still triggered one refresh, its reply zero, and an unrelated omission zero.

## Changes from `f8af345b`

- `27447a62` · `app/src/combine.rs` checks supports against outstanding history requests. The waiting sentence takes the reason from the cause's history row and uses the display only when that row is absent.
- `2c9aefb3` · `app/src/editor_entry/tests/law_v.rs` asserts both tables and checks every row after selection. `app/src/editor_entry/tests.rs` shares the click helper with heading clicks.
- `b1fa2792` · `app/src/tests/sources.rs` records six synthetic tap references in the test helper file. The initial guard expected four and failed after the helper extraction.

## Take-outs

Each change was removed alone and restored. The other table passed each time.

**A removed** · `interim_read`

```text
thread 'editor_entry::tests::law_v::freeread::interim_read' (314790570) panicked at app/src/editor_entry/tests/law_v.rs:1273:9:
assertion `left == right` failed: ([Fillet], None) Free history held
  left: ("Sketch 1 (waiting for Fillet 1)", "Sketch 1 waits for Fillet 1, which failed: The face of Box 1 is 20 mm wide beside this edge. Two 200 mm fillets need 400 mm.")
 right: ("Sketch 1 (checking)", "Checking feature history")
```

**B removed** · `selection_read`

```text
thread 'editor_entry::tests::law_v::freeread::selection_read' (314793665) panicked at app/src/editor_entry/tests/law_v.rs:1273:9:
assertion `left == right` failed: ([Fillet, Intersect], None) Free Fillet 1 (failed)
  left: ("Sketch 1 (waiting for Intersect 1)", "Sketch 1 waits for Intersect 1, which failed: The face of Box 1 is 20 mm wide beside this edge. Two 200 mm fillets need 400 mm.")
 right: ("Sketch 1 (waiting for Intersect 1)", "Sketch 1 waits for Intersect 1, which failed: The intersection is empty because the bodies share no volume.")
```

## Runs

All Cargo runs used release, offline, four build jobs and four test threads, one run at a time.

| Run | Exit | Passed | Failed | Ignored |
|---|---:|---:|---:|---:|
| Baseline rest, jobs and refresh counts | 0 | 3 | 0 | 0 |
| Baseline expanded probes | 0 | 2 | 0 | 0 |
| Repair probes, rest and counts | 0 | 5 | 0 | 0 |
| New table tests | 0 | 2 | 0 | 0 |
| A removed | 101 | 1 | 1 | 0 |
| B removed | 101 | 1 | 1 | 0 |
| Initial guards | 101 | 42 | 1 | 0 |
| Initial `editor_entry::` | 0 | 43 | 0 | 0 |
| Interrupted `refresh::` | stopped | 98 logged | — | — |
| Final `refresh::` | 0 | 212 | 0 | 0 |
| Final seven guards | 0 | 43 | 0 | 0 |
| Final `editor_entry::` | 0 | 43 | 0 | 0 |

The architect stopped the first refresh run at 20:41 PST for machine load. Its log has 98 passes and no final result. The resumed runs used separate logs. The worktree is clean, `git diff --check f8af345b HEAD` passed, and all runs have ended.

## Not run

The sandbox excludes all demos and the real-window 1b free check before and after. The two 1b observations are marked “needs a window” for the third read. The model crate was unchanged, so its suite and `exact_profiles` were outside the required runs. No merge or push.
