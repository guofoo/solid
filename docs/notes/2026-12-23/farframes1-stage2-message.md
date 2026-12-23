# `farframes1`, stage 2: the world has an edge (law W), and within it every Boolean on triangles is made where the stock is. To the same engineer (agy), 2026-12-23 (decisions N-681, N-701, N-741, N-676, N-103, N-635, N-551)

Your report is saved as `docs/notes/2026-12-23/farframes1-stage1-report-agy.md` on `main`, with your tables beside it. The list is the code's, the table is a test, and review DJ's four findings and review DQ's note reproduce to the digit. Decision N-741 is my reading: read that row first, in the decisions file of your notes folder.

## Ruled (decision N-741)

Your table settles what kind of fault this is. At or within 100,000,000 mm of the origin, which is as far as a sketch may reach (`check_coordinate`, `crates/engine/src/sketch.rs`), it has **one** wrong part, on both routes (the stock that spans the origin, review DJ's step 6), and no figure outside its step (my count over your `table_solid_cells.tsv`: 361 within, 27 refused, 2 wrong part). Every other wrong part and every figure outside its step stands beyond that, at 335 km to 10,000 km and more, where only a Position, a Mirror's offset or a Pattern's spacing can put a body. Your plan repairs those in five groups, each a change to how figures are counted near the origin too. That is not taken. Instead:

**Law W: the world has an edge.**

1. **No body is built with any part of it more than 100,000,000 mm from the origin on any axis.** One number, the sketch's own, in one place that both use.
2. **It is asked of every body the recipe makes on the way, not of the result alone.** A body moved beyond the edge and brought back is refused where it stood beyond: your out-and-back rows.
3. **One sentence, for a person**, the same on both routes and for every kind of feature: "No part may be more than 100000000 mm from the origin. Move it closer." If the code already has better words for this, propose them; one sentence either way.
4. **No work is lost.** The document keeps the feature and the value typed. The window shows what it shows for any feature that does not build. Undo, or a nearer value, recovers. A document saved with a body beyond the edge opens; that body is refused with the sentence; saving again changes nothing in the file.
5. **Within the edge nothing moves, to the bit.**

**And within the edge, law 1 by the list** (N-676 d: a Boolean on triangles is made where the stock is):

6. **Every Boolean on triangles that the engine asks of the platform goes through the stock's frame and the check** (`boolean_in_stock_frame`, `check_boolean`). The Rib's and the Pattern's do not today. The class is held by the code: a direct call outside that one function fails a test or does not compile, as your table does for a new variant.
7. **The stock that spans the origin** (review DJ's step 6: a Cut that leaves a 0.05 mm wall at the far end of a stock reaching from the origin to the edge erases the wall without a word): the frame is taken from where the tool meets the stock, not skipped because the stock's box holds the origin. The wall is written at its figure by hand, or the Cut is refused. Never erased silently.

Not taken now: the count's new arms for the exact Boolean, Extrude, Revolve and Loft (your groups 1 and 2), the Sweep's and the Loft's frames (3), the far bore's facets (5) and the display's single precision (6). Beyond the edge they have nothing left to answer. If a cell within the edge still needs one of them after 1 to 7, that cell says so (item 5 below).

## Asked, in this order

0. **Join `main`** (`git merge main`) if it has moved in code since your branch was cut; say what moved.
1. **Law W**, thin, as commits of the engine alone, then the tests. Where the edge can be known from the recipe before a body is built (a Position, a Mirror's offset, a Pattern's reach), it is refused before the build; otherwise from the bounds of what was built.
2. **Your table moves with it.** Every cell beyond the edge, for all 31 variants of `Solid` on both routes, expects law W's refusal in its one sentence; the lists of known faults lose every such cell. The cells at the edge itself (99,900,000 and 100,000,000 mm) say which side each is on, and why. The cells of the six kernel operations the engine does not emit stay as measurements of the kernel and are marked as not reachable from a document. **And the inside is made dense:** every row gets cells at 10,000,000, 50,000,000 and 90,000,000 mm in every way of being far that it has, since within the edge is where a person works; your table has 18 cells between 1 km and the edge today. A cell there that is refused or outside its step is named in item 5.
3. **Law 1 by the list** (rules 6 and 7), as commits of their own, each with its rows in the table and a row of a document a person makes: a Rib and a Pattern on triangles 50 km and 99 km out at their figures by hand; the 0.05 mm wall at the far end of the long stock.
4. **Tests that stood beyond the edge.** Every test of the engine, the model and the app that builds a body beyond the edge and asserted a figure there: listed by file and name with what it asserted. Its rows beyond the edge move to the refusal. If no row of it within the edge holds the same law, a row at 90,000,000 mm is added that does, at its figure by hand. No assertion is dropped without a line in the list.
5. **What is left within the edge.** After 1 to 3: every cell of the table within the edge that is not within its step (refused, outside its step or a wrong part), named, with its cause and the smallest change that would repair it. Your table has 27 refused there today: say of each kind whether the refusal is by design on that route (a feature that needs an exact body, asked of triangles) or a far fault that begins before the edge (the cells at 100,000,000 mm on the exact route). And say from what distance the exact route hands a body to triangles because the display's bounds are held in single precision, and what a person then reads.
6. **Tracked parts and demos.** Every body of every tracked part and of every demo's documents stands within the edge: or the part is named first in your report and left as it is.
7. **Take-outs** (N-103), each alone, one panic line each, restored, green: the edge's check on a body on the way; the check from the recipe; the Rib's frame; the Pattern's frame; the origin-spanning frame.
8. **Nothing within the edge moves:** every tracked part's roots on `main` and on the branch on both routes (route, volume, area, centre, steps, sentence), the same to the bit or each listed; `tools/gate/volumes.sh`; the cost in CPU of the check on twenty tracked parts.
9. **What a person sees.** In a hidden window on the branch's build: a block, its Position typed to 1e9 in X (the tree, the status bar and the Properties lines word for word; a picture); Undo; the Position typed to 90,000,000 (built, and what Properties writes). The same document opened on `main`'s build: what `main` showed.
10. **Words for the changelog**: three sentences for a person, with the distance in km.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time, in the foreground. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. Every probe has a bound on every loop and a CPU limit, and keeps to four threads.

- The engine's whole crate.
- The model: every test binary you touched, whole; `shell_documents`, `shell_walls`, `shell_mitres`, `chamfer_runs` and `every_tracked_part_round_trips`. The model's whole crate is left to the node's run, but run every binary of it that item 4 names.
- The app, because the branch changes what the engine answers (N-635): `mass_properties::`, `export::`, and the filters of the guard list in your notes folder (`app-source-guards.txt`). Before each run of the app's tests, in a step of its own: `ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`. With two there, count again two minutes later; never start a third.
- The window of item 9: hidden (`MAKEPAD_HIDE_WINDOWS=1`), with `--remote`, a file path and private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` under your folder, ended with the remote client's `quit`, never a kill. The binary has no `--help`: `solid --help`, `solid` alone or an unknown flag opens a real window on the owner's screen. Never press Open, Import STEP, Save As, Export STL or Export STEP, and never Save a document that has no path: each opens a dialog on the owner's screen.

Four hours. What the time does not reach is listed as not run.

## The report

`report2.md` in your folder, written as you go. First line: how many cells of the table within the edge are not within their step after this stage, and whether any tracked part stands beyond the edge. Then items 0 to 10 in order, each table as a file in your folder and named; every run with its start from `date` (this machine's time), the count before a run of the app's tests, exit, counts and seconds; what you did not run and why; the list of files changed over `main`, with the guards for those under `crates/engine/tests`, `crates/model/tests` and `app/` (N-551); the branch's head; `git status --short`; and that nothing of yours is still running.
