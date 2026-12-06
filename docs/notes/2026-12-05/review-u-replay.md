Clean

No loss of work, no wrong part or number, nothing a saved file loses or changes, and no
figure in a sentence that is not the body's. The runs are green. One new sentence carries
the kernel's raw engineering status (finding 1). That is a short repair; it does not hold
the merge.

# Review U, the replay: `fillet2` at 19eaec7f (Claude reviewer, read-only)

Worktree `.worktrees/reviewA` detached at `19eaec7f`, built (exit 0). Private copy
`reviewU/copy` = `git archive 19eaec7f` with its own target (`reviewU/target-copy`); its
product files were compared with the worktree's after every take-out (`cmp`, all equal).
Frozen builds: `main-bin-b9f1f85e` (main with kernel2) and `main-bin` (the last release's
reader). Work in `reviewU/replay/`: driver `drv.py`, `start.sh`, probe logs, parts, `hair/`,
`rf/`. Nothing in the product edited or committed. Every app I started was stopped with
`quit` and `pgrep` showed none left.

## Findings, worst first

1. **CONFIRMED (window and test), new with this branch: a refusal now ends with the
   kernel's raw engineering status.** `finish_refusal::refusal` passes the facade's
   message whole, so the window says, for example (hair file `hair/across-1e-8.solid`,
   the designer's resized lever with the boss's centre fixed 1e-8 mm across the web):
   "The exact kernel reports that the 3 mm fillet does not fit: a face beside the selected
   edges is 0.000597 mm wide, narrower than that (a smaller size, or more material beside
   the edge) (Fillet Corner Error: Corner Edge Computation Failure)." The same tail
   "(Fillet Corner Error: Unable to Compute Geometry)" ends the refusal on a boss on a
   sloping face and on a boss on a round face (`replay/review_u2.log`). The first round's
   `boss_fillet.rs` stripped that parenthesis on purpose ("The facade includes its
   engineering status in parentheses"); the new function does not. Short repair: strip the
   trailing " (…)" status as before. `main` shows its old triangle sentence in those
   places ("…is 0.002 mm") instead. Not merge-holding by the brief's test (the figures in
   it are true, below), but it is the "sentence that is not words a designer can act on"
   the brief asked for.
2. **"1007" not reproduced.** Five offsets of the boss's centre on the window (across
   1e-8, 1e-7, 1e-6; along 1e-8, 1e-7 — files in `replay/hair/`) all gave finding 1's
   sentence, with widths 0.000597, 0.001894, 0.00599, 0.000161, 0.000534 mm (the sliver
   the offset makes, about sqrt(2·18·δ): 0.000600 for 1e-8, 0.001897 for 1e-7; the
   figure is the facade's, not checked against a hand figure to 1e-6). The hair cases are
   N-117/N-119's, listed in the changelog.
3. **CONFIRMED (window), the same on `main` (b9f1f85e), not this branch: the small boss
   drops out when the large boss is resized to 17.125.** On a copy of
   `lever-changed.solid`: Sketch 1 Radius 18 → 17.125, then Sketch 2 Diameter 36 →
   34.25: "Sketch 3 (failed)", "Extrude 3 (waiting for Sketch 3)", "Union 2 (waiting for
   Sketch 3)", "Hole 2 (failed)": "Sketch 3: Extrude 1 edge (Arc 2 / top) is gone. Edit the
   sketch to replace or release the reference." Cut 1 reads 29472.409, 100π under the hand
   figure with the small boss (29786.568). Both builds do it (`b-s3`, `mainK-s3`); the
   hair files show it too. Rows say so; it is not silent. Cause not traced.
4. **Low, the record.** The changelog says a boss on a sloping face "gives no measured
   width"; the row gives the kernel's measured width ("…a face beside the selected edges
   is 1.041232 mm wide…", true: 7 − (5 + 5 sin10°)/cos10° = 1.041232). And it says "1007"
   can show by reading, not seen; I could not make it show either.
5. **Low, both builds.** Selecting a failed Fillet row adds "Press Use Pick, then click the
   new edges…" after a refusal that is about the wall's height, where re-picking does
   not help. `main` the same.
