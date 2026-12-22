# `chamfersize1` round 11, on the batch (`meet22`): the far-Shell table reads the chain's sentence round its own reason and holds the hand figure: the engineer's report (Opus), 2026-12-22

Saved by the architect at the hand-back (11:12 to 11:52), verbatim. Head `3f06e538` on `meet22`, one commit on the batch `31465347`, one file (`crates/engine/tests/shell_far.rs`). The message it answers is `chamfersize1-round11-message.md` (decision N-690).

---

chamfersize1 round 11, on `meet22`: the bodies are right, the test is changed and green, and every owed run passed. The one commit is 3f06e538, on top of 31465347, and only `crates/engine/tests/shell_far.rs` changed. Nothing of mine is still running.

## 1. The two rows: the body on both trees, against the hand figure
The probe was a scratch engine test that builds both posts at every place in the table. On the batch I added temporary trace lines to mesh_engine.rs, then reverted them; they are in no commit. On shelldrop1's head 1d022eca I used chamferM, which is mine.

Hand figure (`hand(Stock::Chamfer2)`): **3314.982918 mm3, 3462.309258 mm2**.

| Row | Tree | Route | Raw volume / area | Shown volume (step) | Shown area (step) | Shown off by |
|---|---|---|---|---|---|---|
| Chamfer2 at 1e6 | batch | link 2: the 1.5 mm Chamfer cut at its size on the exact post's triangles, then the Shell | 3314.687501 / 3460.582943 | 3310.117844 ± 252.079560, "about 3000" (1000) | 3461.581076 ± 396.458077 (1000) | −4.865 vol, −0.728 area |
| Chamfer2 at 1e6 | 1d022eca | plain triangles, the kernel's words | 3314.702589 / 3459.449257 | 3310.749103 ± 247.568623 | 3460.789768 ± 417.017005 | −4.234 vol, −1.519 area |
| Chamfer2V at 1e6 | batch | link 2 | 3314.687975 / 3460.582621 | 3310.114965 ± 252.072446 | 3461.580754 ± 393.869693 | −4.868 vol, −0.729 area |
| Chamfer2V at 1e6 | 1d022eca | plain triangles | 3314.702593 / 3459.449322 | 3310.674829 ± 247.494469 | 3460.789833 ± 435.308925 | −4.308 vol, −1.519 area |

- Both trees hold the hand figure well inside their doubt, so the body is right on the batch.
- Which is nearer:
  - The raw volumes are about equal (the batch is 0.295 low, 1d022eca 0.280 low).
  - The batch is nearer in area (raw 1.73 low against 2.86; shown 0.73 against 1.52).
  - 1d022eca is nearer in shown volume by about 0.6 mm3. That is noise next to a doubt of ±250.
- **The sentence is true.**
  - The exact Shell is not taken: "the exact kernel could not verify a normal offset of 2 mm on every shell face" along X, "the exact surface failed its triangle check" along Y.
  - The 1.5 mm Chamfer, on a 90° edge (the same at its size under either law), is cut at its size in triangles on the exact post.
  - As with the shaft in round 10, the words name the Chamfer although it is the Shell that ended the exact build. They are not false, but a person may read the Chamfer as the cause.

## 2. What the test now asserts
- A new `Want::AtSize(reason)` means "triangles, the Chamfer cut at its size on the exact stock (link 2)".
- `reason_of(why)` recognises the chain's sentence around a reason. It strips `NOT_TAKEN` ("The exact body was not taken (") and `CUT_AT_SIZE` ("), so the Chamfer is cut at its size in triangles on the exact body before it."). The inner reason is then looked up in the table's own list (NOT_VERIFIED, UNPROVED, TRIANGLE_CHECK, NO_OFFSET), so the table's reason stays the table's.
- Chamfer2 at 1e6 wants `AtSize(NOT_VERIFIED)`; Chamfer2V at 1e6 wants `AtSize(TRIANGLE_CHECK)`. Chamfer2V at 1e7 stays `Triangles(TRIANGLE_CHECK)`.
- An `AtSize` row is also held to what was built: its shown volume and area must each be within their doubt of the hand figure. Other triangle rows are still held only to their words. The 1e7 post is 19% over, which the file already lists as a known problem.
- The doc comments say all of this.
- **Red before the change** (11:16:05, exit 101): shell_far.rs:242:5 "4 of 54 far rows wrong", the node's four lines.
- **Green after** (11:17:26, exit 0): 1 passed, 56 s.
- **The figure check bites:** with the hand volume moved by 10% for the AtSize rows only (11:18:30, exit 101), shell_far.rs:277:5 "2 of 54 far rows wrong: Chamfer2 at 1e6: shows 3310.117844232748 +- 252.07955987232774 mm3 … by hand 3314.98…" and the same line for Chamfer2V. Restored after.

