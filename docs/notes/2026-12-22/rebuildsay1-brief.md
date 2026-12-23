# `rebuildsay1`: the Rebuild button is counted at the width it is drawn with, it is offered where the exact worker failed, and the settle guard holds a fixed reason's words. The brief (the agy engineer of `propsrows1`, in the same conversation), 2026-12-22 (decisions N-687, N-700, N-717, N-101, N-103)

Your branch `propsrows1` is on `main` (`8931f031`, decision N-717): its review was clean and the whole run of its batch on the other machine was green. The review left one finding that did not hold the merge and a list of what the guards leave open (`notes/review-dp-propsrows1-report.md`: the finding at its head, sections 4 and 5). This round takes them, with one small thing a person has asked the panel to say since an earlier review. They were queued as `rebuildpad1`, `workersay1` and `settleguard2`.

## 1. The Rebuild button's width is the button's (`rebuildpad1`)

`app/src/readouts.rs` holds `REBUILD_PADDING_X: f64 = 12.0`, and the button's real padding comes from the platform's theme. The reviewer gave the button a padding of 5 a side in the template: every test passed, and the first frame then counts rows in a slot 2 points narrower than the one drawn.

- **Law:** the width the first frame counts with is the width the button is drawn with, whatever padding its template or the theme gives it. The figure is written in one place or read from the button.
- How is yours, within this: the platform's folder is not among your folders, so do not open it or search it (a refused read ends your run). What the reviewer read there is in its report: the theme gives the button a padding of `mspace_1` with `space_2` left and right. What the widget offers is what the app's code already calls and what the compiler accepts. If the padding cannot be read from the button that way, take the other way: the app's template states the padding, the count uses the same figure, and a test that reads `layout.rs` as text holds the two together.
- **A row that is red before:** a padding other than the theme's (5 a side, and 14), with a text in the band between the two widths, and the first frame equal to the settled one.
- Take-out: the constant put back, the row red.

## 2. Rebuild is offered where the exact worker failed (`workersay1`)

When the exact worker cannot be started, or stops, Properties reads "approximate: the exact worker could not start" (or "The display … worker stopped", "… panicked") with "about" figures and no Rebuild button. Rebuild from the row's menu or Ctrl+B tries again, and the panel does not say so.

- **Law:** beside these reasons the panel offers Rebuild, as it does beside time's two.
- **The interface.** The panel asks the engine one new question beside `Mesh::exact_given_up`: did the exact build end because its worker could not start or stopped (`Approximation::WorkerStart`, `Approximation::WorkerStopped`). `given_up()` and `gave_up_for_time()` are **not** widened: the engine and the app decide other things on them (`mesh_engine.rs` in four places, `app/src/finish.rs`, `app/src/patterns.rs`), and those stay as they are. No type from below the engine in `app/`.
- **The settle table follows.** Its five rows for the worker get their button, and a text beside a button has a narrower slot: give the table of what moves as it stands on your head (of the 82 outcomes, how many move no field, and each that does, by how many rows), for the changelog.
- **A test of what Rebuild does there:** the worker fails to start, the panel shows the button, the button is pressed, the build is asked again; and where the worker then starts, the body settles exact and the button goes.
- **Reported and not changed:** what the row in the tree and the status line show beside these reasons, and what a person sees when the worker fails with no preview to show (the refusals "The display … worker stopped" and "The display worker could not start: …"): is Rebuild offered there, and does the menu's Rebuild try again?
- Take-out: the new question answered `false`, the rows and the test red.

## 3. The settle guard, what it leaves open (`settleguard2`, tests only)

In this order; at the box's end what is not done is listed.

- **(a) A fixed reason's words in the table are the engine's.** Today only the key is compared: the reviewer reworded `Watchdog` to a much longer sentence and the guard stayed green, and the first-frame rows are counted on the table's own text. Each fixed reason's text is compared with what the engine says. Take-out: one reason reworded in the engine, red with its line.
- **(c) A literal finish detail or worker text,** and the facade's Fillet and Chamfer sentences that reach the panel as a finish detail. Take-out: one added, red.
- **(b) A reason built in a binding and wrapped afterwards.**
- **(d) A format whose new words are short.**
- **(e) A full-width text that is no Label, and a template declared outside `layout.rs`** (the wrap guard).

## Limits

- Laws 1 to 4 of the panel hold as they do on `main`. On a part whose texts fit, nothing moves by a pixel.
- Changed: `app/`, and the one question in `crates/engine`. Nothing under `vendor/` or `crates/model`.
- A figure of the table that changes is searched for in the whole repository, the demos and the changelog included, and each place is listed.

## Where you work

Your worktree, on a new branch, `rebuildsay1`, cut at `main` (`8931f031`), clean. `propsrows1` is unchanged.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in the environment of every cargo command, one at a time, in the foreground. Before a run of the app's tests, count the runs of them on the machine (`ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`); with two there, wait for one to end. Every loop in a probe has a bound.

- The app's `mass_properties::` module and `refresh::`.
- Every filter of the guard list `notes/app-source-guards.txt`.
- The engine's whole crate (the question is the engine's).
- In hidden windows: one part beside a reason of time's with its button as before, and, if a window can be made to lose its worker without touching anything outside your worktree and folder, the same part beside the worker's reason, each with a picture. If it cannot, say so: the test of item 2 stands for it.

A window is started only as `MAKEPAD_HIDE_WINDOWS=1 ./target/release/solid --remote <file.solid>` with a private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`, and ended with the remote client's `quit`; never `kill`. The `solid` binary has no `--help`: with it, alone or with a flag it does not know it opens a window on the owner's screen. Never press Open, Import STEP, Save As, Export STL or Export STEP, and never Save a document without a path. `patch` is an alias that fetches from the network in this shell: use `git apply`. A test takes its folder from `TempPlace`.

Three hours. At the box's end hand back what is built and proved, with what is left listed.

## The report

`report2.md` in the folder beside your prompt, and your last message the same text. First, in a paragraph: what each of the three is now. Then items 1 to 3, each take-out with its panic line, the table of what moves, every run with its start from `date`, exit, counts and seconds, every window opened and how it was ended, what you did not run and why, `git log --oneline 8931f031..HEAD`, `git status --short`, and that nothing of yours is still running.
