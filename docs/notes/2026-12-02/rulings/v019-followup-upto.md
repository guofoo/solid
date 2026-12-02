You are back, and thank you for waiting: the account ran out of credit at 11:34 in the middle
of your work on Up to Next, Mirror's plane and the close prompt. Here is what happened since,
and one piece of work that is yours because you wrote Up to Next.

## What happened since

- Your unfinished work on `bh3ends` was committed as it stood and finished by another
  engineer: Up to Next now resolves each outline against the flat wall it meets and refuses
  a curved face "that the profile reaches" by name; Mirror waits for its plane; a cut that
  removes nothing says so (the allowance on exact volumes is capped at 0.0005 mm3); closing
  with unsaved changes asks Save, Do Not Save or Cancel. All of it is on `main`, tagged
  `v0.30.6`, with seven other repairs.
- `app/src/main.rs` was split (decision N-079): it is 334 lines, and its code lives in
  `layout.rs`, `state.rs`, `fields.rs`, `refresh.rs`, `replies.rs`, `picks.rs`,
  `file_commands.rs`, `commands.rs` and `actions.rs`, each with its tests beside it.
- A test or a demo script now waits for a fact, up to the seconds in
  `tools/gate/hang-seconds` (`GATE_WAIT`; `demos/lib/gate.sh`), never on a clock of its own
  (AGENTS.md, "Checking the running app"; decision N-078). Start an app of yours with
  `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` set to folders of your own.
- You are in the same worktree, now on a new branch `upto`, cut from today's `main`.

## The work: Up to Next along the tool's own profile, and into a bore (decision N-082)

The same designer came back and built three new parts. Up to Next failed them twice more
(the report: docs/notes/2026-12-02/by-hand-4-on-v0.30.6.md, the row for finding 6, and
findings F4 and F7; the parts: docs/notes/2026-12-02/by-hand-4/):

1. On the enclosure (`enclosure.solid`): a 20 x 10 rectangle on the flat back wall, Extrude
   Cut, End: Up to Next. Refused: "Up to Next could not clear the curved face (the blend of
   Chamfer 1) along the profile." Chamfer 1 is the 1 mm chamfer round the outer bottom edge,
   nowhere near the profile. The same cut inserted with Roll Back before the chamfer works
   and removes 600 mm3.
2. On the pillow block (`pillow-v1.solid`): a 6 mm circle on a plane 75 above Top, over the
   round boss, Extrude Cut, Up to Next, to drill an oil hole down into the 35 mm bore.
   Refused: "could not clear the curved face (the side of Extrude 1 along Arc 1)". The
   designer worked out a Blind depth of 13 by hand, and the intent was lost: when the boss
   rises, the cut no longer reaches the bore.

Read N-082. What must be true:

- **For a cut, Up to Next means: as far as the tool needs to go to leave the wall it first
  enters.** It is worked out along the tool's own profile (the swept outline itself, not a
  box round it), so a face the tool never reaches plays no part, whatever its shape.
- **The wall may be entered and left through round faces.** The oil hole enters the round
  outside of the boss and leaves into the round bore. Any depth between "all of the tool has
  left the first wall" and "some of the tool meets material again" gives the same body, so
  the end need not lie on a face: it lies in the gap. The body is exact, with the volume of
  the formula, and it follows: boss centre 45 to 60, bore 35 to 40, the plane higher.
- **It is refused, in words that name the face, only where the tool would enter material
  again before all of it has left the first wall** (a stepped wall, a rib behind the wall
  inside the outline). Say then what would work (Blind, Up to Face).
- For a boss, Up to Next still wants a flat face, and says so.
- Every acceptance check of the exact path stays; a body is never called exact that was
  not verified.

The neighbours, each tested: the enclosure's cut with the chamfer after it and before it,
and with a fillet in place of the chamfer; vents and the notch at wall 2 and 3 (your own
tests still pass); the oil hole off the boss's centre line, so that it leaves the wall
through the bore at a slant; a cut that starts inside the wall; a cut from a plane that
does not touch the part; a tool whose outline is half over the edge of the wall; two
outlines in one sketch that meet walls of different thickness; while rolled back; Undo and
Redo; an older file.

## Where others are

Six engineers are at work in other worktrees. One keeps edited profiles and Revolves exact
(the outline handed to the kernel, the Revolve's recipe). One makes patterns of cuts build
in time (the grouping of copies in `crates/engine/src/exact.rs`, the kernel's mass
integral). One builds a Hole at the points of a sketch (the Hole's code, `layout.rs`,
`actions.rs`, `commands.rs`). One repairs tests and the shutdown in `app/`. One repairs
sketch habits (the Line tool, the origin, sketch rows). Stay out of those where you can;
where you must change a file one of them lives in, make the smallest change and name it.

## The rules, as before (read them again)

- Edit files only in this worktree and in your report folder
  (/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019 ).
  Tools may write where they normally write. `../mp/makepad`, `../mp/relax` and `../solid`
  are read-only; the main checkout and the other worktrees belong to others.
- No network requests of any kind. No installs. No external crates. Builds are offline, with
  `CARGO_BUILD_JOBS=6`.
- Start the app only with its window hidden and folders of your own:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<report folder>/data SOLID_LOCK_DIR=<report folder>/locks ./target/release/solid --remote <file>`.
  Stop every app you start with `./target/release/solid-remote N quit` and confirm that it
  has gone. Never use kill or pkill. Never press Open, Import STEP, Save As or an Export
  button on a window, and never Save a document that has no path. Leave no process behind.
- Commit on `upto` only, with plain `git commit`. Never check out, merge into or commit on
  `main`. Never push. Never rewrite history.
- No kernel type appears in `app`, `crates/viewport` or `crates/model`.
- The changelog: bullets under the existing heading
  `## v0.30.7: the repairs for review E and the fourth by-hand session (2026-12-02)`. Leave
  `docs/` and `AGENTS.md` to the architect.
- Before you hand back, on a release build of the branch: `demos/v0.23.sh` five times in a
  row; every other `demos/*.sh` once; `cargo test --release --offline --no-fail-fast`; and
  on the hidden window the designer's two cases, each with a grabbed frame that you look
  at. A failure is reported as a failure, a skipped check as skipped.
- Timebox: about two hours. When time runs short, cut scope, stop at a clean commit and say
  what was cut.

## What to hand back

Your last message, and a copy in `report-upto.md` in your report folder, at most 300 words.
**Lead it with: "Can this be merged: Yes" or "No", and if No, exactly what stands in the
way.** Then: how the end is found now, in three sentences; per case above what happens,
with the volumes and the test that shows it; what is still refused and in which words; the
files you changed; the demo scripts you changed; what you did not do.
