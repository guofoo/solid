# Notes of 2026-12-05

The day continues the night of 2026-12-04 without a break; read
`../2026-12-04/README.md` first (its last sections are the state at midnight). The
briefs, reviews and hand-backs of work begun before midnight stay in that folder, and
what comes back after midnight is saved here.

Where things stand at the start of the day: the tag of `v0.34.1` is held by review N
(decision N-108). `main` holds every repair of v0.34.1 and the first stage of `picks`.

## State at 00:21: five of five places, two Codex and three Claude

- **`viewsplit` handed back at 00:20** (Codex; `../2026-12-04/viewsplit-handback.md`):
  "Yes"; `crates/viewport/src/view.rs` from 2,228 lines to 289, ten new files, none
  over 548 lines; its own proof matched 55 items and 85 methods; 34 of 34 demos, 136
  viewport tests, 880 app tests; three pictures the same to the pixel. **In review** by
  a Claude reviewer since 00:21 (`.worktrees/v016`, detached at `0d2f4f91`; scratch
  `reviewV`): a proof of its own that only visibility, `use` and `mod` lines differ.
- Running: `picks` stages 2 and 3 (Codex, resumed 23:38), `holes6` (Codex, since
  23:40), `measure` (Claude, since 22:24), `trim2` (Claude, since 23:26).
- The next free place goes to a Codex worker: the lever's fillet (the ninth session's
  finding 7), then Edges' total length.

## State at 00:30: `trim2` handed back and in review; five of five places, three Codex and two Claude

- **`trim2` handed back at 00:29** (`trim2-handback.md`): "Yes". A touch is a meeting;
  a trim keeps what is still true and ties the new end; the receipt names what went; a
  table of 127 cells (50 fail with "a touch is not a meeting" put back, 72 with "drops
  relations"); the lever 2514.4163 mm2, and 3474.9824 after the designer's change. It
  changed the sketch's solver (a Tangent whose point is tied to both curves) and ran
  the solver comparison on five files only.
- **Review T** (a Codex reviewer, `gpt-6.2-astra`, high; session `01a24553-b4d4-77d2-8dfc-437520c85e39`;
  `.worktrees/reviewB` detached at `84127167`; `review-t-brief.md`), since 00:30: the
  lever on the hidden window, the whole solver comparison, every saved sketch solved on
  `main` and on the branch, the faults put back, one step to the side of the table.
- Running: `picks` (Codex), `holes6` (Codex), `measure` (Claude), the review of
  `viewsplit` (Claude).
- Waiting for a place: `fillet2` (brief written; Codex), Edges' total length, Delete's
  "only" and the failed mark, the status's words.

## State at 01:22: `viewsplit` merged; `measure` handed back and sent on; the kernel is to be repaired (N-109)

- **`viewsplit` merged at 01:22** (`a8acf10d`). Its review
  (`review-v-viewsplit.md`, a Claude reviewer, 00:21 to 00:51): clean, with one note:
  `fn semantics` became the body of a macro so that the seam's guard still finds it in
  `view.rs`; after the merge the guard is to point at `events.rs` and the macro to go
  (waiting for a Codex place: the same session, ten minutes). The architect's check of
  the merged tree, 00:51 to 01:22: every target built, 1,016 tests of the viewport and
  the app passed and none failed, 34 of 34 demos, nothing left running.
- **`measure` handed back at 00:58** (`measure-handback.md`): "Yes"; 105 rows of
  closed forms held; 20 lines of the volumes table move, read by the architect. Sent on
  at 01:00 to the same engineer for three things in the same code (N3's digit, the
  designer's "about 55000", what the measure costs: 84.6 s of CPU on a table of 183).
  **Its review (`review-w-brief.md`, a Codex reviewer) waits for those commits**, so
  that one review reads the code as it will merge; `.worktrees/v018` is kept for it.
- **The owner at 01:17**, on the measure working round the kernel: "how much have you
  done so far? if less than 25% then stop and have the kernel itself fixed". It was
  well past a quarter, so it goes on; and the kernel's faults are to be repaired in the
  kernel (decision N-109; `kernel1-brief.md`), reviewed by the architect (N-085).
- Briefs written and waiting for a place: `delete4-brief.md` (Claude),
  `edges2-brief.md` and `fillet2-brief.md` (Codex).
- Running: `picks` (Codex, since 23:38), `holes6` (Codex, since 23:40), review T of
  `trim2` (Codex, since 00:30), `measure`'s three follow-ups (Claude, since 01:00).

## State at 01:23: `kernel1` started; five of five places, three Codex and two Claude

- **`kernel1`** (a Claude engineer; `.worktrees/v016`, branch `kernel1` cut from
  `main` at `bd1a1be5`; `kernel1-brief.md`; scratch `kernel1`), since 01:23: the
  kernel's four known faults, each first as a smallest case (live or latent; what a
  STEP file carries), then repaired at its cause in commits that touch the kernel
  alone. Its hand-back is read by the architect with the kernel's tests and the table
  of volumes before and after (N-085, not delegated).
- Running beside it: `picks` (Codex), `holes6` (Codex), review T of `trim2` (Codex),
  `measure`'s follow-ups (Claude).
- Next, as places free: review W of `measure` when its follow-ups are back (Codex);
  `delete4` (Claude); the viewport guard's ten minutes, `fillet2`, `edges2` (Codex).
