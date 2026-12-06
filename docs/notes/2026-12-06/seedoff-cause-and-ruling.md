# `seedoff`: the cause, and the ruling on a repeat switched off in the middle (01:12)

## The engineer's message, as received

seedoff: the cause is found by running, and main's rule for a repeat in the middle that is switched off is NOT ruling 1's. Asking before I change it.

Cause (logged at each hand-on, enclosure-utn): with Hole 1 suppressed, Mirror 1 (patterns.rs:260, `!whole_body && input.suppressed` → hands on its placed input) passes on the stock, whose recipe tops with `Placed>Tagged(Hole 2)>Hole d5`. Mirror 2's input (Mirror 1) is not suppressed, so it repeats whatever feature tops its input's recipe: Hole 2, the dia 5 through hole in the 3 mm floor, mirrored across XY. The extra 58.905 mm3 is pi*2.5^2*3, one image of Hole 2, not two M3 holes (one M3 hole, pi*1.25^2*12, is also 58.905: a coincidence). Mirror on a reference plane (mirror_plane_use) has no suppressed check at all, so there it is a one-deep fault too.

Middle case today (Hole 1 live, Mirror 1 suppressed, Mirror 2 live): Mirror 2 repeats NOTHING (the same line 260 applies to Mirror 2's suppressed input): 78150.489 = one hole, the seed's; no count on Mirror 2. Ruling 1 wants 2 holes (seed + its image across XY) = 78091.584. feature_repeat_bounds (`repeat &= !stage.suppressed`) and is_hole_repeater hold the same old rule.

I am building the seed-off repair now (in recipe_using: a feature repeat with no live seed under it hands on its stock; a suppressed repeat hands on the feature it received). The middle-case change is written apart, so it can be left out if you say so; I will treat ruling 1 as standing unless you answer otherwise.

## The architect's ruling

- **The middle case stays as `main` has it; the brief's "two holes" was wrong.** A person
  who knows SolidWorks expects a row that stands on a switched-off row to be off with it.
  `main` already holds that for the middle (one hole, no count on Mirror 2), and changing
  it would silently change the body of every saved file with a repeat switched off in the
  middle.
- **Ruling 1 restated:** a feature repeat repeats what the row below it made; a row that
  is switched off made nothing; a repeat that stands on a row that made nothing makes
  nothing and hands its stock on unchanged. The features cut are the seed's (if live)
  times the factor of each live repeat up to the first switched-off row; every repeat
  above that reads its bare name and claims nothing. A repeat never takes whatever
  feature tops its input's recipe.
- **The table grows by the cause:** a list of what lies under the seed on the stock
  (nothing repeatable, another Hole, a Cut, a boss, a Rib, an earlier repeat), and a
  column for each route that makes a feature repeat (Mirror on a principal plane, a
  reference plane, a face; Linear along an axis, an edge, a cylinder, a grid; Circular
  about a pick). The middle cells assert `main`'s rule and pass with the repair out.
- **The record was wrong in its words:** N-125, N-126 and the changelog say the Hole is
  "still cut" by the second Mirror. By the engineer's log the second Mirror cuts an image
  of *another* hole (Hole 2). The volume (78150.489 for 78209.394) stands. Review AB was
  told at the same time and checks it on the build of v0.34; the changelog's line is
  corrected at the tag with what AB confirms, and the next decision says so.
