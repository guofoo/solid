Not clean: law P (b) is broken in one class. An opening sends a job that `546a5611` does not send (a cost: a visible wait). By N-101's letter I found no loss of work and no wrong part or number.

# Review BW: `gatefew1` stage 2, round 4, third read (`971f7e56`), 2026-12-18, 15:54 to 18:57

Opus reviewer, fresh; I wrote none of the code. Worktree `/Users/edwardtan/git/solid-new/.worktrees/new/trialD` at `971f7e56`.

The harness refused my write of `report.md` ("Subagents should return findings as text"), so this message is the only copy. Everything else is in `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-bw/`:
- scripts: `known.py`, `jobwin.py`, `takeout.py`, `tracebuild.py`, `runs.sh`, and the private test `bw.rs`;
- logs: `windows.log`, `batch1.out`, `batch2.out`, `batch3.out`, `jobwin.out`, `jobwin2.out`, `run-*.txt`, `out-*.txt` and `out-*.diff`, `ledger.tsv`, `runs.tsv`;
- every window's folder under `w/`, with its saved file, readings and frames.

I read every bar, field and row with `solid-remote <pid> ui json=1`, and read each typed field back before Return.

## Finding 1 (law P (b)): an unrelated failed feature makes the first Edit Sketch send a projection job

**Steps.**
1. Start from the guide (`docs/notes/2026-12-14/areawait1-handback-evidence/guide.solid.unchecked`).
2. Insert two items before Sketch 3:
   - Box 1: id 8, 5 × 5 × 5 at (150, 80, 0).
   - Fillet 1: id 9, source 8, radius 200, edges []. It fails on that box.
3. Set `next_id` to 10. Nothing follows the box: Sketch 3 follows Cut 1 (owner 5).
4. Open the file. Fillet 1 fails and is left out (omitted `[9]`).
5. Let the part settle, select Sketch 3, press Edit Sketch.

**What was shown.** The windows ran on traced builds: my head build with the submissions printed (`tracebin/`, diff `trace.diff`), and the earlier reviewer's `round3/old`, which is `546a5611` with the same print.
- **Head:** one more nested job at the press, `BW nested rev=2 ids=[6] plane=[(6, [5, 9])]`. The bar went "Checking support edges for Sketch 3. Esc cancels. Fillet 1 failed. …", then Pick.
- **`546a5611`:** no job, and Pick at once (`jobwin.out`).
- **A second opening on the head:** no job, Pick (`jobwin2.out`).
- **The same document with the fillet's radius at 1**, so it builds: no job on either build.
- **My private table** (`bw.rs`, `run-bw.txt`), by all six ways in:
  - "UnrelatedFails" sends (0 root, 1 nested) on every route and shows "Checking support edges for Sketch 3" first.
  - "UnrelatedHolds" sends (0, 0) and shows Pick, or "Point" for Hole.
  - "ChainFails" is the control, with the failing Fillet on the followed stock. It sends (0, 1), which is legitimate.

**What was saved.** Right. Every route opened checked, and `guide_edit` passed (22.5 mm, released, 3,600 mm³).

**What should have been.** Zero jobs and Pick at once, as on `546a5611`. Fillet 1 sits on a body that no followed edge is made from.

**Cause (read).**
- `app/src/combine.rs` `entry_projection_changed` compares stocks with `followed.ne(&now.stocks)`. `SketchSource`'s equality includes `omitted` (`crates/engine/src/face_plane.rs:49-52`).
- That key is the whole document's omission set: `Sources::with_omissions` sorts every omitted id (`crates/model/src/document/attachment.rs:25-29`).
- A recovery changes the omission set without changing the revision, so the planner sends nothing new. At the opening the key then differs for any feature left out anywhere.

**Reach.** The first Edit Sketch of each projected sketch, after opening a file with a failed feature outside the followed stock, and again after any later recovery. The engineer's 42 opening routes have no such document.

## Smaller things (not findings by N-101)

