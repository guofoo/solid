# Review CH, a narrow third read of freeread1 (`b1fa2792`) on trial `23ee61dc`: clean (the reviewer's hand-back, the only copy), 2026-12-20

Saved by the architect from the reviewer's hand-back (Opus, the reviewer of the first two reads, 02:26 to 03:02), which is its only copy.
The reviewer's folder: `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-ch/third/`.
The brief: `review-ch-freeread1-third-read-message.md` (decision N-598).

---

**Clean** by the measure (N-101): no loss of work and no wrong part or number on `trial/freeread1-main` = 23ee61dc. Both states from my second read are repaired, in my own windows and in my own harness probes:
- **A, before the history answers:** the free sketch no longer names a feature.
- **B, after another row is selected:** the free sketch no longer quotes another row's reason.

Free sketch, used sketch and unused plane read alike everywhere I looked. Both take-outs go red with the engineer's panic lines and green again once restored. Saves are byte-identical to main's.

One minor difference, which I don't count against the measure: in the 1b free cell, for 0.22–0.47 s just after the history lands, the row loses its "(checking)" suffix while the bar still says "Checking feature history" and Properties says "updating...". It names nothing. It is in item 1.

Copies, all private, under R = /private/tmp/claude-501/s/283008210176/scratchpad/opus/review-ch:
- R/third/trial and R/third/main: archives of 23ee61dc and c6120a35.
- Synced into my earlier build folders to keep the builds incremental: R/trial2 and R/probe-trial2 hold the trial; R/main2 and R/probe-main2 hold main.
- This read's outputs are under R/third.

Started 02:26:18 PST, finished 03:02:10 (times from `date`).

## Item 1: finding A in windows (trial)

All hidden, each with its own data and lock folders, each ended by `quit` answering {"ok":1}, exit 0. The script clicks the sketch row as soon as it appears and records every change of row, bar and `settled` for 30 s.

**1b cell (Fillet 1 rounds the edge under a failing Chamfer), 3 free and 3 used windows, 02:36–02:39** (R/third/winA1b.out):
- **Used, every window:** "Sketch 1" (updating) → "Sketch 1 (checking)" with the bar on "Checking feature history" (from 2.39–2.74 s) → "Sketch 1 (failed)" with "Box 1 edge (front / right) is gone" and the Delete advice (4.02–4.62 s).
- **Free, every window:** "Sketch 1" → "Sketch 1 (checking)" with "Checking feature history" (from 2.27–3.63 s) → "Sketch 1 (failed)" with "is gone" and the Delete advice (4.35–6.78 s).
- **Not once did the free sketch name Chamfer 1 or Fillet 1.** On the trial I read before (f8af345b) it showed "(waiting for Chamfer 1)" for 1.6–2.5 s.
- **The minor difference:** in all 3 free windows there is a gap between "(checking)" and "(failed)" of 0.47 s, 0.22 s and 0.46 s. During it the row reads plain "Sketch 1", the bar still says "Checking feature history … Showing Fillet 1", and Properties says "updating...". The used windows went straight from "(checking)" to "(failed)" as far as I could sample (about every 0.2 s).

**Two other routes, free and used, one window each, 02:39:51–02:41:52** (R/third/winA2.out):
- shell50_intersect_disjoint: free and used both end at "(waiting for Intersect 1)" with the Intersect's own reason. The free sketch passed through plain "Sketch 1" with "Checking feature history" in the bar.
- cut_removes_edge_fillet200: free and used both end at "(failed) … is gone".
- At no moment did the free sketch name a feature other than the one it waits for.

**Harness (`ch3_interim`, 66 documents)** (R/third/out-trial/interim-trial.tsv). The display and nested answers are delivered and the history is held. The documents are the engineer's 14 interim routes and 6 selection routes, each as free, used and plane, plus my own (a), (b) and (d) documents.
- trial: none of the 66 names a feature while the history is held. Each reads "(checking)", or "(failed)"/clean where no support history is outstanding. Free, used and plane agree on every route.
- main: 18 plane documents name a feature ("Plane 1 (waiting for Fillet 1)" and the like).

