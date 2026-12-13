# `seed1`, round 5: the engineer's hand-back (Codex), 2026-12-13, head `cc3b7aab`

Its final message, then its report, as they reached the architect at 00:28. The message it answers: `../2026-12-12/seed1-codex-followup-1.txt` (decision N-264). What followed: decision N-266; review AT reads again when an Opus place is free.

---

**`seed1` at `cc3b7aab`, clean worktree.** Neither health-table file changed.

`idle_repeats(&Document, Option<ItemId>)` receives only the document and rollback anchor. At tree handover, the assertion checks membership and permits Checking, Waiting and Failed to mask idle marks.

Removed `2eb8043e`’s per-receipt baseline. Kept `idle_words` so rebuilding a receipt preserves its sentence. The oracle independently queries the model under rollback.

**840 generated cells passed.** All 84 entries ran in the tenth starting state, Pattern off with Mirror checking. Pattern creation uses Box 2 because the checked Mirror cannot supply a body. Fit, selection, rename, Undo and the no-act control passed separately.

Restoring the mark-based set failed the handover assertion, all five probes, the earlier regression and 79/84 new cells. The five survivors were New, Suppress(false), RemoveFeature, RollBack and Delete.

The inventory catches `&[id!(name)]`. The old scanner missed both new examples. The changelog covers cause changes.

Seven hidden replays passed with unchanged earlier receipts. Fit settled without an idle sentence. I could not establish that it landed inside checking in the real window.

| Run | Passed/ignored | Real/user/sys seconds |
|---|---:|---:|
| Seed | 33/0 | 667.67/2204.49/255.67 |
| Notices | 7/0 | 103.48/196.74/14.03 |
| Focused | 118/1 | 149.23/392.70/18.89 |
| App | 1142/4 | 1186.17/6250.22/403.37 |

No final failures. Skipped whole status modules, model and engine suites, demos and volumes.

[Report and rule-out timings](</private/tmp/claude-501/s/283008210176/scratchpad/codex/seed1b/round5/report.md>)
---

# seed1 fifth round, N-264

Started on seed1 at 147ebad7. Read AT's report and source probe. The handover remains in show_tree. Mark precedence hides an idle Mirror during a check. The receipt has to compare the document across the act, regardless of how many receipts or worker answers arrive while that mark is hidden.

## 1. Receipt rule

d8ac66da. The free function idle_repeats in app/src/refresh.rs takes only &Document and Option<ItemId> (rollback anchor). It omits rolled-back rows and repeats switched off themselves, because repeats_nothing_for inspects the input chain only. State::idle_seen tracks this membership at show_tree. Tests recompute it and consume its entries as they read the actual ObjectRows, allowing only Checking, Waiting and Failed to cover an idle mark. No panel or mark precedence changed.

Removed EditStatus::idle_before. Replies alone cannot change the document set, so each comparison can use State::idle_seen. Kept EditStatus::idle_words so updating the worker's count or health text preserves the addition. The earlier four-repeat regression stays. On 147ebad7 with the new gated tests, Fit, Select, Rename and Undo all wrongly said “Mirror 1 repeats nothing while Linear Pattern 1 is suppressed”. The control was silent. All five, the four-repeat case and rollback followed by Sphere passed with the change.

## 2. Expected result

b42dd594. The table independently enumerates document rows, using rolled_back_rows and the row switch to restrict repeats_nothing_for to those in play. It asks before the act and after it through settlement. Checking is witnessed separately on the typed row. Substituting the old mark-based expectation makes the no-act control fail while checking, before the history restores the mark. No edits to health_table.rs or health_table/notices.rs.

## 3. In-flight state

Each new cell starts by waiting for a typed Checking on Mirror 1 with Linear Pattern 1 off and gating the nested and history replies. Redo starts with a width of 7 restored to 80 and an Undo that narrows it again. The other cells type 7. The first run tried to make a Linear Pattern of the Mirror being checked. It could not supply a body. Pattern tools now take Box 2 as their operand, with creation checked by counting rows. The six property controls use an editable second chain (Whole body on the checked Mirror would remove the required idle state). All 18 field exits use Box 2 with a fresh check for each exit, so typing 7 changes its width. The 60 commands include the same controls and refusals as in the previous nine starts. The Finish command itself starts during the check. Its operand and Apply remain separate follow-up checks after settlement.

1bd24997. The combined run counted 60 commands, 6 controls and 6 field kinds by 3 exits, for 84 more cells. No driven entries omitted. The control and four explicit acts are extra.

The marks.txt reversal failed at handover with [] instead of [(4, 3)]. marksall.txt then disabled that assertion and used each shown mark as the production set, leaving the model oracle intact. The diagnostic loop catches each cell's panic so the rest run, and the three groups assert their pass counts. The diagnostic changes are kept in marksall.diff. The control, all four second acts, the older four-repeat test and all three groups failed. 79 out of 84 in-flight cells failed, 78 with a sentence where there should be none, and Duplicate naming the old Mirror instead of its copy. The five passes were New, Suppress(false), RemoveFeature, RollBack and Delete. These counts refer to the new state only. Neither reversal hit a deadline. The older 147ebad7 code, by comparison, still had a per-receipt baseline so its no-act control passed.