1. **The filter of followed owners is held by no test.** I removed the `.filter(|s| links.sources…)` in `entry_projection_changed`, and `jobs_at_opening` still passed: 42 cells, 0 red (`out-nofilter.txt`). The case it serves is an earlier submission that included pick candidates, such as the `[5, 9]` submission above. With the filter in place, the head's second opening sent nothing in the window. Cost only.
2. **The new fit rule in `app/src/refresh/tests/bar_fit.rs` refuses a correct bar when the reply has no space.** On a reply of one long multi-byte word, production showed "ÜÖÄ階段…二階第三階段改訂版. Edit Sketch cancelled". The judge panicked "lost the beginning of the reply", because it compares the first whitespace word (`run-bw.txt` lines 103, 168, 232). Any future test that writes such a status would go red falsely.
3. **When the reply's path is not the document's path, the reason gets cut.** At 483 points with the Selection or Tool end the bar showed `Could not save "/private/tmp/claude-501/…bw/w/step0 … revised/part.solid". Permission… Edit Sketch cancelled. The selection changed`. The real route would be a Save As to a new path that fails, which I could not run (Save As is forbidden here). A plain Save that fails keeps its reason at every width (below).
4. **A reply that is itself a row notice is now cut inside the notice.** At 483 points, with no receipt before it, the bar shows "Sketch 3: The edge … press Replace Reference… Edit Sketch cancelled". The direction "The rest is in Properties" is dropped when it does not fit (window `w/rrrr…next0 … after site measurement`, `later.json`). N-283 kept a row whole or left it out with that direction. Law E (c) lets the reply give way; the pointer to the rest is lost. Wording only.
5. **The middle cut counts characters, so it can split a grapheme** (an emoji joined by ZWJ, a combining accent), giving "…‍🔧é́". Cosmetic; nothing panicked.

## What held

**N-323's figure, six ways in, after the change upstream** (`batch1.out`). The ways are the toolbar, a double click on the row, a double click on the name, the sketch's menu, the feature's menu, and Hole's Edit points.
- **Guide, Extrude 1 from 20 to 22:**
  - Every route waited in the part with "Checking support edges for Sketch 3. Esc cancels".
  - Release Reference saved Point 2 at (22.5, −6) with Line 5 detached (`[[6, 7, 5]]`).
  - Dimension saved a `diameter_to_line` of 75.0.
  - Extrude 3 read "100 x 12 x 3 mm, volume 3600 mm3" on all ten routes that keep it (Hole replaces it).
- **Stair, Extrude 1 from 300 to 302:** 150.0 then 151.0 on five routes; −125/125 then −126/126 for Hole.

**BR's double click (law T).** At 760 and 1000 points, at the centre and 1 point below the top. The second press selected Cut 2 or Sketch 3 once, in the part. All four files are byte for byte the source.

**BS's Cmd-S then Escape.**
- Stair: "Saving ... Edit Sketch cancelled", then "Saved <path>. Edit Sketch cancelled", height 300.
- Guide: "Saved <path>. Edit Sketch cancelled", then the same with both edge notices, height 22.

**BS's cancel, recovery, ask again.** Escape or a selection, each with Release and with Dimension. All four saved (22.5, −6), 100 mm or Ø75, height 22, 3,600 mm³.

**BS's second read.**
- **Stair at 483 points:**
  - 181 characters: the whole path and "Edit Sketch cancelled".
  - 204 characters: "Saved /private/tmp/claude-501/s…/part.solid. Edit Sketch cancelled".
  - Both files unchanged.
- **Guide at 181:** the whole path and the end.
- **Guide at 204:** the save landed before Escape, so Escape retired it (the engineer saw the same). The bar then showed the notice and the end, and height 22 was saved.
- **The visible Box:** the second opening showed Pick and saved (22.5, −6), 100 mm released, 3,600 mm³. My first opening showed "Checking", but my script had pressed before the load's answer arrived. With the worker settled, both builds show Pick and send no job (`jobwin.out`, `boxfile`).

**Law E (c) with a failed Save.** Folder read-only, Edit Sketch, Cmd-S, Escape (`batch2.out`).
- At 483 points: `Could not save "/private/tmp/claude-501/s…/part.solid". Permission denied (os error 13). Edit Sketch cancelled`.
- At 600, 760, 1000 and 1320: the whole path, the reason and the end.
- The file was unchanged and the window stayed in the part. A person reads that the save failed and why.

**Odd names at 483 and 760.** A 113-character file name with no space, a multi-byte file name, and a multi-byte folder. Each bar showed the file's whole name and "Edit Sketch cancelled", and all six files were unchanged.

**My 39 replies through the fit.** 13 replies × the Escape, Selection and Tool ends, at five widths. There was no production panic, the end was whole every time, and no bar took more than 3 lines. The failure's reason was read every time except in item 3.

