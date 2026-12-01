# Notes of 2026-12-01

Saved at the owner's request, from the architect's session. The reports, reviews and briefs
here lived in a temporary session folder that a reboot clears. They are copies as written at
the time: paths inside them that point into that temporary folder (frames, logs, probes) may
no longer exist.

This file is a snapshot taken at 16:05 PST. Check `git tag`, `git branch -v` and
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

## What the checks found, and where it went

| Check | Result | File |
| --- | --- | --- |
| Independent review of v0.11 to v0.12.1 | 19 confirmed faults, two that lose work. All fixed in v0.6.1 and v0.6.3. | `review-v0.11-to-v0.12.1.md` |
| By-hand session on v0.13 | "Safe to show only with a guide". Fixed in v0.6.1 and v0.6.3, except a boss that merges by default (roadmap). | `by-hand-v0.13.md` |
| Independent review of v0.6 | 20 confirmed faults. All fixed in v0.6.1 to v0.6.3. | `review-v0.6.md` |

Two things on the way worth remembering:

- The first v0.6 branch tried the kernel first and fell back to mesh. Its own timing table
  (a bracket rebuilding in 590 ms instead of 70 ms) led to the two-phase design, N-040.
- The release gate failed once, on the combination of two branches that each passed alone:
  the v0.11 demo read a new Hole's `X` and `Y` before they were filled. The merge came off
  `main`, and the fix changed the product, not only the script: the status now says
  "Preparing Hole 2 coordinates" until the fields can be used
  (`rulings/gate-failure-v0.11-demo-race.md`).

## In flight at 16:05

| What | Who | State |
| --- | --- | --- |
| v0.14 "Names" on branch `v014` (worktree `.worktrees/v06`) | Kernel engineer, Codex session `01a232d7-a60e-7431-a5c3-856732af2d20` | Resumed at 15:20 from parked work. Brief: `rulings/brief-v0.14-names.md` and `rulings/brief-v0.14-names-resumed.md`. |
| By-hand session on `v0.6.3` (worktree `.worktrees/wander5`) | An Opus subagent | Running. Findings only. It is asked above all how the two-phase build feels in use. |

The merged branches `v011`, `v012` and `dialogs` and their worktrees are kept until the
by-hand session is back, so that findings can go to the engineers who wrote the code: Codex
sessions `01a232d8-b0db-7f22-a6c1-61c3cccfe6cd` (patterns, holes, Sketch Fillet),
`01a232d8-b29d-72f0-9919-f6ab05b24a21` (view, section, dimensions, the swap) and
`01a232d6-f50f-7790-bffd-83518737d9d9` (saving and export).

## Still to do

1. Act on the by-hand session's findings.
2. Gate and tag v0.14 when the kernel engineer hands back.

## Open with the owner

- Clicking Open, Save or Replace inside Apple's own file panel is still unverified. The
  owner can click through them, or approve the use of the terminal's computer-use tools on
  their desktop for it.
- `.worktrees/v06-kernel` (the uncommitted kernel trial, superseded by the vendored code) and
  branch `v05-solver` (a spike) can be removed when the owner agrees.

## What is in this folder

- `review-*.md`: the two independent reviews, as written by the reviewers.
- `by-hand-v0.13.md`: the first by-hand session's report, and where each finding went.
- `reports/`: each engineer's own report as it stood at the end of its last round, the kernel
  trial's, and each engineer's last hand-back message (`last-handback-*.md`).
- `rulings/`: what the architect asked for: the briefs for each version, the rulings on each
  review finding and by-hand finding, the merge and gate-failure instructions, the reviewers'
  prompts, and the environment rules every sandbox-off agent is given.
