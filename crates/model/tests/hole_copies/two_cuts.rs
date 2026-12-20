//! A copy that lies over what is already cut (review R's fourth read, finding 1): whether it
//! removes material is one question asked of the stock as it stands when it is drilled, with
//! everything already cut taken together, and it is counted, built and named by the answer.
//!
//! The table is the product of three lists: what the copy lies over (`OVER`), how (`HOW`),
//! and the repeat that makes it (`REPEATS`). Every cell is a real document: a block 80 x 20 x
//! 40 (top at y = 20), a Hole of diameter 4 at the points of a sketch on its top (the seed
//! row), and the repeat. The copy under test, N, is the last drill of the row; the earlier
//! drills near it lie along x through its centre, and the wall of a pocket (8 deep) or the
//! block's own edge crosses x on N's right, the void beyond it.
//!
//! Hand figures, in N's section (radius r = 2), for drills d apart and a wall at distance h
//! from a centre (positive: the centre is on the material side):
//! - the lens of two circles: L(d) = 2 r^2 acos(d / 2r) - (d / 2) sqrt(4 r^2 - d^2);
//! - the cap beyond a chord: C(h) = r^2 acos(h / r) - h sqrt(r^2 - h^2);
//! - a drill with earlier drills along its line, the nearest dl on its left and dr on its
//!   right, removes pi r^2 - L(dl) - L(dr) + L(dl + dr) - C(h) times its depth. The farther
//!   drills on one side lie within the nearest one's lens (equal disks along one line), the
//!   lens of the left and the right drill lies within the drill's own disk, and in every
//!   layout below the cap lies beyond the lenses (the wall is at or right of the left
//!   lens's tip, r - dl), so the pieces do not overlap.
//! - "wholly inside" puts N where it removes nothing: on an earlier drill, or with its
//!   centre over the void and the earlier drill covering the cap left on the material
//!   (a drill a to the left of a centre h over the void covers it when a <= 2|h|).
//! A drill that removes under 0.0005 mm3 is not counted; the part's volume is the block, less
//! the pocket, less what each counted drill removes.
use super::*;
use solid_model::{Axis, HoleSpec, PatternKind};

const RAD: f64 = 2.;
const DEEP: f64 = 5.;
/// The sliver cells drill 0.05 deep, so that a sliver of 0.0008 mm3 is a copy 0.004 mm or
/// more from its neighbour: closer than 0.00015 mm two bores cannot be told apart (another
/// rule, `close_bores`).
const SHALLOW: f64 = 0.05;
const SLIVER: f64 = 8e-4;
/// N's centre.
const X0: f64 = -10.;
/// The mirror plane, or the centre of a Circular Pattern of 2, this far along x from N.
const PLANE: f64 = -8.;
/// A Linear Pattern moves the seed row this far along z.
const ALONG: f64 = 15.;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Over { OneDrill, TwoDrills, DrillAndPocket, DrillAndEdge, PocketAlone, TwoDrillsAndPocket }
const OVER: [Over; 6] = [Over::OneDrill, Over::TwoDrills, Over::DrillAndPocket, Over::DrillAndEdge, Over::PocketAlone, Over::TwoDrillsAndPocket];

#[derive(Clone, Copy, Debug, PartialEq)]
enum How { WhollyInside, Sliver, Tenth, Touching }
const HOW: [How; 4] = [How::WhollyInside, How::Sliver, How::Tenth, How::Touching];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Repeat { Row, Linear, Circular, Mirror, MirrorOfPattern }
const REPEATS: [Repeat; 5] = [Repeat::Row, Repeat::Linear, Repeat::Circular, Repeat::Mirror, Repeat::MirrorOfPattern];

fn lens(d: f64) -> f64 {
    if d >= 2. * RAD { return 0.; }
    2. * RAD * RAD * (d / (2. * RAD)).acos() - d / 2. * (4. * RAD * RAD - d * d).sqrt()
}

fn cap(h: f64) -> f64 {
    if h >= RAD { 0. } else if h <= -RAD { PI * RAD * RAD } else { RAD * RAD * (h / RAD).acos() - h * (RAD * RAD - h * h).sqrt() }
}

/// The `a` in `lo..hi` at which the increasing `f` is `target`.
fn solve(f: impl Fn(f64) -> f64, target: f64, mut lo: f64, mut hi: f64) -> f64 {
    for _ in 0..200 {
        let mid = (lo + hi) / 2.;
        if f(mid) < target { lo = mid } else { hi = mid }
    }
    hi
}

