# repeatin1, stage 1 — Progress

- Started: `Fri Dec 18 22:23:53 PST 2026`
- Finished: `Fri Dec 18 22:49:33 PST 2026`
- Branch: `repeatin1` at `e787d107` (no source changed, nothing committed)

## Completed
- [x] Read review-bz report, probe (`review_bz_probe.rs`), `item5.py`, `item5-item5-branch.txt`, and `report2.md`
- [x] Read `Document::wrap_body`, `app/src/patterns.rs`, `exact/names.rs`, `repeat.rs`, `edge_match.rs`, `bindings.rs`, `exact.rs`, `exact/recipe.rs`, `delete_plan.rs`, `attachment.rs`
- [x] Part A: Built & ran `repeatin1_probe_ab.rs` (`table_a.tsv`, 1,428 cells; `table_a_special.tsv`, 16 cells) and `repeatin1_probe_derived.rs` (+5 derived-face depth cells -> 21 special cells, 1,449 total)
- [x] Part B: Audited `wrap_body` discovery, Undo/Redo/Save+Reopen/remove-alone (1,386/1,386 pass), and all app-side held picks / pending replies / selection / rollback
- [x] Part C: Built & ran `repeatin1_probe_cd.rs` (`table_c.tsv`), measuring Finding 1 across all nested states + single/chain/seed-suppressed/keep-false/partial-merge/hole-repeat cases
- [x] Part D: Built & ran `repeatin1_probe_cd.rs` (`table_d.tsv`), proving T3 (raw engine only; obsolete under Finding 1), T4 (no document body while callers pre-resolve; contract mismatch in `edge_match`), and T5 (decides real drafted-extrude documents on `Chamfer` and `UpToFace`)
- [x] Part E: Audited `git diff main...copysay1 -- crates/model crates/engine` for every overlap with recommended changes
- [x] Archived all probe sources to report folder and cleaned worktree (`git status --short` empty)
- [x] Wrote `report3.md`
