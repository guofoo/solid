Not clean — N-360, the same class. A refused pick changes the label remembered for the next click. A refused keyboard exit can undo an accepted tap. Both change which click opens Value and what subsequent identical typing saves.

# BH · fourth read of editwait1

I would invoke the design trigger in N-360. The original two reproductions now pass. The failures below are on the unmodified release of trial/editwait1-port at 84242704, in the view and field refusal paths. Neither requires a rectangle edit. No repair or commit.

Evidence is under `fourth/`. Names below identify scripts, their output and `windows/<case>/`. Each run starts from a copy. The latter directories hold the input, window log, whole JSON node data, frames and saved part. `compare.py` compares actual bytes and records both SHA-256 hashes in `pairs.txt`. I used 1320 × 900 hidden windows, private data and locks, the app's own remote, JSON including the field value read back before Return, and observable readiness. The response I counted as a refusal was “Checking support edges: the sketch can be changed when they are checked”. I used timed remote mouse events to control the intervals and repeated the findings with ordinary remote clicks.

## 1. A refused click changes which label the view remembers

Use `windows/control-marked0/control.solid`. Wait for the part, Edit Sketch 3, wait for the checked panel, change Length 1 from 12 to 14, press Escape, choose Dimension. Click at A, undo with Cmd-Z, click at B while checking, verify the refusal, wait for the answer and click at A again. Send the same text key 18, Return, Escape, Finish Sketch and Save. Read Extrude 3. In the control omit only B. The two A presses are 0.2 s apart in the timed cases, B at +0.1 s. For Redo, Undo and wait before choosing Dimension, then Cmd-Shift-Z between the presses.

| A in window points | Refused B | History | Waited, mm and mm³ | With refusal, mm and mm³ |
|---|---|---|---|---|
| On the label (839,490) | (490,221) or (856,490) | Undo | 18 and 5400 | 12 and 3600 |
| On the label (839,490) | (490,221) | Redo | 18 and 5400 | 14 and 4200 |
| Beside the label (856,490) | (839,490) | Undo | 12 and 3600 | 18 and 5400 |

See `fixed.py`, `backward.py` with `reverse.py`, `fixed.out`, `reverse.out`. Compare `fixed-trial-{control,far}-0-event-Undo-839` and `reverse-trial-{control,near}-0-event-Undo-856` at first, pending, end, after and body. All three timed far pairs and both timed reverse pairs differed. Without supplied times two of three far pairs and one of two reverse pairs differed. I count the other pairs as matches. A press on the same label that already opens its value during the check is not a refused press.

In `crates/viewport/src/view/drag.rs:291–296`, the pick replaces `mode.last_pick_label` before the app can refuse it. The view uses the previous label to recognise the double, even allowing a current miss. The refusal through `app/src/actions.rs` and `edit_gate.rs:218–221` rolls back press time, position and count alone. A miss can therefore clear a real first label and a rejected hit can supply a fictitious first label. This matters even with the correct count.

## 2. Refusing a key can subtract a real press

The shortest reproducer is `quick.py trial`. Start as above, change 12 to 16, Escape, keep Select, Cmd-Z. During the check double-click Length 1 at (839,490), type 14 and read it back. Press Return and see the refusal with 14 focused. Escape deliberately cancels that text in both runs. Wait for the answer, click there once and send 18, Return, Escape, Finish Sketch, Save. The control omits only the refused Return. In **all three pairs** with ordinary remote timing, the control's third click selected Line 2, saving 12 mm and 3600 mm³. The refused run reopened Value on the third click, saving 18 mm and 5400 mm³. See `quick.out` and `quick-trial-double1-{ctrl,Return}`.

`nonpress.py` also splits the pair across Undo. Refused Return, Cmd-S on this named file and Tab each produced the same reversal with fixed event times. With just one accepted label click before Undo and Length 1 opened by its row, a refused Return or Tab instead prevented the valid second click from opening Value, 12/3600 for 18/5400. One row Save run missed the check, so I exclude that one. The field's refusal in `app/src/edit_gate.rs:276–286` always calls `forget_tap()`. With no new press this consumes the snapshot of the last accepted press. The mistaken third click needs no lost typed text, drag, or missed panel refresh.