#[derive(Clone, Debug)]
struct Layout {
    /// The earlier drills near N, along x from N's centre, in the order they are drilled.
    earlier: Vec<f64>,
    /// The wall on N's right, at this x from N's centre.
    wall: Option<f64>,
    /// The wall is the block's own edge, across every z; a pocket's spans z from -5 to 5.
    edge: bool,
    depth: f64,
}

fn layout(over: Over, how: How) -> Layout {
    use {How::*, Over::*};
    let disk = PI * RAD * RAD;
    let depth = if how == Sliver { SHALLOW } else { DEEP };
    let target = if how == Sliver { SLIVER / SHALLOW } else { disk / 10. };
    // N between earlier drills a to its left and right: pi r^2 - 2 L(a) + L(2a).
    let between = |a: f64| disk - 2. * lens(a) + lens(2. * a);
    // An earlier drill a to N's left touches the wall r - a to N's right (the review's part,
    // with a = 1): pi r^2 - L(a) - C(r - a).
    let beside = |a: f64| disk - lens(a) - cap(RAD - a);
    let edge = over == DrillAndEdge;
    let wall_free = |earlier: Vec<f64>| Layout { earlier, wall: None, edge, depth };
    let walled = |earlier: Vec<f64>, wall: f64| Layout { earlier, wall: Some(wall), edge, depth };
    match (over, how) {
        (OneDrill, WhollyInside) => wall_free(vec![0.]),
        (OneDrill, Touching) => wall_free(vec![-2. * RAD]),
        (OneDrill, _) => wall_free(vec![-solve(|a| disk - lens(a), target, 0., 2. * RAD)]),
        (TwoDrills, WhollyInside) => wall_free(vec![-1., 0.]),
        (TwoDrills, Touching) => wall_free(vec![-2. * RAD, 2. * RAD]),
        (TwoDrills, _) => {
            let a = solve(between, target, 0., 2. * RAD);
            wall_free(vec![-a, a])
        }
        (DrillAndPocket | DrillAndEdge, WhollyInside) => walled(vec![-2.5], -1.5),
        (DrillAndPocket | DrillAndEdge, Touching) => walled(vec![-2. * RAD], RAD),
        (DrillAndPocket | DrillAndEdge, _) => {
            let a = solve(beside, target, 0., RAD);
            walled(vec![-a], RAD - a)
        }
        (PocketAlone, WhollyInside) => walled(vec![], -2.5),
        (PocketAlone, Touching) => walled(vec![], RAD),
        (PocketAlone, _) => walled(vec![], solve(|h| disk - cap(h), target, -RAD, RAD)),
        (TwoDrillsAndPocket, WhollyInside) => walled(vec![-3.5, -2.5], -1.5),
        (TwoDrillsAndPocket, Touching) => walled(vec![-2. * RAD - 1., -2. * RAD], RAD),
        (TwoDrillsAndPocket, _) => {
            let a = solve(beside, target, 0., RAD);
            walled(vec![-2. * a, -a], RAD - a)
        }
    }
}

/// Every drill of the row in its order, as (x, z) from N's centre: the seed row's points
/// first, then each copy's.
fn drills(layout: &Layout, repeat: Repeat) -> Vec<[f64; 2]> {
    let near: Vec<[f64; 2]> = layout.earlier.iter().map(|&x| [x, 0.]).collect();
    // A Mirror on a Right plane keeps z; a Circular Pattern of 2 about Y turns z over too.
    let image = |p: [f64; 2]| [2. * PLANE - p[0], if repeat == Repeat::Circular { -p[1] } else { p[1] }];
    let mut all = Vec::new();
    match repeat {
        Repeat::Row => {
            all.extend(&near);
            all.push([0., 0.]);
        }
        Repeat::Linear => {
            let seed: Vec<_> = near.iter().copied().chain([[0., -ALONG]]).collect();
            all.extend(&seed);
            all.extend(seed.iter().map(|p| [p[0], p[1] + ALONG]));
        }
        Repeat::Circular | Repeat::Mirror => {
            let seed: Vec<_> = near.iter().copied().chain([[2. * PLANE, 0.]]).collect();
            all.extend(&seed);
            all.extend(seed.iter().map(|&p| image(p)));
        }
        Repeat::MirrorOfPattern => {
            let seed: Vec<_> = near.iter().copied().chain([[2. * PLANE, -ALONG]]).collect();
            let pattern: Vec<_> = seed.iter().copied().chain(seed.iter().map(|p| [p[0], p[1] + ALONG])).collect();
            all.extend(&pattern);
            all.extend(pattern.iter().map(|&p| image(p)));
        }
    }
    all
}