## 4. Cause changes

80e800a0. The changelog now states the mark names a changed cause and the receipt stays silent. No code change.

## 5. Widget inventory

cc3b7aab. Token scan reads both ids!(name) and &[id!(name)] directly in property_actions, with spacing, comments and any macro delimiters. Helpers and indirect references are outside that inventory. The old scan failed the expanded case by missing review_probe_at and spaced_slice. Both the expanded test and inventory passed with the change.

The live insertion of self.ui.check_box(cx, &[id!(review_probe_at)]) in property_actions failed the inventory test with that extra name, as required (box.txt). Each deliberate fault was restored before the next run. No change to production widget dispatch.

## Hidden-window release replay

Seven runs, each on a private copy of AR's part with private data and locks. See replay.py, replay.txt and windows/ for the UI snapshots and frames. Every remote quit succeeded, with pgrep confirming absence. The build's warning for row_notes is pre-existing.

* “Added Sphere 1. Linear Pattern 1 and Mirror 1 repeat nothing while Hole 1 is suppressed”. Fit then “Selected Box 2” with no addition. Starting with a live Hole suppressed in the window gave the same Sphere receipt and then “Renamed to Other”.
* Taking the selection route directly gave “Selected Box 2. Linear Pattern 1 and Mirror 1 repeat nothing while Hole 1 is suppressed”, then “Renamed to Other”.
* “Renamed to waiting room”, with both marks naming waiting room. Naming the live Hole first gave “waiting room suppressed. Linear Pattern 1 and Mirror 1 repeat nothing while it is”. Both routes then gave “Selected Mirror 1”, volume 64000 mm³.
* AT, twice. With Pattern 1 off and Mirror 1 selected, the window needs Box 1 selected to edit its width. Typed 7. In at/ I polled the tree until checking or the settled failure. The failure came first. In atfast/ I sent Fit immediately after Return, while the Mirror still displayed the idle mark. Neither showed a checking frame. Both settled at “Fit to view. Hole 1 failed and is left out. Every other feature of Part 1 that is not suppressed is built”. The real window does not establish timing inside the check. The answer-gated tests do.

## Final runs

Clean seed1 at cc3b7aabe1119f44f286af05a5218f1ca85c5167. git diff --check against 147ebad7 passed. Local commits only.

- seed had 33 passes, 0 failures and 0 ignored.
- notices had 7 passes, 0 failures and 0 ignored.
- focused had 118 passes, 0 failures and 1 ignored.
- app had 1,142 passes, 0 failures and 4 ignored.

The seed transcript counts 840 generated cells including the 84 with a check in flight. The app result includes integration tests. The four ignored checks are manual timings and the release demo replay. The requested exclusions were health_table, orders and meanings. Only notices ran separately. No full status tables, standalone model or engine suites, demos or volume gate. All seven hidden processes were confirmed gone.

The ledger gives each transcript name, base HEAD, exit code, real / user / sys seconds and (passed, failed, ignored) per binary. The transcripts include commands and dates. Edits under test and reversals are described above. All cargo runs were serial, offline and release, with four build jobs and four test threads.

```
before 147ebad7 101 8.98 / 14.59 / 1.28 [('1', '4', '0')]
rule 147ebad7 0 19.65 / 57.19 / 2.60 [('7', '0', '0')]
oracle d8ac66da 0 13.32 / 24.86 / 1.81 [('6', '0', '0')]
oldoracle b42dd594 101 7.52 / 14.22 / 0.96 [('0', '1', '0')]
matrix1 b42dd594 101 30.41 / 79.25 / 6.85 [('2', '1', '0')]
matrix2 b42dd594 0 60.59 / 73.05 / 3.99 [('1', '0', '0')]
matrix3 b42dd594 0 70.27 / 116.21 / 8.65 [('8', '0', '0')]
marks 1bd24997 101 7.74 / 12.53 / 0.90 [('0', '1', '0')]
marksall 1bd24997 101 65.18 / 115.08 / 7.36 [('0', '9', '0')]
oldscan 80e800a0 101 8.35 / 18.76 / 0.91 [('0', '1', '0')]
scan 80e800a0 0 3.80 / 2.85 / 0.77 [('2', '0', '0')]
box cc3b7aab 101 6.22 / 6.27 / 0.77 [('0', '1', '0')]
release cc3b7aab 0 5.62 / 9.79 / 0.67 []
replay cc3b7aab 0 9.52 / 6.16 / 2.99 []
seed cc3b7aab 0 667.67 / 2204.49 / 255.67 [('33', '0', '0')]
notices cc3b7aab 0 103.48 / 196.74 / 14.03 [('7', '0', '0')]
focused cc3b7aab 0 149.23 / 392.70 / 18.89 [('118', '0', '1')]
app cc3b7aab 0 1186.17 / 6250.22 / 403.37 [('1135', '0', '2'), ('0', '0', '1'), ('2', '0', '1'), ('5', '0', '0')]
```

Completed Sun Dec 13 00:26:52 PST 2026.
