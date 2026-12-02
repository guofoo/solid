# Notes of 2026-12-01

Saved at the owner's request, from the architect's session. The reports, reviews and briefs
here lived in a temporary session folder that a reboot clears. They are copies as written at
the time: paths inside them that point into that temporary folder (frames, logs, probes) may
no longer exist.

This file is a snapshot taken at 18:10 PST. Check `git tag`, `git branch -v` and
`git worktree list` before acting on it.

## What the owner decided today

| Decision | Recorded as |
| --- | --- |
| The restored Makepad B-rep kernel for v0.6; STEP as a later version of its own | N-035 |
| The "first feedback" list as the next work | N-036 |
| Codex agents run with the sandbox off | N-037 |
| Commits carry the owner's git identity | N-038 |
| Try Makepad's own capabilities to check the file panels and Quit | `reports/file-panels-and-saving.md` |
| "Stand down" at 11:05, lifted with "go" at 12:25 | |
| These notes saved as markdown files | `AGENTS.md` rule 12 |

## What was tagged today after "go"

Each tag followed a release build, every demo script and the whole test suite on `main`.

| Tag | What it adds | Gate |
| --- | --- | --- |
| `v0.11` | Pattern or mirror of a hole or a cut; a Hole placed by numbers; one Sketch Fillet radius for several corners | 11 scripts |
| `v0.12` | Sketch view without perspective; six views; section handle and On Face; dimension lines and arrows; point-to-face measure | 12 scripts, 712 tests |
| `v0.12.1` | File panels and Quit checked through AppKit; two fixes | 12 scripts, 713 tests |
| `v0.13` | An icon over the name on every toolbar button | 12 scripts, 714 tests |
| `v0.6` | The exact kernel in `vendor/`; a mesh preview first, the exact result after 200 ms of quiet (N-040) | 13 scripts, 742 tests |
| `v0.6.1` | Review and by-hand fixes in saving and export, the view, section and Measure, and the swap from preview to exact | 13 scripts, 785 tests |
| `v0.6.2` | The v0.6 review's fourteen findings in the exact path | 13 scripts, 808 tests |
| `v0.6.3` | Sketch Fillet with dimensions; patterns and mirrors of patterned features; the panel during a build; the last STL finding | 13 scripts, 844 tests |
| `v0.14` | "Names": a fillet, chamfer, shell or hole stays on its face or edge after an edit below (N-042) | 14 scripts, 877 tests |
| `v0.14.1` | The properties panel holds still; a file Solid wrote always reopens; a failed feature shows the body below it; refusals that say what to do | 14 scripts, 910 tests |
| `v0.14.2` | A fillet on a joined boss is exact, limits of 32, a reason for "about"; fourteen review findings in names and the kernel's checks | 14 scripts, 950 tests |

## What the checks found, and where it went

| Check | Result | File |
| --- | --- | --- |
| Independent review of v0.11 to v0.12.1 | 19 confirmed faults, two that lose work. Fixed in v0.6.1 and v0.6.3. | `review-v0.11-to-v0.12.1.md` |
| By-hand session on v0.13 | "Safe to show only with a guide". Fixed in v0.6.1 and v0.6.3, except a boss that merges by default (roadmap). | `by-hand-v0.13.md` |
| Independent review of v0.6 | 20 confirmed faults. Fixed in v0.6.1 to v0.6.3. | `review-v0.6.md` |
| By-hand session on v0.6.3 | "Close, but not without a guide yet": the panel shifted when the exact body arrived; many ordinary parts stayed "about". Fixed in v0.14.1 and v0.14.2, except a warning when a second copy opens the same file. | `by-hand-v0.6.3.md` |
| Independent review of v0.14 and the day's fixes | 21 confirmed faults, two that wrote a file Solid could not reopen. Fixed in v0.14.1 and v0.14.2. | `review-v0.14-and-fixes.md` |

Things on the way worth remembering:

- The first v0.6 branch tried the kernel first and fell back to mesh. Its own timing table
  (a bracket rebuilding in 590 ms instead of 70 ms) led to the two-phase design, N-040.
- The release gate failed once, on the combination of two branches that each passed alone:
  the v0.11 demo read a new Hole's `X` and `Y` before they were filled. The merge came off
  `main`, and the fix changed the product, not only the script
  (`rulings/gate-failure-v0.11-demo-race.md`).
- A feature an engineer added on their own initiative (keeping a failed pattern's last good
  recipe in the file) produced the day's worst fault, a saved file that would not reopen.
  It was ruled out, not repaired: nothing a build produces is stored in the document.
- Each fix round was checked by the next review for the neighbours of what it fixed, and
  each time some were found. The third review's prompt asks for exactly that
  (`rulings/review-prompt-v0.14.md`).

## In flight at 18:10

| What | Who | State |
| --- | --- | --- |
| The exact build's lost speed (about 3 s on the bracket and flange against 0.7 s at v0.6), and retrying a build that times out, on branch `v0143k` (worktree `.worktrees/v06`) | Kernel engineer, Codex session `01a232d7-a60e-7431-a5c3-856732af2d20` | Running. Ruling: `rulings/exact-build-time.md`. To be gated and tagged as v0.14.3. |

The merged branches `v011`, `v012`, `dialogs`/`stlfix` and their worktrees are kept until the
last by-hand session is back: Codex sessions `01a232d8-b0db-7f22-a6c1-61c3cccfe6cd`
(patterns, holes, Sketch Fillet, messages), `01a232d8-b29d-72f0-9919-f6ab05b24a21` (view,
section, the swap, the panel) and `01a232d6-f50f-7790-bffd-83518737d9d9` (saving, export,
STL).

## Still to do

1. Gate and tag v0.14.3 when the kernel engineer hands back.
2. A last by-hand session on that tree before it is shown (decision N-032).

## Open with the owner

- Clicking Open, Save or Replace inside Apple's own file panel is still unverified. The
  owner can click through them, or approve the use of the terminal's computer-use tools on
  their desktop for it.
- `.worktrees/v06-kernel` (the uncommitted kernel trial, superseded by the vendored code) and
  branch `v05-solver` (a spike) can be removed when the owner agrees.
- What comes next is the owner's and the stakeholders' call: `docs/ROADMAP.md` proposes a
  sketch that follows its face, then STEP export.

## What is in this folder

- `review-*.md`: the three independent reviews, as written by the reviewers.
- `by-hand-v0.13.md` and `by-hand-v0.6.3.md`: the two by-hand sessions' reports, and where
  each finding went.
- `reports/`: each engineer's own report as it stood at the end of its last round, the kernel
  trial's, and each engineer's last hand-back message (`last-handback-*.md`).
- `rulings/`: what the architect asked for: the briefs for each version, the rulings on each
  review finding and by-hand finding, the merge and gate-failure instructions, the reviewers'
  prompts, and the environment rules every sandbox-off agent is given.
