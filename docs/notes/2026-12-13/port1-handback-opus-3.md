# `port1`, round 3: the hand-back (Opus), 2026-12-13

The engineer's report, word for word, as it reached the architect at 12:02 (round 3 was sent at 06:37, `port1-round3-message.md`; head `e579e635` in `.worktrees/new/port1`, merged with `main` at `15ab287c`). What followed: review AQ's third read (`review-aq-port1-third-read-prompt.txt`, decision N-292).

---

port1 round 3 is done: head `e579e635`, merged with main `15ab287c`, makepad 57c69fb07, tree clean, nothing of mine running. Every file v0.34.3's reader takes now opens here. Every run is green except one failure I caused and repaired, then reran narrowly (details under Runs).

**1. The reader (f7ad9ddd).** A file's way in is checked by v0.34.3's tests to the letter; gestures and builds keep the sketch's zero. Three reader checks had changed (tag line / cdf09fb0 line):
- three different corners: `sketch.rs:182` / `184`;
- neighbouring sides that retrace, before the lobe split: `contact.rs:471` / `472`;
- a line's two ends after the opening solve: `solver.rs:530` / `613`.

`read_as_tag` holds them as a table:

| File | Made by | On this head |
| --- | --- | --- |
| 2500 by 2e-7 | the tag's window | opens as read; summary and Extrude both say "A path needs at least three different corners" |
| 200 by 1.5e-8 | the tag's window | same |
| 1000 by 1.1e-7 (control) | the tag's window | builds 0.0011 mm3 |
| two lobes with a 5e-10 spike | the tag's reader and writer (the window cannot place a corner on a corner of its own chain) | opens; summary and Extrude say "the outline crosses itself" |
| a 5e-10 line carried by a solve | written by hand, opened by the tag | opens |

- No file the tag saves can reach the line-ends check: a tag save stores a pose that meets its tolerance, so opening it moves nothing.
- Every head save opens on the tag with the same bytes.
- Extrude on the tag builds 0.005 mm3 (2500 by 2e-7), 0.00003 mm3 and 500 mm3. This head refuses those three with words and no body; they are listed in the piece.
- Rule-out: with the reader's checks back at the zero (cdf09fb0's), 4 of the 5 rows fail on "damaged".

**2. The comparison (4ce11b0b).** The open's equality now compares after the settle, as the writer writes. The three checks ship as cells (the open's equality, the edit's bound, a stored edit moving on reopen), and each fails with its guard out. The comments are corrected.

**3. The piece (6ff13309):**
- files open as read;
- the first save given as three populations, each with its own figure;
- the Trim removes Line 1 (x = -9 is before it);
- the removal rule claimed only for its cells, with clevis 6- named;
- the 950-file equalities table;
- the slivers that are no longer built;
- the hand-altered file in this head's words ("three different corners");
- the 37° length edit, now taken, said here and taken out of arc1's list;
- N-251's two qualifications.

**4. The merge (6c6588d4).** The only conflict was the changelog; both pieces are kept, the port's last. Under the new wait no test failed or reached the limit (88 passed after cargo's 60-second note).

**Runs on 6ff13309** (real / user / sys seconds):

| Run | Result | Seconds |
| --- | --- | --- |
| reader tests | 11 passed | 7 / 7 / 1 |
| engine | 466 passed | 503 / 816 / 30 |
| strict | 40 passed | 54 / 53 / 2 |
| compare (model crate) | 866 passed, 1 failed, 4 ignored | 5241 / 5795 / 72 |
| whole suite | 2729 passed, 1 failed, 8 ignored | 11519 / 24117 / 537 |
| volumes | 39 as recorded | 72 / 214 / 1 |
| demos | 34 / 34 | 785 / 611 / 62 |
| round trip | 1,273 parts | 9 / 4 / 0.4 |

- The one failure in both runs was mine: `opens_as_main` counted the corpus at 537 files against 541, because I put the four fixtures in a folder its record covers (N-130).
- e579e635 adds their four blocks to the record, as v0.34.3's program records them. That test now passes alone, plainly and in compare mode.

**Not run:**
- the whole suite and the compare crate again after e579e635;
- the kernel and facade tests (nothing under `vendor/` changed);
- the old platform with this round's changes.

The class table's new rows (not judged) are in `/private/tmp/claude-501/s/283008210176/scratchpad/port1/class-table.txt`.
