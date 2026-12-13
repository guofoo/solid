# Notes of 2026-12-13

The day's reviews, hand-backs, briefs and prompts, kept as they reached the architect
(AGENTS.md rule 12). The state before midnight is in `../2026-12-12/README.md`; decisions
are in `docs/DECISIONS.md` from N-266.

## State at 00:26 by the clock: the port handed back with its whole suite green (N-266)

- **`port1`:** head `cdf09fb0` on the updated platform (`port1-handback-opus-2.md`,
  `port1-zero-class-table.txt`): 2,648 tests passed, none failed; 39 volumes as recorded;
  34 demos. Review AQ's second read (Codex, the same session) started at 00:26
  (`review-aq-port1-second-read-prompt.txt`), in `.worktrees/new/reviewP` at `cdf09fb0`,
  with `.worktrees/reviewB` at the tag v0.34.3 for the old platform.
- **Waiting for an Opus place:** review AV of `closework1` (brief in
  `../2026-12-12/review-av-closework1-brief.md`; its worktree is `.worktrees/v017`,
  detached at `41d4de34`).
- **Running (five):** review AL's seventh read of `refgone2`, `seed1` round 5, review AQ
  of `port1` (Codex); review AU of `testtime1`, `smalls2` round 2 (Opus).

## State at 00:29 by the clock: `seed1` round 5 in; review AV of `closework1` started (N-266)

- **`port1`:** the kernel review that is the architect's is done for `cdf09fb0` (nothing
  under `vendor/` since the facade commit read in N-246; the volumes run by the architect:
  `port1-volumes-by-the-architect.txt`, 39 as recorded).
- **`seed1`:** round 5 handed back (`seed1-handback-codex-6.md`, head `cc3b7aab`, 840
  cells). Review AT's second read is written (`review-at-seed1-second-read-message.md`) and
  **not yet sent**: it waits for an Opus place; `.worktrees/reviewA` is to be moved to
  `cc3b7aab` first.
- **`closework1`:** review AV (Opus, fresh) started at 00:28 in `.worktrees/v017`.
- **Running (five):** review AL's seventh read of `refgone2`, review AQ's second read of
  `port1` (Codex); review AU of `testtime1`, `smalls2` round 2, review AV (Opus).

## State at 00:55 by the clock: review AL's seventh read not clean; round 8 sent (N-267)

- **`refgone2`:** the seventh read (`review-al-refgone2-seventh-read.md`,
  `review-al-7-evidence/`): no lost work and no wrong body; a wrong hint length and two
  false promises before a click. Round 8 (`refgone2-round8-message.md`) sent to the same
  Opus engineer, in `.worktrees/refgone2`. Afterwards review AL reads an eighth time
  (Codex, the same session; `.worktrees/audit` to be moved to the new head).
- **`seed1`:** review AT's second read still **not sent**: it waits for an Opus place.
- **Running (five):** review AQ's second read of `port1` (Codex); `refgone2` round 8,
  review AU of `testtime1`, `smalls2` round 2, review AV of `closework1` (Opus).
