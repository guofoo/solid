# barfit4, stage 1: a measurement (to a fresh Codex engineer, gpt-6.3-astra, high effort), 2026-12-14

You are an engineer on Solid, a 3D CAD application in Rust on Makepad. This stage is a
**measurement: you change no source file and commit nothing.** You find out how far three
faults of the status bar reach, what causes each, and what a repair would have to do, and
report. I rule on the laws after your report; the repair is your second stage.

    worktree: /Users/edwardtan/git/solid-new/.worktrees/new/port1   (branch `barfit4` at `d04536fa`; build the release app here)
    report folder: /private/tmp/claude-501/s/283008210176/scratchpad/codex/barfit4/   (the report is `report.md`; parts under `parts/`, scripts, outputs, pictures)

`d04536fa` is `main` after the port to the updated platform (decision N-354 in
`docs/DECISIONS.md`) with the branch `chainsay1` merged, which is read clean and merges
next: its longer receipts are part of what you measure. A worktree under
`.worktrees/new/` builds against the platform as it stands; nothing else is needed.

The rules of the house are at the end of this brief. Read them first; every line binds
you. Three of your own. **The binary has no `--help`: `solid --help`, `solid` alone or
any flag it does not know opens a real window on the owner's screen.** The app is started
only hidden: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<yours> SOLID_LOCK_DIR=<yours>
<worktree>/target/release/solid --remote <a file path>`, driven with
`target/release/solid-remote <pid> ...`, ended with its `quit` and seen gone with pgrep;
never `kill` or `pkill`. **Never Open, Import STEP, Save As, Export STL or Export STEP,
and never Save on a document without a path.** And every cargo command has
`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in its environment.

## What the bar is held to already

Read these rows of `docs/DECISIONS.md` before the code: N-283 (ruling 3: at most three
lines of everything together; a status is made of pieces, the receipt, the rows' pieces,
what a worker reported; only a row's piece is ever left out, whole, and the status then
closes with "There is more: select a marked row in the tree to read it"), N-289 (a row's
notice is shown whole in its panel), N-321 (`barfit1`: one fit, from the whole message,
the hint's words and the bar's width, nothing last drawn), N-330 (`barfit2`: the status
has its fit first; the sketch's readout stands beside it on its last line where it fits
whole, otherwise on a line of its own below, otherwise in what is left of the third line;
whole, or ending after a whole word or number with "…"), N-333 and N-335 (`barfit3`).
The code is `app/src/refresh.rs` (`STATUS_MORE`, `StatusPieces`, `fit_bar`, `hint_room`,
`bar_shows`, `sketch_readout`), its tables `app/src/refresh/tests/bar_fit.rs` and
`bar_history`.

## The three faults

**A. The closing sentence names a step already taken.** The sixteenth by-hand session
(`docs/notes/2026-12-14/by-hand-16-report.md` finding 3, `by-hand-16-followup.md`; parts
in `docs/notes/2026-12-14/by-hand-16-parts/`, named `.solid.unchecked`: copy and rename
to open one): at 760 points wide, with a Linear Pattern whose copies land off the part,
the bar reads "Count 6. There is more: select a marked row in the tree to read it"
**while that pattern's row is the one selected.** New on v0.34.5 (v0.34.4 ran the notice
off the window's edge). The same notice says "Copy N lands off the part… check the
pattern's spacing" once for every copy.

**B. No readout after Finish Sketch when a row's notice is on the bar.** The same report,
finding 2: the first Finish of a new sketch with closed outlines and an open path, ended
by Escape on the part: Sketch 3 (24 degrees of freedom) at 760 and Sketch 6 (7) at 1320
got no readout though the bar had lines free; the same sketch finished again shows it.
The follow-up: without a row's notice on the bar both builds show the readout; with a
pattern's off-part notice on it neither does, and the bar uses one line. The same on
v0.34.4.

