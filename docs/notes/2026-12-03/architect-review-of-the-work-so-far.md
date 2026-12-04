# The architect's review of the work so far (2026-12-03, 23:43)

Asked for by the owner: "do a review of all the work done so far and see if any
adjustments should be made. are the engineers working as you've expected. any
architectural updates needed? is everything on-track according to plan?" This is the
architect's own reading, from the repository, the notes of four days and what came back
from engineers, reviewers and testers. Numbers were measured on `main` at `663db4b3`.

## The verdict

The scope is far ahead of the plan and the quality is behind it. In four days the project
went from nothing to a part modeler with a constrained sketcher, some thirty feature
commands, a history, lasting names, STEP in and out, and crash recovery: 65 tags, 102
recorded decisions. The roadmap asked for "something usable every few days" and has had
something usable several times a day. But the grade that the owner's rule sets at 90 is
76, it has fallen for two batches (85, 83, 76), and v0.34 was tagged by me ninety minutes
before a review found three ways to lose work in it. As it was being run until this
evening the project was not on track to pass. With the three changes made today (repairs
only; a repair reviewed before it merges; tests that are tables and fail when the fault
is put back) I think it is, and the first evidence is tonight's: of the first eleven
reviews under the new rule, six found a fault that sent the work back, five of them
before it reached `main`.

## Is it on track according to the plan?

| The plan said | What happened |
| --- | --- |
| Thin versions, each usable, every few days | v0.1 to v0.34 in three days of building: 4 tags on the first day, 28, 27, then 6 today |
| A version is done when its demo script works; no gates (N-002) | Every demo script has always passed. Reviews then confirmed 7, 9, 16, 22 and 18 faults today in work whose tests and demos all passed. The demo script is a floor, not a measure |
| Timebox, then cut | Held for features. Not held for repairs: today about fourteen fix releases and seven repair branches against four new commands; most of the day's engineering repaired the night's |
| Feedback after each demo reorders the roadmap | Done: eight by-hand sessions ordered every batch since v0.30 |
| 90 of 100 passes (N-046) | 66, 72, 78, 85, 83, 76 |
| "Later": assemblies, drawings, other platforms | Not started, rightly |

The size of what exists: about 82,000 lines of product Rust (the window 31,000, the engine
29,000, the model 16,500, the viewport 5,700), 56,000 lines of tests (about 2,100 tests),
15,000 lines of demo scripts, on a vendored kernel of 608,000 lines that we do not change.

## Are the engineers working as I expected?

Better than I expected in three ways. They report honestly: "No" when it is no (the
digits, the sketch, Delete's table twice), and what was not run. They repeat a finding
before repairing it, and twice that showed the tester or me to be wrong. They find causes,
not symptoms: a downward cut measured wrong because it was built by a mirror; a centreline
that drifted because a converged solve was thrown away; a typed size lost to a refresh.

Worse than I expected in three ways, and these are what cost the day.

1. **Left to itself an engineer repairs the instance.** Three passes of one reviewer found
   the same three classes each time, one step to the side: a tool's pick left selected, a
   Delete that removes or moves what it did not name, Edges trusting a body that is not the
   exact one. Each brief had said "the class, not the instance". Saying it is not enough;
   the class has to be named by its lists and the test generated from them.
2. **An engineer's tests agree with its code.** About 2,100 tests passed while the reviews
   found 72 faults. The clearest case came tonight: a table of 108 cells written to hold
   Delete's class caught one of three known faults when they were put back, because 67
   cells built nothing real. Tests written by the author confirm what the author thought
   of.
3. **Everyone ran everything.** Each hand-back ran the whole suite and every demo; five at
   once put the machine at a load of 34, timed out tests and stretched "final checks" to
   an hour. Changed tonight.

Two more things about how I use them. The engineers who have been resumed all day carry
very long histories (three have spent more than 800,000 tokens over the day), and two of
tonight's weak hand-backs came from them; and the Claude reviewers are quick (six to twelve minutes where
the brief allowed forty) and need to be told to use the time. The Codex reviewer was
slower and found more of the far cases; with Codex stopped, the review is by the same kind
of engineer as the author, which is weaker, and the reviewer's habit of putting faults
back is what makes up for it.