6. **For whoever merges second (version 43).** This branch refuses version 43 in its own
   words: "This version of Solid does not read file version 43. Update Solid to open it."
   (`v43.solid`, file untouched). `main`'s reader (b9f1f85e) refuses it as newer: "…file
   version 43; this version of Solid reads up to version 42…". When `trim2` (writing 43)
   merges, the reader's 43 line here must become a real reader; until then each branch's
   build refuses the other's new files in its own words.
7. **Not this branch, pre-existing (both `main` builds give the same):** STEP export of my
   first-round lever (`rf/lever-firstround.solid`) exits 1, "Nothing of it was written"
   ("tessellating face 10: 128 of 255 boundary edges did not survive triangulation"); the
   enclosure's STEP (byte-identical to `main`'s) reads back through `Document::from_step`
   at 77,973.774 against the body's 78,875.077 (SUSPECTED: the reader, not traced).

## My seven findings on the new head

1. Triangle figure (R0.999 on the 1 mm step "0.012 mm"; rounded rim "0.011 mm"): **gone.**
   R0.999 now builds, 24,137.741275 (hand 24,137.741337, −6e-5); rounded rim: "The wall
   of Extrude 3 is 1.5 mm high beside this edge. A 3 mm fillet needs 3 mm." (true, 3 − 1.5).
2. A branch-saved file read by the last build with picks lost: **changed** to a refusal by
   version: both frozen builds say "This document was saved by a newer version of Solid
   (file version 44; this version of Solid reads up to version 42). Update Solid to open
   it."; the file on disk is untouched (`cmp`). The window then reads "Untitled".
3. Intermediate "gone" (web R18, boss Ø30): **gone.** The branch keeps what `main` keeps
   ("Picked: 2 edges, 127.265 mm"), then 3 at Ø36.
4. "…cannot close a corner where the selected edges meet": **gone** (the corner builds);
   what the kernel still refuses now reads as finding 1.
5. Known problem narrower than the fault: **gone.** R1 to R4 build at boss 17.125, 17.5 and
   18 (test, 12 levers; window R1–R4 at 18 and R4 at 17.125).
6. Outward-facing test held by nothing: **gone** (the code went with `boss_fillet.rs`).
7. Closed junction, cone, two bosses: **gone.** "The face of Extrude 1 is 1 mm wide beside
   this edge. A 3 mm fillet needs 3 mm." (ledge 1.000); conical boss "0.962375 mm wide …
   needs 2.748994 mm" (hand 11·tan5° = 0.962375; 3/tan42.5° = 2.748994); two bosses: "The
   wall of Extrude 2 is 2 mm high…" (names the boss).

## Ruling A

- Every figure I read on my shapes equals the hand figure to 1e-6 mm: 1, 1.5, 2, 2.999,
  1 (ledge), 0.962375 and 2.748994 (cone), 1.00382 and 3.273926 (wider cone, 1/cos5°,
  3/tan42.5°), chamfer "1 mm high … 3 mm", pocket floor "2 mm wide", pocket with a rounded
  corner "The wall of Fillet 1 is 2 mm high", boss on a sloping face 1.041232 (hand
  1.0412320), boss on a round face 1 (hand 21 − 20). `replay/review_u.log`, `review_u2.log`.
- One step to the side: sloping face (the engine gives no figure; the kernel's sentence
  gives a true one, finding 4), round face (kernel's, true), pocket floor with a rounded
  corner (true), chamfer where a fillet was tried (true), two bosses (named). Not run: an
  oval boss, a rib's foot.
- Facade against the engine's section: no shape found where they disagree (none of mine
  reached a figure from the engine that differed from my hand figure); not searched
  further.
- `widths::open` red at `1246fd28`: the table's expectations did not change between
  `1246fd28` and `19eaec7f` (`git diff` of `widths.rs` is empty); the green comes from the
  kernel building (kernel2). The only loosened expectations are in `lever_fillet.rs`: the
  lever's filleted volume 0.001 → 0.01 (`LEVER_VOLUME_TOLERANCE`, N-119) and the off-list
  refusal check "exact kernel"+"corner" → starts with "The exact kernel reports that ".
