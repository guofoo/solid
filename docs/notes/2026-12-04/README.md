# Notes of 2026-12-04

The batch in work is v0.34.1 (repairs only; decisions N-099 to N-103). Its reviews,
hand-backs and briefs are in `../2026-12-03/` (the batch began there and its files stay
together); this folder holds what begins today.

## State at 17:26: picked up after a restart of the machine

- The machine was restarted at about 14:40 (the last commit before it: 05:45). Every
  agent of the session and the session's scratch folder were lost; nothing else was:
  every merge, review, hand-back and brief had been committed. The new scratch folder is
  `/private/tmp/claude-501/s/283008210176/scratchpad` (`run/gate5.sh` is the release
  check, rewritten there).
- **On `main` (`2d48dd98`)**: sixteen pieces of v0.34.1, each reviewed (the list is in
  `../2026-12-03/README.md`, "State at 02:50", plus `digits4` at 03:32 and `delete6` at
  05:24).
- **Not merged**: `hole3` (a repeater's copies; four reviews; the fourth,
  `../2026-12-03/review-k-repairs-before-merge.md`, last section, holds it for untrue
  words on the designer's own case and for copies that land on each other counted as
  cut); `sketch8` (new capability, held by N-101).
- **Started at 17:25, three of the five places**, all Claude (Opus 5.5, high effort):
  a fresh engineer on `hole3` (`../2026-12-03/rulings/hole5-brief.md`, `.worktrees/v017`);
  a full check of `main` as it stands (`run/gate5.sh v0.34.1-pre`, `.worktrees/gate`);
  a fresh reviewer's hour on the merged whole, decision N-100's condition for the tag
  (`../2026-12-03/rulings/review-m-brief.md`, `.worktrees/v018`).
- **Then**: `hole3` reviewed and merged; the release check on that tree; the tag
  `v0.34.1`; the ninth by-hand session (`../2026-12-03/rulings/by-hand-9-brief.md`; its
  work folder has to be made again from `../2026-12-03/by-hand-8/`); the eighth grade.
- **A file found in the repository's root, `prompt.txt`** (untracked, written at 11:28):
  "after continuing, start using more new codex workers and less opus workers as each one
  completes - around 50%/50% ratio". Decision N-102 stops Codex until the owner says
  otherwise, and a file on disk is not the owner saying so in the session: not acted on;
  the owner was asked. The file was left as it is.
- Another session of the owner's is building in the platform checkout (`../mp/makepad`,
  unchanged at `15cf31c3a`; `../mp/relax` at `dec2c5b01`): not touched.

## State at 17:58: the review of the merged whole holds the tag for one loss of work

- **Review M** (a fresh Claude reviewer, 17:25 to 17:55; `review-m-merged-whole.md`, probes
  in `review-m-probes/`). Every fault that held the last tag is held on the merged tree,
  on the hidden window, by the saved file (a cancelled Plane, a Revolve's axis list left,
  Use Pick then Plane, a Loft's and a Sweep's receipt, a recent file opened while a tool
  waits, "Delete ... only" on the designer's plate with its repair, the sheave's Revolve
  Cut by two new routes, the clamp step by step with its STEP file). Six of the seven
  pairs where repairs meet hold. All the tables pass on `main`, and three faults put back
  fail them.
- **M1, a loss of work, new since v0.34**: with Edges open on one Fillet, a row or a
  part's heading pressed in the tree is selected in the status's words only; the
  selection from before Edges is put back over it, and Delete (or Shift+Delete) removes
  what the person did not choose, a whole part in the worst case. It is where "Edges is a
  visit" meets "leaving a tool leaves what you had selected"; no table held it.
- **Sent at 17:57 to a fresh engineer** (`visit5-brief.md`; `.worktrees/fixhist`, branch
  `visit5`): what the person selects while a tool is open is what is selected; one
  invariant asserted after every step of the visit's table (what the status says is
  selected, what the tree lights, what Properties shows and what Delete would remove are
  the same); the exit "a row or a heading pressed in the tree" for every tool and stage.
- The record corrected: the changelog said the clamp read 51127.8 "after the bore went
  to 24"; that figure is the clamp after the designer's whole change (bore 24, height 40,
  width 56); with the bore alone at 24 it reads 38310.3.
- Running, three of five: the full check of `main` (since 17:24), `hole3`'s fresh
  engineer, `visit5`.