## Item 2: finding B in windows (trial)

Fillet / Shell / Hole then Intersect, each as free, used and plane: 9 windows, 02:42:21–02:44:26, all quit {"ok":1}, exit 0 (R/third/winB.out).

The order in each window: open, press the subject, press the failed Fillet 1 / Shell 1 / Hole 1, press the subject, press Intersect 1, press the subject. Each read waits until the view has been unchanged for 2 s with the app settled.

- The subject's row stayed "(waiting for Intersect 1)" through every press.
- Every time the subject was selected, its sentence was "… waits for Intersect 1, which failed: The intersection is empty because the bodies share no volume." That is Intersect 1's own reason, word for word what the bar shows when Intersect 1 is selected.
- The failed row's own reason ("The face of Box 1 is 20 mm wide…", "The wall is too thick…", "The hole axis no longer meets the body.") appeared only while that row itself was selected.

**Harness (`ch3_select`, the same 66 documents)** (R/third/out-trial/select-trial.tsv). Every row is clicked once, each failed row again, then every Intersect again: 727 clicks.
- trial: no click changed the subject's row or sentence, or any other row's sentence. No sentence quoted a reason other than the cause's own; the hand reading is the empty-intersection sentence for every cause here.
- main, same files: 34 changes and 111 sentences with another row's reason, out of 739 clicks.

## Item 3: the take-outs, by me