**Law P, the direction that makes a wrong part.**
- `SketchSource.revision` is the document's revision, which "increases on every change, including undo and redo" (`document.rs:1095`). So any edit asks again. Omissions are compared, and a rolled sketch returns early.
- A face sketch, which this comparison does not cover, still came out right:
  1. Box 1 under a failing Fillet, with a followed edge.
  2. Depth from 60 to 70.
  3. Edit Sketch, cancelled by Escape or by a selection.
  4. Recovery, ask again, Release Reference.
  - It saved (±40, 35) on the branch by three ways. `main` at `a975a274` opened at once and also saved 35.
- My "narrow" take-out saved −4.9999 and 1,620 mm³, so the tables catch that direction.

**Held input and an ended request** (stair, 1000 points).
- A drag held across the answer: "… Orbited view", still the part; Pick after the release.
- J held: the part until the key-up, then Pick.
- A press held in the view: the part. On release the click selects in the part ("Selected the side of Extrude 1 along Line 2. Edit Sketch cancelled. The selection changed"), and nothing opens.
- Escape, then the worker finishes: never inside in 10 reads.
- A wheel turn while waiting answers "… Zoomed view".

**21 files byte for byte:** 15 saved stair files, and 6 left unchanged by a failed save.

## Take-outs

Each ran in the private copy `copy/` with its own target, one at a time, and the files were compared back to the head afterwards.