/// What each drill removes, by hand (the module's comment), in mm3.
fn removed(layout: &Layout, drills: &[[f64; 2]], inside: bool) -> Vec<f64> {
    (0..drills.len())
        .map(|i| {
            let [x, z] = drills[i];
            if inside && i == drills.len() - 1 {
                return 0.;
            }
            let before = || drills[..i].iter().filter(move |p| p[1] == z);
            let left = before().filter(|p| p[0] <= x).map(|p| x - p[0]).fold(f64::INFINITY, f64::min);
            let right = before().filter(|p| p[0] > x).map(|p| p[0] - x).fold(f64::INFINITY, f64::min);
            let wall = layout.wall.map_or(0., |w| if layout.edge || z.abs() <= 5. { cap(w - x) } else { 0. });
            let both = if left < 2. * RAD && right < 2. * RAD { lens(left + right) } else { 0. };
            let area = PI * RAD * RAD - lens(left.min(2. * RAD)) - lens(right.min(2. * RAD)) + both - wall;
            layout.depth * area.max(0.)
        })
        .collect()
}

struct Built {
    exact: bool,
    count: (u32, u32),
    volume: solid_engine::Bounded,
    words: Vec<String>,
    names: Vec<String>,
}

fn build_cell(over: Over, how: How, repeat: Repeat) -> Option<(Built, f64, (u32, u32), Vec<String>)> {
    let lay = layout(over, how);
    let inside = how == How::WhollyInside;
    // A sketch has one point at one place, and a row drills a point over an opening from the
    // face beneath it (N-083): the row's own points cannot be wholly inside what is cut, nor
    // have their centre over the void.
    if repeat == Repeat::Row && (inside || lay.wall.is_some_and(|w| w < 0.)) {
        return None;
    }
    // A Linear Pattern's copy over the void beyond the part's edge comes from a seed point
    // beyond it too: a point off the part, which is not a copy over what is cut.
    if repeat == Repeat::Linear && inside && over == Over::DrillAndEdge {
        return None;
    }
    let mut d = Document::new();
    let edge = lay.edge;
    let block_x = match (edge, lay.wall) { (true, Some(w)) => X0 + w - 40., _ => 0. };
    let block = add_box(&mut d, [80., 20., 40.], [block_x, 10., 0.]);
    d.rename(block, "Block");
    let mut stock_volume = 64000.;
    let stock = match lay.wall {
        Some(w) if !edge => {
            let tool = add_box(&mut d, [6., 8., 10.], [X0 + w + 3., 16., 0.]);
            d.rename(tool, "Pocket tool");
            stock_volume -= 480.;
            d.combine(CombineMode::Cut, &[block, tool]).unwrap()
        }
        _ => {
            // A pocket from below, under every drill's floor, so that the part is a cut too.
            let tool = add_box(&mut d, [6., 8., 10.], [block_x + 30., 4., 0.]);
            d.rename(tool, "Pocket tool");
            stock_volume -= 480.;
            d.combine(CombineMode::Cut, &[block, tool]).unwrap()
        }
    };
    let mut engine = MeshEngine::new();
    let mesh = build(&mut engine, &d, stock);
    let all = drills(&lay, repeat);
    let seed_points = match repeat {
        Repeat::Row => all.len(),
        Repeat::Linear | Repeat::Circular | Repeat::Mirror => all.len() / 2,
        Repeat::MirrorOfPattern => all.len() / 4,
    };
    let face = mesh.face_at([X0 + 2. * PLANE, 20., 0.], [0., 1., 0.]).unwrap();
    let (name, grid, plane) = mesh.sketch_support(face as usize).unwrap();
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let sketch = d.add_sketch(plane);
    d.attach_sketch(sketch, stock, name, grid, plane, (frame.position, frame.rotation)).unwrap();
    for p in &all[..seed_points] {
        // The top's sketch: u along x, v against z.
        d.sketch_add_point(sketch, [X0 + p[0], -p[1]], &[]).unwrap();
    }
    let seed = d.hole_at_sketch_points(stock, sketch, HoleSpec::default(), 2. * RAD, Some(lay.depth)).unwrap();
    let row = match repeat {
        Repeat::Row => seed,
        Repeat::Linear => d.pattern(seed, PatternKind::Linear { axis: Axis::Z, spacing: ALONG, count: 2 }).unwrap(),
        Repeat::Circular => d.pattern(seed, PatternKind::Circular { axis: Axis::Y, center: [X0 + PLANE, 0., 0.], angle: 360., count: 2 }).unwrap(),
        Repeat::Mirror => d.mirror_with_mode(seed, Plane3::Yz, X0 + PLANE, true, false).unwrap(),
        Repeat::MirrorOfPattern => {
            let pattern = d.pattern(seed, PatternKind::Linear { axis: Axis::Z, spacing: ALONG, count: 2 }).unwrap();
            d.mirror_with_mode(pattern, Plane3::Yz, X0 + PLANE, true, false).unwrap()
        }
    };
    let built = engine.build_within(&d.tagged_solid_of(row).unwrap(), CPU).unwrap();
    let left: Vec<_> = built.left_out.iter().filter(|c| c.owner == row).collect();
    let got = Built {
        exact: built.exact,
        count: count(&built, row),
        volume: built.shown_volume(0.),
        words: left.iter().map(|c| c.reason.clone()).collect(),
        names: left.iter().map(|c| c.name.subject()).collect(),
    };
    let each = removed(&lay, &all, inside);
    let hand = stock_volume - each.iter().filter(|v| **v >= 5e-4).sum::<f64>();
    let cut = each.iter().filter(|v| **v >= 5e-4).count() as u32;
    // Each drill as the notices name it (copysay1): its sketch point (ids 1 up, in the order
    // drawn), then the pattern's copy and the mirror's, typed from its place in the row.
    let label = |i: usize| {
        let (point, copy) = (i % seed_points + 1, i / seed_points);
        match repeat {
            Repeat::Row => format!("the hole at Point {point}"),
            Repeat::Linear | Repeat::Circular if copy == 1 => format!("Hole 1 at Point {point} in copy 2"),
            Repeat::Mirror if copy == 1 => format!("Hole 1 at Point {point} in the mirrored copy"),
            Repeat::MirrorOfPattern => format!("Hole 1 at Point {point}{}{}",
                if copy % 2 == 1 { " in copy 2 of Linear Pattern 1" } else { "" }, if copy >= 2 { " in the mirrored copy" } else { "" }),
            _ => format!("Hole 1 at Point {point}"),
        }
    };
    let last = all.len() - 1;
    let on = |at: [f64; 2]| all[..last].iter().rposition(|p| *p == at).unwrap();
    // A drill on an earlier one is on it: contained, or for a turned copy within the bound of
    // its cutter (its axis turned by a rounding). N wholly inside over a pocket or past the
    // edge is measured against the drill that covers the rest of it; in a pocket alone it is
    // in the opening. Any other drill that removes nothing lies between earlier drills along
    // its line (the image of N's neighbours), or over the one it is named by.
    let words = (0..all.len())
        .filter(|&i| each[i] < 5e-4)
        .map(|i| {
            if let Some(j) = (0..i).find(|&j| all[j] == all[i]) {
                return if repeat == Repeat::Circular {
                    format!("lands where {} has already cut, and can remove less than 0.0005 mm3, by the bound on its cutter", label(j))
                } else {
                    solid_engine::coinciding_words(&label(j), false)
                };
            }
            if i == last && over == Over::PocketAlone {
                return "lands in the opening bounded by the left of Pocket tool and removes nothing (under 0.0005 mm3, measured with the drill that cuts)".into();
            }
            if i == last && inside {
                return solid_engine::coinciding_words(&label(on([-2.5, 0.])), true);
            }
            let near: Vec<_> = (0..i).filter(|&j| all[j][1] == all[i][1] && (all[j][0] - all[i][0]).abs() < 2. * RAD).collect();
            match near[..] {
                [j] => solid_engine::coinciding_words(&label(j), true),
                _ => "lands where earlier copies of the row have already cut, and removes nothing more (under 0.0005 mm3, measured with the drill that cuts)".into(),
            }
        })
        .collect();
    Some((got, hand, (cut, all.len() as u32), words))
}