In R/probe-trial2, applied with `git apply` from the evidence diffs; output in R/third/takeouts3.out and R/third/takeouts/*.log. The run was `cargo test --release --offline -p solid -- editor_entry::tests::law_v::freeread::interim_read editor_entry::tests::law_v::freeread::selection_read`.

| run | time | exit | result | seconds |
| --- | --- | --- | --- | --- |
| green, before | 02:44:55–02:45:18 | 0 | 2 passed | 22.73 |
| without A | 02:45:18–02:45:57 | 101 | 1 passed, 1 failed | 23.94 |
| without B | 02:45:58–02:46:31 | 101 | 1 passed, 1 failed | 20.87 |
| green, after both restores | 02:46:31–02:47:06 | 0 | 2 passed | 23.73 |

After each take-out, combine.rs was copied back with a fresh time stamp and compared with `cmp`: "restored: combine.rs equal to the trial's", both times.

Without A:
```
thread 'editor_entry::tests::law_v::freeread::interim_read' panicked at app/src/editor_entry/tests/law_v.rs:1273:9:
assertion `left == right` failed: ([Fillet], None) Free history held
  left: ("Sketch 1 (waiting for Fillet 1)", "Sketch 1 waits for Fillet 1, which failed: The face of Box 1 is 20 mm wide beside this edge. Two 200 mm fillets need 400 mm.")
 right: ("Sketch 1 (checking)", "Checking feature history")
```

Without B:
```
thread 'editor_entry::tests::law_v::freeread::selection_read' panicked at app/src/editor_entry/tests/law_v.rs:1273:9:
assertion `left == right` failed: ([Fillet, Intersect], None) Free Fillet 1 (failed)
  left: ("Sketch 1 (waiting for Intersect 1)", "Sketch 1 waits for Intersect 1, which failed: The face of Box 1 is 20 mm wide beside this edge. Two 200 mm fillets need 400 mm.")
 right: ("Sketch 1 (waiting for Intersect 1)", "Sketch 1 waits for Intersect 1, which failed: The intersection is empty because the bodies share no volume.")
```

These match the engineer's lines.

## Item 4: one step to the side

**(a) A row selected above the cause, and rows that did not fail.** Windows, 3 documents (free, used, plane), 02:45–02:49, quit {"ok":1}, exit 0 (R/third/winSide.out).
- The document: Box 1 → Intersect (the cause); Box 2 → Fillet 200, which fails on its own and sits after the cause in the list.
- I pressed Fillet 1 (failed), Box 2 (did not fail) and Intersect 1, with the subject pressed between each.
- The subject stayed "(waiting for Intersect 1)" with the empty-intersection reason throughout.
- The harness sweep also clicks every row that did not fail (boxes, part headings, the subject itself) in all 66 documents: no change.

**(b) Two failing causes at once.** Windows, 8 documents, same span, all quit {"ok":1}, exit 0.
- Intersect on both stocks: free, used and plane all read "waits for Intersect 2" (the second cause) with its own reason. It stays so after pressing Intersect 2 and then Intersect 1.
- Fillet→Intersect on stock 1 and Shell→Intersect on stock 2: all three read "waits for Intersect 2". Pressing Shell 1, Fillet 1, Intersect 2 and Intersect 1 in turn changed nothing.
- The same with the stocks followed in the other order (free, used): both read "waits for Intersect 1", unchanged through four presses.
- So the sketch names one of its two causes, the one on the last stock it follows. That is true, and it is the same free, used and plane.

**(c) Undo and Redo across the selection; save and reopen in each state** (`ch3_undo_save`; Fillet/Shell then Intersect, each as free, used and plane; 9 states each, so 54 states).

The steps: select the failing finish; repair it (radius 1, or wall 1); Undo; Redo; select Intersect 1; repair it (the far box made to cover Box 1); Undo; Redo; Undo again.
- In every state, the reading of a cold open of what Save writes equals the live reading: differ_from_cold = 0.
- Readings: "waits for Intersect 1" with its own reason until the Intersect is repaired.
- With the fillet at r 1 and the Intersect repaired, the sketch reads "is gone" and the plane reads clean. Hand reading: a 1 mm fillet rounds the sharp edge the sketch follows, but the face the plane stands on remains.
- With the shell at 1 mm, sketch and plane read clean.
- Undo and Redo return each reading exactly.
- **The 54 saves, trial against main on the same documents and steps: 54 of 54 byte-identical** (R/third/out-trial/*--trial.json against R/third/out-main/*--main.json).

In windows I also pressed Save with Fillet 1 (failed) selected, quit, and reopened, for free and plane on both trees: 8 sessions, all quit {"ok":1}, exit 0 (R/third/winSave.out).
- Save left the file byte-for-byte as it was (2,500 and 1,556 bytes), and the trial's and main's saves are identical.
- On reopening, the trial reads "(waiting for Intersect 1)" with the Intersect's reason.
- Main reads "(failed) … is gone" for the sketch and "waits for Fillet 1, which failed: The face of Box 1…" for the plane: main's own faults, which the trial repairs.

**(d) Main's free-only change on two_stocks_fillet200_first_intersect_second** (my r2 documents, free and used).
- Windows on the trial: open, then press subject, Fillet 1, subject, Intersect 1, subject. It reads "(waiting for Intersect 1)" with the empty-intersection reason throughout, free and used alike.
- Harness: 12 clicks each, 0 changes on the trial.
- The same file on main still flips the free sketch from "Box 1 edge … is gone" to "Box 2 edge … is gone" after Fillet 1 is selected (9 changes in 12 clicks).

## Item 5: the changelog against the windows

The freeread branch adds no changelog line: f8af345b..b1fa2792 touches only combine.rs, law_v.rs, tests.rs and sources.rs. The entry is the one from entryomit1. Each sentence, tried on the trial:

- **"A sketch that follows an edge no longer says the edge is gone when the feature that failed after it is left out, whether or not a feature uses the sketch, nor do the features built on that sketch fail."** True. In windows, a failing Fillet only: the free and used sketch read plain "Sketch 1", and the "Extrude 1" row reads without "(failed)" (R/third/winCL.out, 5 windows, quit {"ok":1}, exit 0). I read the Extrude's row only, not its volume.
- **"A sketch no feature uses reads as one a feature uses"** True now, in both states that failed it before (items 1 and 2), apart from the 0.2–0.5 s plain label described in item 1.
- **"when an earlier built feature removed the edge under a failing finish that is left out, it says the edge is gone with the Delete advice"** True. Cut then Shell, free and used: "Sketch 1 (failed)", "Box 1 edge (front / right) is gone. Press Edit Sketch, click the lost curve, then press Delete to remove it." The 1b windows say the same.
- **"when a failing feature cannot pass its body on, it waits for that feature rather than saying its edge is gone or naming an omitted feature below it"** True. Every Intersect window reads "waits for Intersect N" with that Intersect's own reason, before and after any selection, and during the history wait it reads "(checking)".
- The entry says nothing about reference planes. On the trial they read the same as sketches.

## Runs

All runs used `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time. Before every run of the app's tests I counted app test binaries; the only other one was the architect's whole run at .worktrees/new/runR1. Each run started at a count of 1, with one wait: the count was 2 at 02:49:27 and fell to 1 at 02:50:13, **so I waited 40 s**.

| run | time | exit | result |
| --- | --- | --- | --- |
| trial app and remote build (R/trial2) | 02:30:07–02:31:02 | 0 | |
| main app and remote build (R/main2) | 02:31:06–02:31:58 | 0 | |
| trial probe tests built, not run (R/probe-trial2) | 02:34:37–02:36:14 | 0 | |
| document writer (`review_ch3_docs::ch3_write_docs`, a child of `freeread`) | 02:36:20–02:36:23 | 0 | 1 passed, 0.44 s |
| the four take-out runs | see item 3 | | |
| my probes on the trial (`review_ch3::`) | 02:50:20–02:52:02 | 101 | ch3_select ok, ch3_interim ok; ch3_undo_save panicked in my own probe (an `unwrap` on documents with no Fillet/Shell row); 101.27 s |
| `ch3_undo_save` on the trial, narrowed to the 6 Fillet/Shell-then-Intersect documents | 02:52:15–02:56:02 | 0 | 1 passed, 215.58 s |
| main probe build, first try | 02:56:14–02:56:51 | 101 | did not compile: my probe called `click_row_at`, which main lacks |
| main probe build, with the trial's helper copied into main's copy of my probe only | 02:57:20–02:57:56 | 0 | |
| my probes on main | 02:57:56–03:00:35 | 0 | 3 passed, 156.72 s |

No module run and no whole crate, as the message asked.

**Windows:** 45 in all: 6 for A on 1b, 4 for A on other routes, 9 for B, 13 side steps, 5 for the changelog, and 8 Save sessions. Every one was hidden with private data and lock folders and ended by the remote client's `quit` answering {"ok":1}, exit 0. None was run under `timeout`, nothing was killed, and no app of mine is running (checked 03:02:10). I pressed Save only on documents with a path, never Open, Import or Export.

## Seen, not part of this branch

- A sketch or plane waiting for an Intersect is advised "Press Use Pick, then click the new flat face", even when it lies on the XY plane. The trial I read before (f8af345b) shows the same advice, so it is not freeread's. I did not read it further.

## Probes not run

- Finding A in windows on main (c6120a35), for a side-by-side in this read. Main's interim was covered by the harness only (18 planes name a feature).
- Whether the 0.2–0.5 s plain label in item 1 also occurs for the used sketch below my sampling interval (about 0.2 s).
- Undo and Redo driven in a window. They were driven in the harness only; windows covered Save and reopen with a row selected.
- Saves in the edited states compared through a window Save. The 54 harness saves were compared instead.
- The Extrude's volume in the changelog check (its row only).
- My second read's `ch2_pending_stale` (a support broken and then repaired, in random answer orders) and `ch2_routes` (the 63 readings), rerun on this trial. The engineer reports the 63 byte for byte.
- The engineer's counts: no worker request added, one refresh on restore.
- `refresh::`, `editor_entry::`, the seven guards, the model and engine crates, the volumes and the demos: not asked of me.