| Take-out | Filter | Exit | Passed / failed | Seconds | Failing line |
| --- | --- | ---: | --- | ---: | --- |
| The end back through `cap_status` (engineer's) | `bs3_shown_end` | 101 | 0 / 1 | 12 | `bar_fit.rs:27`: cut inside the cancellation |
| Repaired only off 461 points (engineer's) | `reviewers_paths_as_shown` | 101 | 0 / 1 | 12 | `endings.rs:371`: four bars end "Edit…" or "after site…" |
| `57b146fa`'s whole-recipe comparison (engineer's) | `jobs_at_opening` | 101 | 0 / 1 | 687 | `jobs.rs:95`: (0, 1) against (0, 0); 18 of 42 red |
| Owners only (engineer's) | `jobs_at_opening` | 101 | 0 / 1 | 1529 | `reentry.rs:74`: saved −4.9999999999999964, volume 1620; 6 red |
| Mine: path not shortened in its middle | `every_end_as_shown reviewers_paths_as_shown` | 101 | 1 / 1 | 34 | `endings.rs:343`: 10 red at 483 (the 260-character path). `reviewers_paths_as_shown` passed because the word rule shortened the path |
| Mine: lost first row not handled | `every_end_as_shown bar_fit:: endings::` | 101 | 18 / 1 | 47 | `endings.rs:343`: 8 red ("Edit Sketch cancelled. There is more…") |
| Mine: filter of followed owners removed | `jobs_at_opening` | 0 | 2 / 0 | 616 | none; no test holds it (item 1) |

## What the tables prove

**The fitted variants (1,495).** Five ends × 19 replies × two orders give 190 cells. Each cell's sentence before the fit is written by hand. Its pieces are then refitted with substituted paths (60, 159, 181, 204, 260 characters) or row names (20, 118) at five widths.

What is checked on the fitted bar is a set of rules, not a hand-written text:
- the end appears once;
- the reply's first word comes first;
- "/part.solid" is there for a file, and "Tail" for a row name;
- at most 3 lines.

What it would not catch:
- a wrong or over-shortened middle;
- a path that is not the document's (item 3);
- any failure with its reason (no Save fails in the 19);
- finding 1.

**The opening routes (42).** Seven documents × six routes. Jobs are counted at the two submission calls, against hand counts: (0, 0), or (0, 1) for Followed. The first sentence must be Pick, Point or WAIT. Followed also runs the full edit (22.5, 3,600). It misses finding 1 and the owner filter.

**The re-entry matrix (900, and 900 with a second body).**
- The cells cross six routes × five answers × five ends × two retries × three deliveries.
- For Solved it checks hand figures: (22.5, −6), the 100 mm label, the snapshot after the first edit, Ø75 and 3,600.
- Free, Waiting, Lost and Rolled check only their state.
- It counts no job and reads no fitted bar.

**The change in `bar_fit.rs`.**
- **What it applies to:** only statuses that end in an entry end.
- **What it now asks for:**
  - the end somewhere in the bar;
  - the reply's first word first;
  - no whole row-form that fits;
  - at most 3 lines.
- **What it drops:** the old demand of a prefix ending in "…". For these statuses that rule was wrong: it had accepted the lost end of BS's finding.
- **Other statuses:** their checks are unchanged.
- **What it loosens:** the middle of the bar is no longer checked against the status as said, so a dropped or garbled middle would pass.
- **Where it is too strict:** a reply with no space (item 2).

## The changelog (the branch's entry) against the build

What I exercised matches the entry:
- you stay in the part and the bar names the sketch;
- zoom works while it waits;
- Escape cancels;
- a selection or another tool ends the request and says why;
- the save goes ahead with "Edit Sketch cancelled" beside its result;
- in a narrow window a long path shortens in the middle, and the file's name and the cancellation can be read;
- after a recovery, cancel and ask again, the rebuilt edges are checked;
- a click begun in the part stays the part's;
- 22.5 mm, 75 mm and 3,600 mm³.

The entry says nothing of finding 1. I did not replay its "Still open" items.

## Runs

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` exported for every run; seconds from `date`.

| Command | Exit | Passed | Failed | Ignored | Seconds |
| --- | ---: | ---: | ---: | ---: | ---: |
| `cargo build --release --offline -p solid -p solid-remote-client` (twice) | 0 | — | — | — | 1, 3 |
| `cargo test --release --offline -p solid --bin solid -- editor_entry::` | 0 | 32 | 0 | 0 | 3257 |
| `cargo test --release --offline -p solid --bin solid -- edit_gate::` | 0 | 21 | 0 | 0 | 1362 |
| `cargo test --release --offline -p solid -- fields::` | 0 | 53 | 0 | 0 | 124 |
| `cargo test --release --offline -p solid -- bar_answers:: bar_fit:: bar_history:: finish::reach_table:: tests::toolbar_wrap::` | 0 | 43 | 0 | 0 | 832 |
| `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 0 | 40 | 0 | 0 | 132 |
| `cargo test --release --offline -p solid-viewport` | 0 | 142 | 0 | 0 | 6 |
| `tools/gate/demos.sh demos/v0.3.sh demos/v0.12.sh demos/v0.22.sh demos/v0.31.sh demos/v0.33.sh demos/v0.34.sh` | 0 | 6 | 0 | — | 338 |
| Private copy: build of the traced binary | 0 | — | — | — | 268 |
| Private copy: `bw_`, first attempt (my own compile error) | 101 | — | — | — | 11 |
| Private copy: `bw_` | 0 | 2 | 0 | 0 | 1592 |
| Private copy: seven take-outs | see the take-outs table | | | | |

## Probes I did not run

- **In windows:** the followed stock moved or turned; a feature before it suppressed, rolled back, or deleted and undone; the stock rebuilt by Undo and Redo. For these I rely on the code reading of the revision, on BS's second-read windows, and on the engineer's tables, which were green in my `editor_entry::` run.
- **Stocks:** two followed stocks with one changed, beyond the Followed cell; a followed edge on a pattern's or a mirror's copy; a pickable body that becomes followed; a change made while a request waits, beyond the tables.
- **Listed and forbidden:** the named-edge Fillet or Shell refusal; a failed Save As (Save As is forbidden).
- **Breadth:** every font and width.
- **The architect's:** the app's whole crate, the volumes, every demo, and a merged head.

Six windows of my first failed-save attempt went wrong in my own script. I had made the window's own folder read-only, so the script could not write its readings. I redid them with a read-only subfolder.

## Windows and end state

- **72 hidden windows**, all on private copies with private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`:
  - 59 on the worktree's build;
  - 6 on my traced head build;
  - 5 on traced `546a5611` (the earlier reviewer's `round3/old`);
  - 2 on `main` at `a975a274` (the earlier reviewer's `main`).
- **Every window ended cleanly:** `windows.log` has 72 START lines and 72 QUIT lines with "exit 0 gone True". Each was ended with the remote client's `quit` and confirmed gone with `pgrep`. The demo gate handled its own windows.
- **Nothing of mine is still running.**
- **The worktree is clean:** `git status --short` is empty, at `971f7e56`. I made no commit anywhere.