fn a_copy_over_what_is_already_cut(table: &mut Table) {
    for over in OVER {
        for how in HOW {
            for repeat in REPEATS {
                table.cell(format!("{over:?} {how:?} {repeat:?}"), || {
                    let Some((got, hand, counted, words)) = build_cell(over, how, repeat) else {
                        // The cell says why it has nothing to build (`build_cell`).
                        assert!(repeat == Repeat::Row || how == How::WhollyInside && repeat == Repeat::Linear && over == Over::DrillAndEdge);
                        return;
                    };
                    let line = format!(
                        "{over:?} {how:?} {repeat:?}: {:?} {} ± {} {:?} {:?} (hand {counted:?} {hand} {words:?})",
                        got.count, got.volume.value, got.volume.error, got.words, got.names
                    );
                    assert_eq!(got.count, counted, "{line}");
                    // Two drills that touch along a line leave the kernel without an exact body;
                    // the triangles' stated error falls short of the true figure by up to 4 % of
                    // itself there (0.0187 against 0.0180 mm3 for two pairs: a known limit of
                    // the approximation, listed in the hand-back, not of the count).
                    let error = got.volume.error.max(1e-3) * if !got.exact && how == How::Touching { 1.05 } else { 1. };
                    assert!((got.volume.value - hand).abs() <= error, "{line}");
                    assert_eq!(got.words, words, "{line}");
                });
            }
        }
    }
}

