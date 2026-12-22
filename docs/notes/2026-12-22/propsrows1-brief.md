# `propsrows1`: the Properties panel grows by the rows a text needs and no more, and its tables hold every reason. The brief (an agy engineer), 2026-12-22 (decisions N-650, N-676, N-680, N-684)

You are an engineer on Solid, a CAD application in Rust on Makepad (`AGENTS.md`, `docs/ARCHITECTURE.md`). This is a repair of five things a reviewer found in the Properties panel's layout after its last change. None loses work or shows a wrong number; two are a row of blank space, three are tests that do not hold what they say.

## What is there

The panel's readouts are laid out by `ReadoutBox` (`app/src/readouts.rs`). Four laws were given for it and hold in review (`notes/propswrap1-round2-message.md`, laws 1 to 4): where a text fits its slot the panel is as before to the pixel; a slot grows only when its text does not fit, and by whole rows; a settle moves nothing for a body whose texts fit; for a body whose texts do not fit, a slot does not shrink while the same item stays selected, so a settle only grows the panel, once.

Two tables hold them: the settles (`app/src/mass_properties/settle.rs`, `SETTLE_OUTCOMES`, 825 rows) and the wraps (`app/src/mass_properties/wrap.rs`, 108 cells), each with a guard that reads the sources.

The reviewer's report is `notes/review-di-propswrap1-report.md`: its first section has the five, with files, lines and figures; section 8 has every settle that still moves a field.

## What is asked

1. **The first frame is the settled one.** A slot's rows are counted on the widths the panel is drawn with, from the first frame it is shown.
   - The Rebuild button is taken as 64 wide before it has been drawn and is 58.2: the first reason shown beside it in a session takes a row more than it needs (five where four do), and the hold keeps it.
   - The box's insets start at 3 and are 0 once drawn: a text whose width falls in those 3 points can take a row it does not need.
   - Law 4 stands: the repair is not to let the slot shrink a frame later. Show both in the settle table as rows that are red before: the first Rebuild of a new `App` beside the seven-line reason, and a text in the three-point band on the first click.
2. **Every reason the engine can hand the panel is in the settle table, wherever its words are written.** Two that app commands make are missing: a Shell's wall thicker than a round beside it (four rows: a 40 × 32 × 20 Box, Fillet 3 on all edges, Shell 4 with the bottom open) and a wall just over it (six rows: an 80 × 30 × 80 Box, Fillet 1, Shell 1.2). They come through the engine as an explained approximation whose words are written below it, where the guard does not read.
   - The two go in as rows made of those documents.
   - The guard is made to see the class: a reason added where these are written turns it red. How it sees them is yours (the app reaches geometry only through the engine: no type from below it in `app/`; reading a source file as text in a test is allowed).
   - Take-out: a new reason added there, the guard red with its line.
   - **The Chamfer chain's sentences** (added 2026-12-22, decisions N-680 f and N-684 b; they are on `main` once `chamfersize1` is in, and you start on a `main` that has it). The engine composes them in `crates/engine/src/mesh_engine.rs`: "The exact body was not taken (<the reason>), so <what was built>.", one for every reason the chain takes and every link that built. A composed sentence is no literal, so the guard does not see it. Every composed sentence a document can show gets its row, made of a document (one is `by-hand-13-a-shaft.solid` with its Linear Pattern's spacing typed to 5, the case of `refresh::tests::approx1::table_shaft_pattern_at_5`), and the guard is made to see a new link's or a new reason's sentence. Take-out: a link's sentence changed in the engine, the guard red with its line.
   - **The wording, for a ruling.** On the shaft it is the Pattern that the kernel could not verify, and the sentence names the Chamfer alone: true, and a person may take the Chamfer for the cause. Say in the report what the engine knows where the sentence is composed: can it name the feature that ended the exact build? Change no words of the engine's: the wording is ruled on your report.
   - **The guard reads the whole of each file** (added 2026-12-22, review DL's O2, `review-dl-propswrap1-r3-report-opus.md`). Today it cuts each engine file at its first `#[cfg(test)]` (`settle.rs`, `text.split("#[cfg(test)]").next()`), and that marker can stand on a field or an item: it reads 44 lines of `display_worker.rs`'s 617 and 91 of `mesh_engine.rs`'s 2754. Nothing is hidden today (37 literal reasons, all in the table). It is made to read every line that is not inside a test item. Take-out: a literal reason added after such a marker, the guard red with its line.
   - **The worker's texts** (review DL's O1 and O3). Of the four rows for a worker that stopped, the guard holds one: it asks for a row keyed with each variant's name and reads neither `on_exit`'s callers nor the worker's `Exit`. They are composed texts, as the chain's are: the same guard sees a third name or a third word. The refusals the same code makes when there is no preview ("The display … worker stopped" or "panicked"; "The display worker could not start: …") are held by one short row: say whether each needs its own.
3. **Law 3's rows hold the place, not only that nothing moved.** Today each asserts that a field's top is the same before and after the settle; with the call that puts the selected item back taken out of `refresh.rs` (`inner.set_item(self.s.props_item)`), all 825 still pass, and only a later check catches it. Each row of law 3 also asserts where the field is, against the figure of a panel never grown. Take-out: that call removed, the rows red.
4. **The wrap guard sees a label that takes its width from a template.** The reviewer's probe (section 7 of the report: a `let` template with `width: Fill`, instanced in `property_scroll`) passes it today. Take-out: that probe red.
5. **What still moves, said again.** After 1 to 4, the table of section 8 as it stands on your tree: each settle, how made, by how many rows. I put it in the changelog.

## Limits

- Laws 1 to 4 hold as they do now: the reviewer's 162 pixel comparisons on ordinary parts stay at no difference (the four parts and the window size are in the round-2 message).
- No change outside `app/`. Nothing under `vendor/`, `crates/engine` or `crates/model`.
- Not yours: making the nine settles of section 8 move nothing. They are listed, not repaired.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in the environment of every cargo command, one at a time, in the foreground. Before a run of the app's tests, count the runs of them on the machine (`ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`); with two there, wait for one to end.

- The app's `mass_properties::` module.
- Every filter of the guard list `notes/app-source-guards.txt`.
- In hidden windows: the two Shell documents of item 2 and the first Rebuild of item 1, each with a picture before and after the settle.

A window is started only as `MAKEPAD_HIDE_WINDOWS=1 ./target/release/solid --remote <file.solid>` with a private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`, and ended with the remote client's `quit`; never `kill`. The `solid` binary has no `--help`: with it, alone or with a flag it does not know it opens a window on the owner's screen. Never press Open, Import STEP, Save As, Export STL or Export STEP, and never Save a document without a path. `patch` is an alias that fetches from the network in this shell: use `git apply`. A test takes its folder from `TempPlace`.

## The report

`report.md` in the folder beside your prompt, and your last message the same text. First, in a paragraph: what each of the five is now. Then items 1 to 5, each take-out with its panic line, every run with its start from `date`, exit, counts and seconds, every window opened and how it was ended, what you did not run and why, `git log --oneline main..HEAD`, `git status --short`, and that nothing of yours is still running.
