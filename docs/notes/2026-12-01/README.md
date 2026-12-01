# Notes of 2026-12-01

Saved at the owner's request, from the architect's session. The reports, reviews and briefs
here lived in a temporary session folder that a reboot clears. They are copies as written at
the time: paths inside them that point into that temporary folder (frames, logs, probes) may
no longer exist.

This file is a snapshot taken at 14:15 PST. Check `git tag`, `git branch -v` and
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

## What was tagged today after "go"

Each tag followed a release build, every demo script and the whole test suite on `main`.

| Tag | What it adds | Gate |
| --- | --- | --- |
| `v0.11` | Pattern or mirror of a hole or a cut; a Hole placed by numbers; one Sketch Fillet radius for several corners | 11 scripts |
| `v0.12` | Sketch view without perspective; six views; section handle and On Face; dimension lines and arrows; point-to-face measure | 12 scripts, 712 tests |
| `v0.12.1` | File panels and Quit checked through AppKit; two fixes | 12 scripts, 713 tests |
| `v0.13` | An icon over the name on every toolbar button | 12 scripts, 714 tests |
| `v0.6` | The exact kernel in `vendor/`; a mesh preview first, the exact result after 200 ms of quiet (N-040) | 13 scripts, 742 tests |

## What the checks found

| Check | Result | File |
| --- | --- | --- |
| Independent review of v0.11 to v0.12.1 | 19 confirmed faults, two that lose work | `review-v0.11-to-v0.12.1.md` |
| By-hand session on v0.13 | "Safe to show only with a guide"; a dimensioned rectangle cannot have its corners rounded | `by-hand-v0.13.md` |
| Independent review of v0.6 | 20 confirmed faults, several that build or export the wrong shape silently | `review-v0.6.md` |

## In flight at 14:15

Nothing below is merged. It is to be merged and gated together as `v0.6.1`.

| Branch (worktree under `.worktrees/`) | Engineer's Codex session | State |
| --- | --- | --- |
| `dialogs` | `01a232d6-f50f-7790-bffd-83518737d9d9` | Done, both rounds: Save never replaces a file it did not read or write; export uses the same writer and runs off the UI thread; STL slivers no longer refuse an export. Reports ready to merge. |
| `v012` | `01a232d8-b29d-72f0-9919-f6ab05b24a21` | Rounds one and two done (seven review findings; Measure's label, smooth axes, Escape). Round three running: picks, commands and Measure when the exact result replaces the preview. |
| `v011` | `01a232d8-b0db-7f22-a6c1-61c3cccfe6cd` | Round one done (ten review findings). Round two running: Sketch Fillet with dimensions, mirrors of patterned features, the panel during a build. |
| `v06fix` (worktree `v06`) | `01a232d7-a60e-7431-a5c3-856732af2d20` | Running: fourteen findings of the v0.6 review in the engine and the kernel facade. |
| `v014` (same worktree, parked) | same session | v0.14 "Names", stopped by the architect after three commits and a work-in-progress commit, to put the v0.6 review first. Resumes after `v0.6.1`. |

## Still to do

1. Merge the four fix branches, gate, tag `v0.6.1`, write its changelog entry.
2. Resume v0.14 "Names" (a feature stays on its face or edge after a large edit).
3. A by-hand session on the final tree before it is shown (decision N-032).

## Open with the owner

- Clicking Open, Save or Replace inside Apple's own file panel is still unverified. The
  owner can click through them, or approve the use of the terminal's computer-use tools on
  their desktop for it.
- `.worktrees/v06-kernel` (the uncommitted kernel trial, superseded by the vendored code) and
  branch `v05-solver` (a spike) can be removed when the owner agrees.

## What is in this folder

- `review-*.md`: the two independent reviews, as written by the reviewers.
- `by-hand-v0.13.md`: the by-hand session's report, and where each finding went.
- `reports/`: each engineer's own hand-back report, and the kernel trial's.
- `rulings/`: what the architect asked for: the briefs for each version, the rulings on each
  review finding and by-hand finding, the reviewers' prompts, and the environment rules every
  sandbox-off agent is given.
