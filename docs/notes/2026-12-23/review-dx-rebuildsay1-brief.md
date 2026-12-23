# Review DX: `rebuildsay1` (`20f88467`) on the batch in front: the Rebuild button beside a worker failure, its width read from the button, and the guards that hold every reason. The brief (Opus), 2026-12-23 (decisions N-687, N-718, N-101, N-103, N-342, N-590)

You review code you did not write. You change no product code and commit nothing: you write probes, tables and a report. Your first line is the verdict, "Clean" or "Not clean". A review is clean when it confirms no loss of work and no wrong part or number. A fault that the base has too, the same, is listed apart and is not a finding against the branch.

Two hours. Do the items in their order; what the time does not reach is listed at the end as not run.

## What it is

Two commits by an agy engineer on `main`'s code of yesterday evening (`8931f031`), seven files: `crates/engine/src/approximation.rs`, `crates/engine/src/display_worker.rs`, `app/src/combine.rs`, `app/src/readouts.rs`, `app/src/tests/new_features.rs`, `app/src/mass_properties/settle.rs`, `app/src/mass_properties/wrap.rs`. Its report is `docs/notes/2026-12-23/rebuildsay1-report-agy.md` in the shared checkout (`/Users/edwardtan/git/solid-new`), with its brief `docs/notes/2026-12-22/rebuildsay1-brief.md` and the two reviews it follows (`docs/notes/2026-12-22/review-dp-propsrows1-report.md`, and the decisions N-687 and N-718 in `docs/DECISIONS.md`). Read the report first; it says three things:

1. **`rebuildpad1`.** On the first frame the Properties panel counted the Rebuild button's width from a constant padding of 12. It now reads the padding, the walk and the row's spacing from the live widgets (`ReadoutBox::rebuild_width_now`), so the first frame equals the third under any padding.
2. **`workersay1`.** Where the exact worker could not start, or stopped, the body is approximate and Properties offered no Rebuild. The engine now answers `Mesh::exact_worker_failed()`, and `panel_rebuild_target` offers the button for it. Pressing it starts the build again without editing the document. The engine gained two hidden test hooks on `DisplayWorker` (`fail_next_exact_start`, `panic_next_exact_stage`).
3. **`settleguard2`**, tests only: five gaps in the guards that hold every approximation reason and every full-width text of the panel in a table (reasons compared verbatim; literal `FinishDetail` and `WorkerStopped`, the fallback and the facade's fifteen Fillet and Chamfer sentences; a reason built in a binding; short words in a format; text widgets other than `Label` and templates declared outside `layout.rs`). The table is now 97 outcomes and 1,476 rows.

## Where you work

- The trial: `/Users/edwardtan/git/solid-new/.worktrees/new/reviewQm`, detached at `45128299`: the batch `ready22s` (`28e2667e`, on the node now) with the branch's seven files carried whole. Build and run here.
- The base: `/Users/edwardtan/git/solid-new/.worktrees/new/trialB`, detached at `28e2667e`, for anything you compare against.
- Your folder: `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dx/`. Probes, tables, logs and pictures go there. The common rules are `/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`: read them first.
- The engineer's folder, to read: `/private/tmp/claude-501/s/283008210176/scratchpad/agy/propsrows1/` (`run_windows2.py`, `win/`).

## Asked, in this order

1. **First run, on the trial:** the guards of `docs/notes/2026-12-20/app-source-guards.txt` and the app's `mass_properties::`, then `tests::new_features::`. The guards read the facade's sentences, and the batch changed the facade since the branch was cut: a red guard here is a finding about the join, and you say which sentence.
2. **The engineer's take-outs, done again** (N-103), each alone, one panic line each, restored, green: the constant padding back; `exact_worker_failed` false; and its six of item 3 (a reworded fixed reason, a literal `FinishDetail` and `WorkerStopped`, a new facade sentence, a reason in a binding, a format with short words, a `Markdown` and an outside template).
3. **One step to the side of each.**
   - *The width:* a padding of 0 and of 30; a fixed width on the button; a margin; a label that is not "Rebuild" in length. Is the first frame the third? Does `rebuild_width_now` run on every draw or once, and what does it cost in counts (no clock)?
   - *The button:* Rebuild pressed while the build is pending; on a rolled-back document; a second failure after the press; Undo and Redo after it; that the document's revision and its saved state do not change by the press. The engineer reports, and did not change, that a worker failure with **no preview** leaves the item failed with no button in Properties, while the row's menu and Ctrl+B do build again: confirm it or correct it, since it goes into the changelog as written.
   - *The guards:* a new variant of `Approximation`; a reason made in another file of the engine; a facade sentence in a function the scan does not name; a sentence that differs from its row by one word after a `{}`; a text widget of a kind the list does not have; a template in `property_scroll` that is not full width. Which of these does a guard catch, and which not? One not caught is a finding only if a person would then see a panel move that the table says stands still.
4. **The table against the panel:** three of the fifteen new `FinishDetail` rows made with app commands on real documents, if a document reaches them: the sentence a person reads against the row's text, and the rows it takes against the row's count. If no document reaches one, say so.
5. **The two hooks** on `DisplayWorker`: who can call them (the app's production code, the remote, a document), what they change when nobody calls them, and whether the engine's own tests could have held the same thing without a public function. Listed for the architect to rule; not a finding by itself.
6. **Windows, hidden:** the engineer's two (the watchdog's sentence beside the button; the ordinary body) at window widths 483, 1320 and 1600, the first frame against the settled one; Rebuild pressed with the remote's click, the build seen to start again and the panel seen to settle. The engineer could not fail the worker in a real window without a limit that reaches beyond the app; if you see a way that touches nothing outside the app's own process, use it, otherwise leave it and say so.
7. **For the changelog:** what a person sees that changed, in two sentences, and what is still open (the failed item with no button).

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time. Before each run of the app's tests count the runs on the machine, in a call of its own: `ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`. With two there, wait and count again two minutes later; never a third. Before a long run read `uptime` (the five- and fifteen-minute averages under 18) and `top -l 3 -n 0 -s 2` (a third of the CPU idle). The app's `refresh::` took the engineer 77 minutes here and passed (253); it is left to the node's whole run of the batch unless a finding sends you there. The engine: `approximation` and `display_worker` by filter.

A window is started only hidden (`MAKEPAD_HIDE_WINDOWS=1`), with `--remote`, a file path, and private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` under your folder, and ended with the remote client's `quit`, never a kill. The binary has no `--help`: `solid --help`, `solid` alone or an unknown flag opens a real window on the owner's screen. Never press Open, Import STEP, Save As, Export STL or Export STEP, and never Save a document that has no path. A saved document in your folder is named `.solid.unchecked`. No window script under `timeout`.

## The report

Your last message, whole, since it is the only copy. First line the verdict. Then the findings, each with the document or the probe that shows it, what the trial does, what the base does, and whether a person reaches it with app commands. Then items 1 to 7 in order with their tables as files in your folder and named, every run with its start from `date`, the count before it, exit, counts and seconds, every window with how it was ended, the probes you did not run and why, `git status --short` of both worktrees, and that nothing of yours is still running.
