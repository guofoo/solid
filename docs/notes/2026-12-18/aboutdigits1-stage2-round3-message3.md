# aboutdigits1, stage 2, round 3, third message: no ratio; one range of walls on both routes (to the Codex engineer), 2026-12-18

Your second stop was right too (kept at
`docs/notes/2026-12-18/aboutdigits1-stage2-round3-stop2-handback-codex.md`;
decision N-443 in `docs/DECISIONS.md` of the main checkout). Two floors of mine
have now failed against your measurements, so I stop looking for a ratio.

**What your two tables say together, as I read them.** Every wrong result is a
wall of 0.0024 mm or less in millimetres (0.00000001 to 0.0000016 mm in the
review's family; 0.00012 and 0.0024 mm at scale 100; 0.00042 mm on the pattern
of small Boxes), whatever its share of the body. Right results stand among
them at every ratio. The exact route has always said what it builds: a wall of
0.05 to 100000 mm (`valid`, `crates/engine/src/exact/recipe.rs:12`, the
tessellation's own tolerance), and when a wall is outside that range it says
so and the build falls through to the approximate route, which builds it
unverified. That fall is the fault.

**Law H (d), as it now reads: a Shell's wall is 0.05 mm to 100000 mm, on both
routes.** A wall the exact route calls outside its verified range is refused,
not handed to the mesh. One function decides it for both routes; the sentence
names the wall and the range, and no number in it is written as 0 (for
example "A Shell wall is 0.05 to 100000 mm; this one is 0.00000006 mm.").
N-441's floor of 1e-5 of the longest side is withdrawn, and so is the clause
of law H (b) that every Shell `main` builds is built "at any scale": your four
small Shells (walls of 0.001 mm) and the cells of the opening table whose wall
is under 0.05 mm become refusals, by this ruling, and their tests say so. The
weld's reach stays a share of the body's size.

**Measure before you build (your probe is ready for it).** On the head as it
is, both routes, your nine stocks, at scales 0.01, 1 and 100 where the body
can hold the wall, walls of 0.05, 0.06, 0.1, 0.2, 0.5, 1, 2 and 5 mm:
- a cell is **right** when it builds and its volume, area and centre are
  within their written step of the hand figure, or when it is refused with a
  sentence that is true of it (the wall fills the body; no flat opening);
- **if every cell is right, build the law and go on with the round;**
- **if a cell is wrong, or refused where `main` builds it right, stop and
  send me the table.** That would be a fault of the platform's Boolean at
  ordinary walls that the closure check does not see, and no floor answers it.

**What the law's table holds when built.** The cells above, as they measured;
and under the range, at 0.049, 0.01, 0.001, 0.00042, 0.0000001 and
0.00000006 mm on the same stocks and scales: every cell refused with the
sentence on both routes; the reviewer's seven and the 31 of `main` among them
(`LocalNarrowWall-1-3`, `W-5-2-9`, your `Copies-3-0.01-0.0005`). A saved file
with such a Shell opens with the row failed and the stock shown, unchanged on
disk (one test). No tracked part is touched: none has a Shell wall under 1 mm,
and if a recorded volume or a demo changes, stop.

**Every expectation that changes is listed** with its old and new value: this
ruling changes tests of round 2 (the small Shells, part of the 72 cells) and
perhaps tests of `main` that build a thin wall to see the approximate route;
say which each is. A test that needs the approximate route for another reason
takes a wall inside the range on a stock the exact route cannot offset.

**The changelog** says it: a Shell wall under 0.05 mm, which `main` built
approximately and sometimes wrongly, is refused; inside the range the
approximate Shell is tested for closure and measured against hand figures on
the table's cells, and rests otherwise on the platform's Boolean.

**Then the rest of the round as written** in the first message (law H (b)
under every numbering, law D (e)'s two words, law D (g) the dash, the two
length writers, law H (c) for every count of failures), with its stop rules,
runs and hand-back. Keep both of your measurements in the hand-back as they
are.