- Mesh measure put back (finish.rs's old sentence, the exact width off): 9 tests fail
  (`replay/out-A-out.log`): every shape test 8 of 24 cells (7 shapes, 56 of 168), the
  two-boss test and the two-pick plate test.

## Ruling B

- Lever saved by the branch with split-junction picks (`designer-resized-branch.solid`,
  version 44): both frozen builds refuse it (words above), file untouched.
- Parts with fillets and no such pick: `enclosure.solid` (named picks, v29) and
  `samples/bracket.solid` (point picks, v10), opened, edited and undone, saved: branch bytes
  equal `main`'s (`cmp`), versions unchanged.
- First-round files (v41 with first-round names): opened by the branch, all 3 picks kept;
  saved without an edit, the same bytes; after an edit, version 44 with `split_junction`
  on both large picks. Saved before the exact build ended (edit made while "checking exact
  geometry"): version 41, names as they were, no marker; reopened, 3 edges kept ("Picked: 3
  edges"). No pick lost.
- Version 43: finding 6.
- B out (no marker, no version 44): `branch_saved_picks_against_the_frozen_reader` "32 of
  48 saved files differ from those the frozen reader opened" and the upgrade test fails
  (`out-B-out.log`). The table holds B by a fingerprint of the saved bytes against a
  record, not by running the old reader again; I replayed the reader on the window (above).

## Ruling C

- My case on the window (designer's order; web R18 with the boss at Ø30): kept as `main`.
  Ø36 first, then distance, radius, depth: both builds lose 2 after Ø36 and distance; the
  branch ends with 3 ("Picked: 3 edges, 86.683 mm") and the true "2 mm high" refusal;
  `main` ends with 2 lost. That makes two orders on the window in this replay. The third,
  depth first, was run in the first round and was not run again.
- C out (`edge_set.rs` point fallback off): "10 of 96 edit steps failed"
  (`out-C-out.log`).

## The kernel's repair through the window

`lever-changed.solid` copy, boss 18: R3 31752, R1 31672.4, R2 31703, R4 31819 (window's
digits; hand 31,751.7264, 31,672.3919, 31,702.7166, 31,818.7375). By test, the full lever
R1–R4 at 17.125, 17.5, 18: worst 17.125 R4, 4.6e-3 under its hand figure (within 0.01,
outside 0.001); the others under 7.2e-4 (`replay/hand4.log`). On the window, 17.125 R4 read
29622 on a body the small boss had left (finding 3): hand 29,472.409 + 149.856 = 29,622.265.

## The recorded failure's repair (N-116)

For `enclosure` (v29, named), `bracket` (v10, points), `lever-built` (v41), the branch's
v44 lever and `flange` (v28): the display's recipe, the tagged recipe and the plain recipe
build equal to the last printed digit (`replay/review_u3.log`); the STEP that Export wrote
by the command line reads back equal within 1e-6 for bracket, flange and both levers, and
not for the enclosure (finding 7, the same STEP bytes as `main`). Repair out: "68 findings
in 34 cells" (`out-RF-out.log`), as the engineer says.

## The three undescribed commits

- `9d852fc4`: names split junctions (`split_junction`), version 44 only for them, and
  resolves such a name by its stored point when the name finds nothing. Side step: the
  fallback reached an edge only where `main` also does (window, two orders); I found no
  case where the stored point lands on a different edge, but did not construct one.
- `d29cc92a`: the app's nested failed Fillet/Chamfer row uses the tagged recipe so the
  refusal can name the face's owner. Not exercised by hand (no nested finish row built).
- `437d54d8`: first-round names are recognised on the original exact body and marked on
  an edit. Side step: saving before the exact build ends keeps them unmarked and loses
  nothing (above).

## Runs

Run once each, one after another, in the worktree at 19eaec7f (`replay/runs-times.log`):

- `CARGO_BUILD_JOBS=6 cargo test --release --offline` (the whole workspace, the app crate
  included), 14:59 to 15:43: exit 0. 118 test binaries: 2217 passed, 0 failed, 8 ignored
  (`replay/tests-all.log`).
- `tools/gate/volumes.sh`, to 15:45: exit 0. "39 bodies compared, 0 not compared, all as
  recorded" (`replay/volumes.log`).
- `tools/gate/demos.sh` on every demo, against `./target/release/solid`, to 15:58: exit 0.
  "demos: 34 passed, 0 did not" (`replay/demos.log`).
- In the private copy: my probes `review_u` (p01 to p09), `review_u2` (step-aside shapes)
  and `review_u3` (N-116, one body whoever asks), each exit 0. The four repairs were taken
  out one at a time (`replay/outs.log`), and the copy's product files were `cmp`-equal to
  the worktree's afterwards.

## Not run, and why

An oval boss and a rib's foot (no quick construction); a shape where the facade and the
engine's section disagree (none found in what I built); Mirror and Select Other; the
nested finish row of `d29cc92a`; a fourth edit order on the window; the hand figure for the
hair widths to 1e-6; "1007" (five offsets tried, finding 2).

## The follow-up at 6f0e1412

Clean

No loss of work, no wrong part or number, and no refusal on the window shows "Error:", a
status number or a kernel type name. The table fails with the repair taken out. What is
left is low: two notes, found by reading, that get past the filter, and one sentence in
the changelog that the repair has made false.

Read `6f0e1412`, the one commit after `19eaec7f` that touches `crates`, `app` or
`CHANGELOG.md` (the others are notes and `main`'s merge). Worktree detached there and
built, exit 0. The private copy was re-archived at `6f0e1412`; its probes are
`replay/fu-*.log`.

### Findings, worst first

1. **SUSPECTED (by reading and a unit probe, not seen on the window): one of the
   executive's notes is not recognised and reaches the window whole.**
   - The note is "Corner case not implemented". It is written by
     `vendor/csg_brep/src/blend/fillet_executive/p1.rs:1129` for `CornerUnsupported`, and
     `fillet_vertex_error_diagnostics` is on by default (`kernel.rs:446`).
   - The facade puts it into the corner sentence, so the window would say "The exact
     kernel reports that the 3 mm fillet cannot close the corner at (0.000, 0.000, 4.000),
     where 2 of the selected edges meet (Corner case not implemented)."
   - A comment-less edge error gives "(null)" (`tblock_text`). The facade filters only ""
     and "<no comment>", so "((null))" would show the same way.
   - Neither note is in the table's 16 notes. Short repair: add them to the table, and
     treat them as engineering (or have the facade drop "(null)").
2. **Low, by reading: two kinds of kernel error are not known to `engineering`.**
   - `SolidError::Unsupported` ("…: unsupported: …") and `NotFound` ("…: X not found")
     show as "The exact kernel reports that unsupported: corner with four edges." or
     "…that vertex 3 not found."
   - `NotFound` from the blend code carries a `blend::…` path and is caught by the "::"
     rule. A plain operation name is not.
   - Two unknown statuses are caught by the general rule: "(Blend executive: code 42)" is
     cut, and "Fillet Corner Warning: …" is kept whole.
3. **Low, the record (short repair):** the changelog's known problem still says the window
   can show the bare "upstream status 1007" in the row and the status. The new entry says
   it now reads "The exact kernel could not make this 3 mm fillet." The known problem
   should go or be reworded.
4. **Low, a choice:** the four "Fillet Error: …" notes are readable sentences (for example
   "a rail leaves the face it rolls on (the blend is larger than the faces allow)"). They
   are cut to the log with the statuses.

### 1. Finding 1 again, by the probes that found it

Window (hidden), on a copy of `hair/across-1e-8.solid`, selecting Fillet 1: "Selected
Fillet 1. The exact kernel reports that the 3 mm fillet does not fit: a face beside the
selected edges is 0.000597 mm wide, narrower than that (a smaller size, or more material
beside the edge). Press Use Pick, …"

The facade's own parenthesis is kept and the status is gone. `app.log` holds "[solid-engine]
fillet refused by the exact kernel: fillet: … (Fillet Corner Error: Corner Edge
Computation Failure)".

Copy tests (`fu-u2.log`, `fu-words.log`):

| Probe | Result |
| --- | --- |
| Boss on a sloping face, R3 | "…is 1.041232 mm wide, narrower than that (a smaller size, or more material beside the edge)." |
| Boss on a round face, R3 | "…is 1 mm wide…", the same ending |

Neither has a tail.

### 2. One step to the side

- **Chamfer 3 on the sloping and the round face:** the same sentence with "chamfer" and no
  tail. Chamfer 0.5 builds on both.
- **Chamfer 3 on the hair file:** builds, 31,550.679122. The hand figure is 31,550.678528:
  the stock without the small boss, 31,347.682053, plus a chamfer fill of 202.996475. That
  is +5.9e-4.
- **A facade sentence with no status:** shown whole, word for word (the engine table's 18
  cells).
- **A status alone:** the unit probes "fillet: upstream status 1007" and "upstream status
  -3" read "The exact kernel could not make this 3 mm fillet." That is true: the kernel
  made nothing. A person can do nothing with it but try another size; the status is in the
  log.
- **Other errors that can reach a fillet:** "the result is not a closed solid" and "a
  step's input is missing" read as plain sentences after "The exact kernel reports that".
  The facade's "boolean: …" sentence keeps its prefix, but only "fillet: " and "chamfer: "
  are stripped, and that one cannot reach a finish.

### 3. Reading `kernel_sentence`

- It strips "fillet: " or "chamfer: " and the final ".". It then cuts trailing
  parentheses, matched by depth, for as long as the one at the end is "engineering". If
  what is left is empty or engineering, it gives nothing.
- "Engineering" means one of these:
  - one of 9 forms ("Error:", "NLib error", "invalid input:", "degenerate geometry", "port
    invariant", "unported", "did not converge", "the kernel gave up", "geometry
    preparation required");
  - "status" followed by an integer;
  - a word holding "::", an underscore, or a lower-to-upper camel join.
- **Can it cut a true part?** Only a parenthesis that itself contains one of those forms.
  None of the facade's sentences has one (checked against `ops.rs:526-581`). My made-up
  "(status 3 of the face)" would be cut.
- **Can it drop a whole true sentence?** Yes, if the sentence held a form or an underscore
  ("McMaster_Carr" gives "could not make"). None of the real ones does.
- **Can it leave a status?** Yes: findings 1 and 2. A note truncated at 1023 bytes, with its
  parentheses unbalanced, gives the bare fallback, so nothing leaks.
- **The 18 of 304 that pass with the repair out** are the 9 sentences × 2 tools with no
  note, which the old code already showed word for word. I confirmed it: every failing
  cell carries a note or is a bare status.

### 4. The repair out (private copy, `kernel_sentence` returning the old text)

| Test | With the repair out |
| --- | --- |
| Engine table | "286 of 304 cells" fail (`fu-out-engine.log`) |
| Real parts, `words` | "5 of 5 refusals" fail (`fu-out-words.log`) |

The file was put back and is `cmp`-equal to the original.

### 5. The changelog against the rows

- The new entry is true for every refusal I saw. Its "nothing of the kernel's engineering
  status" does not hold for finding 1's note.
- The corrected known problem is true: "1.041232 mm wide", and "does not say which face".
- The 1007 known problem is now false (finding 3).

### 6. The places still whole (list only)

- What the window says for Shell today: on `enclosure.solid`, a wall of 45 gives "A 45 mm
  wall fills the body along a 40.000 mm span. Press Use Pick, then click the new opening
  faces…".
- That is the engine's own check, not a facade message. Its "Press Use Pick" hint is beside
  the point, like my finding 5.
- Walls of 5.99, 6, 12, 19 and 25 all built, so the facade's `ShellDetail` ("(the kernel's
  inward offset failed: {e})", `ops.rs:759-761`) was not reached.
- `exact.rs:115`, `:116` and `:126` were read, not reached.

### 7. Runs (worktree at 6f0e1412, one at a time, 17:37 to 17:53)

| Run | Exit | Binaries | Passed | Failed | Ignored | Log |
| --- | --- | --- | --- | --- | --- | --- |
| `cargo test --release --offline -p solid-engine` | 0 | 39 | 444 | 0 | 0 | `fu-engine.log` |
| `-p solid-model --test lever_fillet` | 0 | 1 | 17 | 0 | 0 | `fu-lever.log` |
| `-p solid` (the app's whole test crate) | 0 | 4 | 911 | 0 | 4 | `fu-app.log` |

### Not run

- Findings 1 and 2 on the window: no part found that gives an unsupported corner or a
  comment-less edge error.
- A Chamfer refusal on the hair file: it builds.
- The facade's Shell detail on the window (walls up to 25 built).
- The demos: not asked for this time.

All apps were stopped with `quit`, and `pgrep` shows none left. The worktree is clean at
6f0e1412.