And about me, since I am part of the system: three of my rulings today were wrong and
were caught by an engineer or a reviewer (a sketch on a face that cannot be named; "a
sketch's references say which part a cut means"; ranking snap targets by kind); I tagged
v0.34 against my own lesson; I ran seven to nine engineers until the owner capped them;
and I started the app with a real window once.

## The architecture: what holds, and what needs updating

What holds. The seam: no kernel type appears in the window, the viewport or the model
(checked again tonight: none), and every reviewer who looked found none added. The UI
thread: modeling runs on workers; nobody has found a build on the UI thread. The vendored
kernel has been changed twice, both small, both in the facade, both read by me. Files
open and save as the same bytes across forty-two file versions.

What needs updating. Each of the day's three repeated classes is the same structural
weakness seen from a different side: **a fact that many places read, guarded by
convention.**

1. **A tool's picks live in the person's selection.** 42 files of the window read the
   selection or the picks; the window's state is one object with about 130 public members,
   43 of them optional, many of those "some tool is in the middle of something". Tonight one function was made
   the only end of a tool's visit and a table of 584 cells holds it, but the picks are
   still in the selection ("about 40 builders" would change). That table is a fence round
   a design that should not need one. *Update: a tool owns its picks; the selection is
   only what the person selected.*
2. **"Which body is this?" is a flag that each reader must remember to check.** The
   window tests `exact` in 45 places and mentions a revision over 300 times. A late answer
   overwriting a typed size, Edges calling an edge lost on a preview, a click on a body no
   longer current, a build for an old document arriving in a new one: all are an answer
   about one body used as if it were another. *Update: the engine hands the window a body
   with what it is (preview, exact, final but approximate, failed; for which revision of
   which document), and a question that needs the exact current body takes a type that
   cannot be made from anything else.*
3. **The digits rest on the kernel's own measure, and it is wrong in three known ways.**
   Today's repair writes fewer digits where the measure is doubtful (crossed bores read to
   one decimal). The engine already has an exact integral of its own for imported bodies.
   *Update: measure native exact bodies with it, so that three decimals are true
   everywhere and the bound is not needed, with no change to the kernel.*

None of the three is started now: each is new machinery, and the owner's rule holds new
work until a review comes back clean. They are the first work after that, before any new
command, in that order.

Smaller: `crates/viewport/src/view.rs` (2,228 lines), `crates/model/src/document.rs`
(1,832) and `app/src/combine.rs` (1,754) are the three files most often in a merge
conflict; they are split when no branch is open in them. The limit that separates a slow
test from a hung one stands at 900 seconds and comes down once engineers no longer run
everything at once.

## The adjustments (decision N-103)

1. **A repair is done when its test fails with the repair taken out.** The engineer shows
   it in the hand-back; the reviewer does it again. Tables generated from the lists that
   define a class, built of real documents, asserting on what was built.
2. **One new command at a time**, when new work resumes: brief, build, review before the
   merge, a by-hand session on it, then the next. Never four side by side.
3. **Engineers run what they touched; the architect runs everything once on the merged
   tree; the release check runs alone.**
4. **A fresh engineer after the third round on one class**, briefed from the reviewer's
   report, in place of a fourth resume of a very long history.
5. **A reviewer's brief has three parts in a fixed order**: the known faults replayed, the
   faults put back, one step to the side; it lists every probe not run; and it is told
   that the time is to be used.
6. **The three architectural updates above are the next work after the first clean
   review**, ahead of the roadmap's features.
7. **No tag before the review of what is in it** (already N-100; N-098 was the mistake).

## What I expect next, and what it rests on

v0.34.1 is the repair of what the eighth session and the third review found. Seven pieces
are on `main`, each reviewed; four are out. When they are in: a release check, the
reviewer's hour, the tag, the ninth by-hand session. I expect the tester's three marks to
come back to about where the sixth session had them (the faults that cost v0.34 its marks
are the ones repaired), and the marks for the code and the record to rise because the
tables and the pre-merge review are now there. Passing 90 needs two things more that this
batch does not hold: the three structural updates, and the few missing habits that still
stop a SolidWorks user (a cylinder's outline in a sketch, a Plane's second face), which
are built and held or waiting.

## For the owner

- **Codex for reviews only?** The reviewer of the other kind found more than the Claude
  reviewers do. If the reason for stopping Codex allows it, one Codex session for the
  review before each tag would be the best use of it. Not started without your word.
- **The kernel's measure**: three known faults (a mirrored round face, faces integrated
  over fitted trims, an integral that depends on the drill's direction), written up in
  `reports/digits2-handback.md` and `reports/digits3-handback.md`. My proposal is update 3
  above, which avoids touching the kernel.
- **The tag `v0.34`** is kept, with its faults in the changelog. Say if you would rather it
  be removed.