## State at 18:32: the full check of `main` found one demo that the digits' rule changed

- `run/gate5.sh v0.34.1-pre` on `2d48dd98` (17:24 onward, the machine shared with two
  agents and the owner's other session): 33 of 34 demo scripts passed; **`demos/v0.6.sh`
  failed**: its cylinder built from triangles is expected to show "565 mm3" and now reads
  "about 565.5 mm3" (true 565.487), since the facets' bound merged at 03:32 keeps an
  evenly cut body's estimate to the tenth. Neither that branch's engineer nor its
  reviewer had run every demo (they ran v0.20 and v0.34; the architect's merge check
  v0.20, v0.21 and v0.34). The expectation was changed with its reason, the demo run
  once on `main`: it passes (`demos/v0.6.sh`, committed). The whole suite: 2,163 passed,
  0 failed, 8 ignored. `demos/v0.34.sh` twice more: passed.
- **What this says about the practice**: "engineers run the demos of what they touched"
  (N-103) missed a demo that an engineer did not know it touched. From now the
  architect's check of a merged tree runs every demo, not a chosen few; it is twelve
  minutes.
- `visit5` handed back (the repair of M1; `visit5-handback.md`) and is being reviewed on
  its branch by the reviewer who found M1.

## State at 22:22: every repair is on `main`, the release check passed, the last review and the ninth by-hand session are running

- **`visit5` merged at 20:37** (`a28de280`) after its second review came back clean
  (`review-m-visit5-second-round.md`): the three findings repaired; the one case its
  engineer said could not be held (a face picked with no tool open) judged a known
  problem and not a loss of work: Delete asks, and Properties edits only the row it
  shows. **`hole3` merged at 21:11** (`d9c38650`) after its sixth review came back clean
  (`review-m-hole3-second-round.md`): copies taken in order, each measured against the
  body after the ones before it. Decisions N-104 (the repeater's rule) and N-105 (what is
  on the screen is what Delete acts on; the review of the merged whole is a condition of
  every tag; every demo on every merged tree).
- **The release check** (`run/gate5.sh v0.34.1` on `78c3a2f7`, alone, 21:11 to 22:20;
  `release-check-v0.34.1.txt`): 34 of 34 demo scripts; 2,176 tests passed, 0 failed, 8
  ignored; `demos/v0.34.sh` four more times, passed; the solver comparison, 716 passed;
  39 volumes as recorded; nothing left running. `main` since that commit differs only in
  notes, `AGENTS.md` and `docs/DECISIONS.md`.
- **The owner on Codex, at about 22:00**: "the file is the further notice, follow it"
  (`prompt.txt`: more new Codex workers and fewer Opus as each completes, about half and
  half). Decision N-106; `AGENTS.md` changed. The architect had asked before acting on a
  file found on disk.
- **A slip, twice**: `git add -A` swept the owner's `prompt.txt` into a commit at 20:37
  and again at 22:00. Untracked again both times (`78c3a2f7`, `c4d5af49`), and now named
  in `.git/info/exclude`. The file was never changed. Its one line is in the local
  history; history is not rewritten; nothing is pushed.
- **Running, two of five, one of each kind**: review N, a Codex reviewer
  (`gpt-6.2-astra`, high; session `01a244dc-d4bd-72d1-981d-ccad015a3349`;
  `.worktrees/reviewB`; brief `review-n-brief.md`) on the final tree: where the last two
  merges meet, the losses that have held a tag, three tables one step past, three new
  parts. Its verdict decides the tag. The ninth by-hand session, a Claude designer
  (`by-hand-9-brief.md`; the build in `.worktrees/tester` at `c4d5af49`), on the same
  tree; a loss of work found there holds the tag too.
- **Written and waiting for a clean review**: `picks-brief.md`, the first structural
  change (N-103, update 1): a tool owns its picks, the selection is only what the person
  selected; three stages, each of which could merge alone.

## State at 22:25: four of five places, two of each kind

- Review N (Codex, `gpt-6.2-astra`; session `01a244dc-d4bd-72d1-981d-ccad015a3349`;
  `.worktrees/reviewB`), since 22:20. The ninth by-hand session (Claude), since 22:21.
- **`measure`** (a Claude engineer; `.worktrees/v019`, branch `measure`;
  `measure-brief.md`), since 22:24: an exact body measured by the engine's own integral;
  stage 0 is a table of closed forms against three measures and decides whether stage 1
  is done at all.
- **`picks`** (a Codex engineer, `gpt-6.2-astra`, high; session
  `01a244e0-7da6-7491-9093-c07be4fba422`; `.worktrees/v015`, branch `picks`;
  `picks-brief.md`; its last message will be in the scratch folder under
  `codex/picks/last.txt`), since 22:24: a tool owns its picks; three stages.
- Decision N-107 records why these two start before the tag and what waits.

## State at 22:50: five of five places, two Codex and three Claude

- `picks` stage 1 handed back at 22:48 (`picks-handback.md`): moves only, commit
  `fdbbb392`; half the demos not run (the engineer's own wrapper refused the demos'
  command-line exports); my staging was wrong in one place, so stages 2 and 3 are one.
  **The same Codex session resumed at 22:50** for that stage (follow-up in the scratch
  folder, `codex/picks/followup-2.txt`; the launcher is `run/codex-resume.sh`).
- **Stage 1 in review** by a Claude reviewer (`.worktrees/v016`, detached at `fdbbb392`;
  scratch `reviewP`): every demo and the app's tests on that commit, the diff read as a
  proof that it is moves only, the guard's faults put back, the five losses that have
  held a tag. It merges after the tag of v0.34.1, if clean.
- Still running: review N (Codex), the ninth by-hand session (Claude), `measure`
  (Claude).

## State at 23:15: five of five places, three Codex and two Claude

- `picks` stage 1 reviewed clean at 23:13 (`review-p-picks-stage1.md`): moves only,
  34 of 34 demos. It merges after the tag. Two things from the review go to the
  engineer with its next message (in `picks-handback.md`).
- **`viewsplit`** (a Codex engineer, `gpt-6.2-sol`, high; session `01a2450e-e68d-7f52-90e5-b1a5c6b0886d`;
  `.worktrees/reviewA`, branch `viewsplit`; `viewsplit-brief.md`), since 23:15:
  `crates/viewport/src/view.rs` (2,228 lines) split by concern as moves only, while no
  branch is open in it.
- Still running: review N (Codex, since 22:20), the ninth by-hand session (Claude, since
  22:21), `measure` (Claude, since 22:24), `picks` stages 2 and 3 as one (Codex,
  resumed 22:50).

## State at 23:40: review N holds the tag; five of five places, three Codex and two Claude

- **Review N** (Codex, 22:20 to 23:35; `review-n-final-tree.md`, probes in
  `review-n-probes/`, parts and logs in `review-n-work/`): "Hold v0.34.1". Nine
  confirmed findings: N8, a loss of work (Delete on a face of a Boolean's tool asks
  nothing); N6, N2, N9, wrong parts in repeated Holes; N3, N1, wrong numbers; N4, N7,
  wrong behaviour; N5, the record. Every earlier loss of work replays as held; three
  new parts match their hand figures. Decision N-108.
- **The ninth by-hand session** (Claude, 22:22 to 23:20; `by-hand-9-on-v0.34.1.md`):
  21, 21 and 14. Who has what: `by-hand-9-assignments.md`.
- **`picks` stage 1 merged at 23:37** (`deab7cf3`; the merged tree is the reviewed
  commit's tree, so its 34 demos and 880 app tests stand for it). **The `picks`
  engineer was stopped and resumed at 23:38** (the same Codex session; follow-up in
  the scratch folder, `codex/picks/followup-3.txt`) with N8, N7, the designer's
  Escape case and the stage 1 reviewer's warning folded into its stage.
- **`holes6`** (a fresh Codex engineer, `gpt-6.2-astra`, high; session `01a24525-42ef-7441-9e49-3397d7c7863f`;
  `.worktrees/v017`, branch `holes6`; `holes6-brief.md`), since 23:40: N6, N2, N9,
  N1, N4 and the shortcut and words of N3.
- **`trim2`** (a Claude engineer; `.worktrees/fixhist`; `trim2-brief.md`), since
  23:26: the designer's first finding.
- Still running: `measure` (Claude, since 22:24), `viewsplit` (Codex, since 23:15).
- **Waiting for a place**: the written digit of N3 and the designer's "about 55000"
  (to the `measure` engineer with its next message); Edges' total length; Delete's
  "only" and the failed mark; the status's words; the lever's fillet; then the Circular
  Pattern's axis after `picks`.