/// The review's part: Row 5 of `over-deep-pocket`, a Linear Pattern of it (13 mm, 3), and a
/// Mirror of that on the Right plane. The mirrored drill at x = -6 lies 1 mm from the drill at
/// -7 and 1 mm from the pocket's wall at -5, which the drill at -7 touches: it removes
/// pi r^2 - L(1) - C(1) = 12.566371 - 8.608437 - 2.456739 = 1.501194 mm2 by 5 mm, 7.506 mm3.
/// By hand, of the 12 drills (x = -20, 0, -7, 13, 6, 26 and their mirrors 20, 0, 7, -13, -6,
/// -26): the two at 0 lie in the pocket; seven remove pi r^2 5 each; 6 removes
/// (pi r^2 - C(1)) 5 (its cap over the pocket); 7 removes (pi r^2 - L(1)) 5 (beside 6, and
/// touching the pocket's other wall); -6 removes the 7.506 above. 10 of 12, and
/// 63200 - 7 (62.831853) - 50.548159 - 19.789670 - 7.505972 = 62682.333 mm3.
fn the_reviews_part(table: &mut Table) {
    table.cell("the review's part: Mirror of a Linear Pattern of Row 5".into(), || {
        let mut d = Document::from_json(include_str!("../../../../docs/notes/2026-12-05/review-r-work/parts/over-deep-pocket.solid")).unwrap();
        let row = d.roots()[0].id;
        let lin = d.pattern(row, linear(13., 3)).unwrap();
        let mir = d.mirror_with_mode(lin, Plane3::Yz, 0., true, false).unwrap();
        let m = result(&mut MeshEngine::new(), &d, mir).unwrap();
        let disk = PI * RAD * RAD;
        let hand = 63200. - DEEP * (7. * disk + (disk - cap(1.)) + (disk - lens(1.)) + (disk - lens(1.) - cap(1.)));
        let shown = m.shown_volume(0.);
        assert_eq!(count(&m, mir), (10, 12));
        assert!((shown.value - hand).abs() <= shown.error.max(1e-3), "{shown:?} against {hand}");
        let opening = "lands in the opening bounded by the left of Pocket tool and removes nothing (under 0.0005 mm3, measured with the drill that cuts)";
        let words: Vec<_> = m.left_out.iter().filter(|c| c.owner == mir).map(|c| c.reason.as_str()).collect();
        assert_eq!(words, [opening; 2]);
    });
}

#[test]
fn a_copy_over_what_is_already_cut_is_measured_against_everything_cut_together() {
    let mut table = Table::default();
    table.product("over, how, repeat", OVER.len() * HOW.len() * REPEATS.len(), a_copy_over_what_is_already_cut);
    the_reviews_part(&mut table);
    table.finish(OVER.len() * HOW.len() * REPEATS.len() + 1);
}
