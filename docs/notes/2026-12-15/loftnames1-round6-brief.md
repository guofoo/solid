# loftnames1, round 6: the words for a copy, closed by construction (brief for a fresh Opus engineer), 2026-12-15

You are an engineer on Solid, a CAD application in Rust on Makepad. You take over a
branch that another engineer wrote through five rounds. You have none of its context
except what is written down, and that is deliberate (the rule of the house: after a
third round on one class of fault, the work goes to a fresh engineer, briefed from the
reviewer's report).

## Read first

1. `/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`: the rules of the
   house. All bind you. In short: you work only in your worktree and your folder; the app
   is started only hidden (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, private
   `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`) and ended with the remote client's `quit`,
   never a signal; the binary has no `--help` (`solid --help` or `solid` alone opens a
   real window on the owner's screen); never Open, Import, Save As or Export on a
   window, never Save a pathless document; no short bare word as a command (the shell
   has about 550 aliases: `patch`, `cc`, `gpristine` do damage; use `/bin/cp`,
   `/usr/bin/patch`, `git apply`, and `whence -w <word>` when unsure); a field's value is
   read whole with the node's `json=1` form, never from the compact tree, which cuts at
   40 characters; nothing is pushed or installed; no web request.
2. `/Users/edwardtan/git/solid-new/AGENTS.md` ("Done means", "Checking the running app").
3. In `/Users/edwardtan/git/solid-new/docs/DECISIONS.md`: **N-367** (this round's ruling,
   the last row; it is the law you build to), then N-359 and N-349 (the two earlier
   findings of the class), N-315 and N-319 (what the branch is for), N-294 (how a copy
   is named), N-342 and N-130 (what you run).
4. The reviewer's report you repair from:
   `/Users/edwardtan/git/solid-new/docs/notes/2026-12-15/review-be-loftnames1-fifth-read-report.md`
   with `review-be-evidence-fifth/` (its failing test `rim_words.rs`, the part
   `trial-control-hole.solid.unchecked` it runs beside, `errors.txt` with the ten red app
   tests). For how the branch got here: `docs/notes/2026-12-15/loftnames1-round5-handback-opus.md`
   and `docs/notes/2026-12-14/review-be-loftnames1-fourth-read-report.md`.

## Where

    worktree:    /Users/edwardtan/git/solid-new/.worktrees/new/trialA     branch `trial/loftnames1-port`, head `9853c6b7`
    your folder: /private/tmp/claude-501/s/283008210176/scratchpad/loftnames6/

This is the branch that merges. First `git merge main` there (`main` has moved by
documents and one changelog line; if the changelog conflicts, both pieces stand under
"v0.34.6 (in work, untagged)" and no line of `main` is lost). You commit on that branch.
Every cargo command and both gate scripts run with `CARGO_BUILD_JOBS=4
RUST_TEST_THREADS=4`, offline, and anything over a minute as a background task you can
stop. Never build in `/Users/edwardtan/git/solid-new` itself, and never touch
`/Users/edwardtan/git/mp`.

## The fault, and why a third patch is not wanted

A pick on a copy is described in words: "Hole 1, copy 3 of Circular Pattern 1", "the copy
in row 2, column 2 of Linear Pattern 1", "the copy of Mirror 1". A name carries, for each
repeat it lies in, the repeat's item and a slot (`SurfaceName::copies`,
`crates/engine/src/names.rs`), and `copy_label` (`crates/engine/src/pick_words.rs`) makes
the words from what the model says the repeat is (`Document::repeat_name`,
`crates/model/src/document.rs`, as a `RepeatName` of flags).

Three reads in a row found a number in those words that is nowhere on the part:
"copy 202" for a grid's copy (twice, by two routes), and now **"copy 5 of Hole 1" for the
second of two bores**. A Hole drilled at a sketch's points puts each point's id into the
name as its instance (`crates/engine/src/bindings.rs`, near `sketch_hole_points`; rightly,
so a pick stays on its bore when a point is added or deleted), and `copy_label` prints
id + 1 through the arm written for a pattern's copies, because that arm is the default.
On a Box this is as old as v0.34.5; on a Loft's side this branch's names bring it there.

Separately, round 5 added a flag `linear` and set it in two of the three places that
keep "what kind of repeat is this" (`RepeatName`, the engine's `NodeTag`, and
`Document::new_feature_tag`, which knows a Mirror by the text of its label). The preview's
tag and the committed recipe now differ and ten tests of `app/src/patterns/tests.rs` fail.

Each round repaired the route it was shown. This round closes the class.

## What to build (N-367)

**The law: a number in the words for a pick is one the window shows under the same
name, or one a person would count on the part.**

1. **One closed list of kinds of repeat**, made from the feature's kind in one place by a
   `match` with no default arm, so that a new kind of feature cannot compile without
   saying what it is. The committed recipe, the preview's tag and the words all read
   that one value: the three sets of flags go. The ten red tests are green because there
   is one maker, not because a flag was set in a third place.
2. **The words for an instance are one `match` over that list with no default arm.**
   Each arm maps its slot to its words and says in a comment which shown name or count
   its number is.
3. **A kind with no proven arm is said without a number** ("a copy of …"). That cannot
   be false. Use it rather than guess.
4. **A guard that reads the sources** (beside the others in `app/src/tests/sources.rs`,
   or the engine's or model's own, where it fits): no other place makes words from an
   instance's number. The Hole's own sentences in `crates/engine/src/bindings.rs`
   ("is 0.0001 mm from copy 201") are a known exception, listed for the next piece of
   work (`copysay1`): the guard names them as such, you do not repair them.
5. **The bore at a sketch's point is called by its point**, by the name the window
   already gives that point. Measure first, on hidden windows of this build: what does
   the Hole's notice call a point that lands off the part ("Point 202"?), what does the
   sketch call it in Edit Sketch (Properties, a constraint's list), and is that one
   numbering? Use that one name everywhere ("… / Hole 1 at Point 4 wall" or the form
   that reads best beside the existing words; propose it in the hand-back). If the
   window has no name for the point that a person can find, rule 3 applies. The same on
   a Box as on a Loft: it is one function.
6. **Old files:** a stored description with "copy 5 of Hole 1" or "copy 202 of …" opens,
   reads in Properties by the new words, and saves; say what happens to the stored text.

## The table (red first)

Generated from the lists that define the class, not from the routes found so far:
- the closed list of kinds, by
- every place an instance enters a name (find them all; today `add_instance` is called
  from `crates/engine/src/exact/names.rs` twice, and instances are made in
  `crates/engine/src/repeat.rs` and `bindings.rs`), by
- the picks (a face and an edge at least; the five of `crates/model/tests/gridwords.rs`
  where they apply), by
- the readings: the bar's words for the selection, Properties, the failure's notice, the
  stored description; before and after a reopen.

On documents made by the commands the window runs. It must hold: a Hole at points whose
ids are not in a row (a construction guide between them, as in the reviewer's part; a
point deleted and one added after the Hole), on a Box and on a Loft's side; that Hole
under each kind of repeat (two instances in one name); a Circular Pattern; a Mirror; the
existing grid cases (the 3,340 and 555 cells stay as they are and stay green). Expected
words are written by hand, never made by the function under test. Put the reviewer's
`rim_words.rs` in as a test with its part. Show the table red before the repair and say
which cells.

## Done

- The repair taken out alone (each of 1, 2, 4, 5 where it can be) fails its cells on
  content.
- Hidden windows of the release build: the reviewer's finding replayed (the two bores on
  the Loft's side, the bar, Chamfer's Properties, the file, reopen, a second Save's
  bytes), the same on a Box with three bores of a 202-point sketch if that is cheap, and
  one nested case.
- Runs at your final head: the build; **the engine's, the model's and the app's whole
  crates** (`cargo test --release --offline -p solid-engine --no-fail-fast`, `-p solid-model`,
  `-p solid`; the model's takes about 80 minutes and the app's about two to three hours
  at four threads: start them early and one after another, not together); the facade
  only if you touch `vendor/` (you should not); the guards that read the sources
  (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
  `tools/gate/volumes.sh`; `tools/gate/demos.sh`.
- The changelog's piece for this branch ("A Loft's sides have names", under v0.34.6)
  says what is true now, with the two things listed and not repaired: the Hole's own
  sentences, and a pattern deleted alone, which leaves its lost pick's words without the
  pattern.

**Scope.** No new feature, no change under `vendor/`, no change to what a pick binds to
(the instance stays the point's id): this round is about words and the one fact behind
them. If closing the class needs more than that, stop and say what, with the smallest
case.

## Hand back

Your last message is the report itself, in full (it is saved verbatim): the head and
commits; what the window calls a sketch's point and the words you chose; the closed list
and its arms; every place an instance enters a name; the table's lists, its size, the red
cells before; each take-out's failing cells; the windows' words; each run's command,
passed, failed, ignored, seconds; what you did not run; `git status --short` empty, every
hidden window you started ended with `quit` and seen gone, nothing of yours running. The
owner has a window of the app open and other agents have hidden ones: touch only what
you started.
