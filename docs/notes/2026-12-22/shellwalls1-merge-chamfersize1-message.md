# `shellwalls1`: the merge with `chamfersize1`. The message to the engineer (Opus, by a resume), 2026-12-22 (decision N-674)

shellwalls1: round 5 is saved and in review; one merge is yours before the branch can go in: `chamfersize1` merges into `main` first and meets your head in five places of `mesh_engine.rs`.

It is 2026-12-22. Your report is on `main` as `docs/notes/2026-12-22/shellwalls1-round5-report-opus.md`. A fresh reviewer (review DJ) reads round 5 on a trial of `main` with `40d617b9`; what it finds comes to you on this branch. This message does not wait for it.

## The other side

`chamfersize1` round 9 is `566c0563` on the branch `chamfersize1`, reviewed and ruled clean for the merge (decision N-674). It goes into `main` when the node's run of its batch is in, before your branch. Its report: `docs/notes/2026-12-22/chamfersize1-round9-report-opus.md` on `main`. What it does in the file you share:

- **The chain** (decisions N-630, N-640, N-663). A recipe with a Chamfer whose exact build ends otherwise than by time is built by `chamfer_chain`: link 1 the exact body; link 2 the Chamfer cut at Size in triangles on the kernel's exact stock; link 3 the Chamfer as `main` built it (the rolling ball), taken only where that body is closed and agrees in single precision; link 4 the plain route from triangles. `chamfer_chain_entry`, `as_before_offered`, `exact_stock_preview`, `chain_reason`.
- **Fields on `MeshEngine`**: `exact_stock_chamfer`, `as_before_built`, `at_size_built`, `as_before_allowed`, and `forced_end` for tests only.
- **The Shell cache** `shells`: its value is `(Arc<TriMesh>, u64, [f64; 2])` on their side, `(Arc<TriMesh>, u64, FinishSpread)` on yours.
- **The Placed arm**: they move the kept kernel normals (`picks.kernel_normals`) by the placement; you count the move.
- **The Chamfer and Fillet arm**: on their side a Chamfer first asks for the exact stock and returns through the chain; on yours the blend's moves are counted and the step is checked.

`git merge-tree` of the two heads reports conflicts in exactly these five places of `crates/engine/src/mesh_engine.rs` and nowhere else in code.

## What to do

1. On `shellwalls1`: `git merge main` first (it has gained `workerfinal1` since your last merge, which changes `mesh_engine.rs` too and merges by itself), then `git merge chamfersize1`. Two merge commits, no rebase. `chamfersize1` holds `main` only up to `34a15111`.
2. Resolve the five places so that both sides hold. In particular:
   - the cache carries your `FinishSpread`; say what became of their two figures;
   - the Placed arm does both;
   - a Chamfer enters the chain where their side says, and **every link that cuts in triangles counts where it puts the body**, as your plain route does. Read links 2, 3 and 4 for every move to a frame and back, and for the Shell that follows a chained Chamfer (their side adds each link's allowance once; review DD's ledger is in `docs/notes/2026-12-22/review-dd-chamfersize1-second-read-report.md`, check 6).
3. The class gains a row per link: a Chamfer built through link 2, link 3 and link 4, sent out and brought back as your table does, against a hand figure. Red with the count taken out, or said why it cannot be.
4. Their tests and yours, all green on the merged head, none dropped: the engine's whole crate, the model's `chamfer_runs`, `shell_documents` and `shell_walls`, the app's `mass_properties::` and `export::` and the 25 guard filters, `tools/gate/volumes.sh`. If a test of theirs pins a figure your charge moves, or the other way round: the row, both figures, the truth by hand, and the change in a commit of its own.
5. Search the repository, `app/` and `demos/` included, for every figure that moves.

## Runs

As in round 5: `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one cargo command at a time; the app's count read in a call of its own before any run of the app's tests, and a start only on 0 or 1; an exact build with `MeshEngine::build_within` and 120 s of CPU.

## The report

As your last message: the merge commit and the head; what each of the five places holds now and why; the rows added and their take-outs; every run with its start from `date`, exit, counts and seconds; what you did not run; `git log --oneline --first-parent 40d617b9..HEAD`; `git status --short`; and that nothing of yours is still running.
