# Brief: v0.13 "Icons" on the toolbar

## The bigger picture

"Solid" is a SolidWorks-class 3D CAD application in Rust on the Makepad framework, built
MVP-style: small versions a person can actually use, each shown to stakeholders. Tagged so far:
v0.1 to v0.10.6. Its toolbar is three rows of text buttons (and two more rows in sketch mode),
about sixty in all. A CAD user finds a command by its picture; a wall of words reads as a
prototype, and stakeholders see the toolbar before anything else. The old project drew 103
icons of its own. This version puts icons on the buttons.

You build it whole: app, on-window check, changelog. It is judged by eye, by me, on the
frames you grab. I am the architect. The rulings say what must be true afterwards; how is
yours. If a ruling is wrong against the code or the platform, tell me what you found.

## Where things are

- You are in a git worktree on branch `icons`, cut from `main` (v0.10.6).
- Read first: `AGENTS.md`, `README.md`, `docs/ARCHITECTURE.md`.
- The icons: `../solid/resources/icons/*.svg` (103 files, the owner's own work; `../solid` is
  read-only, so copy what you use into this repository, under `app/resources/icons/` or where
  the platform expects resources). Rule 7 of `AGENTS.md`: note the source commit of `../solid`
  in `docs/DECISIONS.md` as one new row at the end of the table (the next free N number at the
  time you write it; other engineers are not adding rows).
- The toolbar is in `app/src/main.rs` (Makepad's script DSL). How the platform draws an icon
  on a button, and which SVG features it supports, is for you to find in `../mp/makepad`
  (`widgets/`, `draw/`, the examples; read-only, never edit).
- **Other engineers are working right now** on other branches. One adds `Back`, `Bottom`,
  `Left` and `On Face` buttons to the first toolbar row and a handle to the section view; one
  adds a check box, two fields and a button to the properties panel. **Add, do not
  rearrange**: keep the order and the ids of the buttons, change each button's definition as
  little as the icon needs, and prefer one shared button style over sixty edited ones, so that
  a new button from another branch picks the style up with a one-line change.
- `demos/*.sh` drive the real window and are the regression net. They find a button by its
  accessible name (`role=button name="Extrude Cut"`), read status texts, and some click at
  window positions and check pixels of grabbed frames.

## Rulings

1. **Every toolbar button shows an icon and keeps its name.** The name stays visible (small,
   under or beside the icon, as in SolidWorks' command bar) and stays the button's accessible
   name, exactly as today. A button that has no fitting icon among the 103 gets the nearest
   honest one or a simple one you draw in the same style (same grid, stroke and corner
   treatment); never a misleading one. List which buttons got which file and which you drew.
2. **The rows fit.** At the window's starting size every row fits with nothing cut off, and
   the 3D view does not lose more than about 30 points of height against today. If icon over
   name cannot fit, use icon beside name, or smaller names; show me the choice on a frame.
3. **States read at a glance.** The active tool (Select, Move, Rotate, Measure, a sketch tool,
   Section on, the display mode) is visibly on; hover and pressed read; a button that cannot
   be used now looks as it does today (do not add new disabled logic).
4. **Nothing else moves.** The properties panel, the tree, the status bar and the view keep
   their places and sizes except for the height the toolbar gains. Every demo script passes.
   Scripts that click at window positions or check pixels below the toolbar shift by the
   height gained: if so, change those numbers only, each from one variable at the top of the
   script where the script allows it, and list every change. If a great many positions would
   change, stop and tell me the count first: keeping the toolbar's height as it is would then
   be the better design.
5. **Sharp and calm.** Icons are drawn from the SVGs by the GPU, crisp at 1x and 2x, in one
   colour family that suits the dark theme, with no coloured backgrounds. No new dependency.

## How to work

- Find out first whether the platform can draw these SVGs as they are (paths, strokes, fills,
  the viewBox). If it cannot draw some feature, say which, and convert only what is needed.
- Grab a frame after every visual change and look at it. Before you hand back, look at: the
  whole window at start; each toolbar row cropped at full size; sketch mode's rows; a hovered
  and an active button. Say what you saw, including what looks wrong.
- Thin first: no tooltips, no icon in the tree, no menus, no customising.
- Never weaken or delete an existing test to get a pass.
- Check with `CARGO_BUILD_JOBS=5 cargo build --release --offline -p solid -p solid-remote-client`,
  `CARGO_BUILD_JOBS=5 cargo test --release --offline`, and
  `for d in demos/*.sh; do "$d" || break; done`.
- Write the v0.13 entry at the top of `CHANGELOG.md` in the style of the entries there. Leave
  `README.md` and `docs/ROADMAP.md` to me.
- Commit as you go on your branch, in steps a reviewer can read.

## Report back (your final message, also written to `REPORT`)

Lead with the state of the branch: can it be merged and tagged, yes or no. Then: each ruling,
done, not done or changed; the table of buttons and icons; how the platform draws them and
what it could not; the toolbar's height before and after; every change to a demo script; the
test command with pass and fail counts; the demo scripts' results; the paths of the frames I
should look at and what you saw on them; what another engineer must do to give a new button
an icon (one or two lines); known problems. Do not paste source.