## 3. The other places (from the traced run on the batch)
- **1e7, 3.5e7** (both posts): the exact build fails and the chain is entered, and link 2 does cut the Chamfer. But the Shell on that cut fails ("The shell walls do not close. Change the thickness or choose another opening."), so the chain's attempt is dropped. Link 4, the plain triangle build, makes the body and keeps the build's own words: UNPROVED, NO_OFFSET, TRIANGLE_CHECK, NOT_VERIFIED as in the table.
- **5e7, 1e8, −1e8** (both posts): the same, and link 4's Shell does not close either, so the part is refused with NOT_CLOSED, as on 1d022eca.
- **0 and 1e5**: exact, so the chain is not entered.
- Every row on 1d022eca has the same route and words as the batch, except the two rows at 1e6.

## 4. The class on the batch tree (N-595)
I grepped every reason the chain takes, the Shell offset sentences and "The exact body was not taken" across the batch, outside docs/ and vendor/, and diffed the file list against the same grep on my round-10 head 4f313589. New since round 10:

- **`crates/engine/tests/shell_far.rs` (shelldrop1):** moved, as above. It is the only built-body record that held a chained end.
- **`app/src/mass_properties/settle.rs` and `app/src/mass_properties/wrap.rs` (propswrap1b):** not moved, but a gap that no test holds.
  - These are layout tables: each text is written straight into Properties' `build_state` and checked to fit at three widths. No body is built.
  - Their entries stay true: each is still a reason the window can show for a part without a Chamfer, or where no link builds.
  - settle.rs says it lists every outcome the app can show. It does not hold the chain's sentences (the link-2 and link-3 forms, or CHAMFER_AS_BEFORE).
  - Its guard `every_engine_approximation_reason_is_in_the_settle_table` cannot see them. It collects string literals inside `explain(`, `unsupported(` and `Approximation::Explained(` calls, and the chain passes `chain_words(...)` and `CHAMFER_AS_BEFORE` without a literal there.
  - The longest chain sentence a person can now read is 381 characters ("approximate: The exact body was not taken (The exact kernel reports that the 3 mm chamfer does not fit: … beside the edge), so the Chamfer is built as before: …"). The table's longest kernel sentence is 198. That such a line fits Properties is untested.
  - I changed neither file: this round allows only shell_far.rs. The fix is a test-only change to those two files (rows for the chain's forms, and the guard taught `chain_words` and CHAMFER_AS_BEFORE). It is yours to place.
- Everything else matches round 10's list.

## Runs
All with CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4, release, offline, one at a time.

| Run | Start (date) | Exit | Counts | Seconds |
|---|---|---|---|---|
| Probe, batch, every place, traced | 11:12:34 | 0 | 16 rows | 70 |
| Probe, batch, 1e7 and beyond, traced again | 11:13:58 | 0 | 10 rows | 52 |
| Probe, 1d022eca | 11:14:59 | 0 | 16 rows | 47 |
| shell_far before the change | 11:16:05 | 101 | 0 passed, 1 failed | 61 |
| shell_far after the change | 11:17:26 | 0 | 1 passed | 56 |
| Figure take-out | 11:18:30 | 101 | as in section 2 | — |
| Engine whole crate on 3f06e538 | 11:20:23 | 0 | 550 passed, 0 failed, 57 binaries | 1560 |
| Model `--test chamfer_runs --test shell_documents` | 11:46:23 | 0 | chamfer_runs 19 passed; shell_documents 24 passed | 300 |

No row's build took more than a few seconds of CPU.

## Not run
- No app tests: none were owed, and no count was needed.
- Not the model's whole crate, the kernel's or the facade's crates, volumes or demos.

## Git
`git log --oneline 31465347..HEAD`:
```
3f06e538 shell_far: the chamfered posts at 1e6 mm read the chain's sentence round the table's reason, and hold the hand figure
```
- `git status --short` on meet22: empty.
- chamferM is detached at 1d022eca and clean.
- Logs are in /private/tmp/claude-501/s/283008210176/scratchpad/opus/chamfersize1-r11/ (batch.log, batch2.log, sd.log, red.log, green.log, takeout-fig.log, engine.log, model.log, class-*.txt).