**C. What a longer receipt costs a narrow bar.** Review BJ of `chainsay1`
(`docs/notes/2026-12-14/review-bj-chainsay1.md`, section 5; evidence in
`review-bj-evidence/`: `fit.txt`, `parts/stack.solid`, `windows/stack-{main,trial}/`):
at 760 the navigation hint goes from 381 points to 151 or to nothing, and with three
failed features the third notice gives way to the closing sentence where `main` showed
it. Inside the three-line rule; what I want to know is what could be given back.

## What to measure

**1. The closing sentence, as a class.** From the code: every way a status comes to end
with `STATUS_MORE`. On hidden windows at 760, 1000 and 1320 points wide: documents with
one, two and three rows that carry a notice (a pattern off the part, a failed Fillet, a
failed Chamfer, a sketch that lost its edge, what else marks a row: take the list from
the code), by what is selected when the status is made and after (the row whose piece
was left out; another marked row; an unmarked row; nothing; a sketch open). For each
cell: the bar's words, which pieces were left out, **whether the sentence tells the
person to do what is already done**, and whether doing what it says does show the rest
(is the notice whole in that row's panel at that width? does the bar change when the row
is selected?). Count the cells by sort and name the false ones.

**2. One notice that says a sentence once per copy.** How long a pattern's notice grows
with the number of copies off the part (6, 12, 50), where it is built, and which other
notices are built by repeating a sentence per item. Measure only: the words of
`app/src/patterns.rs` are being changed on another branch (`loftnames1`, how a copy is
named), so say what a repair would touch and do not plan to touch it yet.

**3. The readout after Finish Sketch, as a class.** From the code: every exit of a sketch
(the toolbar's Finish Sketch, Escape on the part, Return, another command's press, a
click on a row, Save) and every status that can stand on the bar when it is taken (none;
a receipt; a row's notice; three rows' notices; a worker's report arriving after). On
hidden windows at the three widths, with sketches that are fully defined, under-defined,
and of closed outlines with an open path (the by-hand case): is the readout shown, whole
or cut, on which line, how many lines the bar uses and how many it could have used. For
every cell where it is missing with room free: **the cause in the code**, traced (which
call drops or never makes it; `sketch_readout = None` is at `refresh.rs` line 302), and
why a second Finish shows it. Say whether the two by-hand cases are one cause.

**4. What a receipt costs.** At 760: the twenty longest receipts the window can make
(take the makers from the code; build the state for each on a hidden window where you
can, and say which you only measured as text), the lines each takes alone, what is left
for the hint, and with one and three marked rows which notice is the first left out.
Mark the receipts that say a feature's name twice ("Created Fillet 2. Fillet 2 runs on
from it round the edges tangent to it: 7 edges, 141.115 mm in all") and what each would
take if it said it once.

**5. The tables that should have held this.** `bar_fit` and `bar_history` are generated
from lists. For each of A and B: is the state in a list; if it is, why the cell passes;
if it is not, which list lacks it. One lesson of today (decision N-348): a table that
sets the state itself behind the place where the window makes it does not hold the
window. Say where each table enters.

**6. Where the repairs would be built, and how large.** No code: the functions, whether
one place serves each fault, and what a table for each would be generated from. For A,
propose the words: what the bar should say when every piece left out belongs to the
selected row, when some do, and when none does. My leaning, to be tried by what you
find: the closing words say where the rest can be read from where the person stands and
never name a step already taken; the readout is shown by N-330's placement at every exit
of a sketch whatever else is on the bar; a receipt names its feature once.

## The report

`report.md` in your folder, and its substance as your last message in at most 500 words:
for each of A, B and C the count of cells by sort with the false or missing ones named,
the cause, what a repair touches and how large; the words you propose for A; what the
tables lacked; what you could not measure. Every hidden window ended with `quit` and
seen gone; the tree clean (`git status --short` empty) and nothing of yours running. No
source file changed, nothing committed.
