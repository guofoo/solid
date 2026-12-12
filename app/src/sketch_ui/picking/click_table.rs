//! sketch9, rules 3 and 4: a click in a relation tool or in Dimension picks what the Select tool
//! picks at that place, with the Select tool's reach, and a click that picks nothing the tool can
//! use says so in the tool's own words, the tool staying open. The table is generated from the
//! tools, from what lies over the line and from where on the line the click falls; each cell goes
//! through the window's own click path (`App::sketch_pick`) with a projection of its own, and the
//! Select tool at the same place is the oracle.
use super::*;
use dimensions::Pick;
use solid_engine::{Constraint, Segment};

fn scene() -> (Cx, App, ItemId) {
    let (cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.new_sketch(Plane::Xy);
    let id = app.s.editor.as_ref().unwrap().id;
    (cx, app, id)
}

fn press(app: &mut App, cx: &mut Cx, command: SketchCommand) {
    assert!(app.command(cx, Command::Sketch(command)));
}

fn line(doc: &mut Document, id: ItemId, a: [f64; 2], b: [f64; 2]) -> Pick {
    Pick::Curve(doc.sketch_add_path(id, a, &[Segment::Line { to: b }], &[]).unwrap()[0])
}

/// 4 pixels to the millimetre, the sketch's origin at pixel (400, 400), up on the screen is +v.
struct Projection;

const SCALE: f64 = 4.;

impl dimensions::Projects for Projection {
    fn project(&self, p: [f64; 2]) -> Option<[f64; 2]> {
        Some([400. + p[0] * SCALE, 400. - p[1] * SCALE])
    }
    fn hit(&self, at: [f64; 2]) -> Option<([f64; 2], f64)> {
        Some(([(at[0] - 400.) / SCALE, (400. - at[1]) / SCALE], 8. / SCALE))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Over {
    Nothing,
    Label,
    HorizontalAxis,
    VerticalAxis,
    AnotherLine,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Place {
    Middle,
    Aside3,
    End,
    /// Beyond the reach of every tool: 12 pixels from the line.
    Aside12,
}

const TOOLS: [Relation; 10] = [
    Relation::Horizontal, Relation::Vertical, Relation::Parallel, Relation::Perpendicular, Relation::Equal,
    Relation::Coincident, Relation::Midpoint, Relation::Tangent, Relation::Fix, Relation::Dimension,
];

/// The line the click is aimed at, and the label over it when there is one.
fn scene_with(over: Over) -> (Cx, App, ItemId, u32, Option<u64>, [[f64; 2]; 2]) {
    let (cx, mut app, sketch) = scene();
    let ends = match over {
        Over::HorizontalAxis => [[10., 0.], [30., 0.]],
        Over::VerticalAxis => [[0., 10.], [0., 30.]],
        _ => [[10., 20.], [30., 26.]],
    };
    let Pick::Curve(curve) = line(&mut app.s.doc, sketch, ends[0], ends[1]) else { unreachable!() };
    if over == Over::AnotherLine { line(&mut app.s.doc, sketch, ends[0], ends[1]); }
    let label = (over == Over::Label).then(|| {
        let length = (ends[1][0] - ends[0][0]).hypot(ends[1][1] - ends[0][1]);
        u64::from(app.s.doc.sketch_constrain(sketch, Constraint::Length(curve, length)).unwrap())
    });
    (cx, app, sketch, curve, label, ends)
}

fn pixel(ends: [[f64; 2]; 2], place: Place) -> [f64; 2] {
    let [a, b] = ends.map(|p| [400. + p[0] * SCALE, 400. - p[1] * SCALE]);
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let n = dx.hypot(dy);
    let middle = [(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.];
    let aside = |d: f64| [middle[0] - dy / n * d, middle[1] + dx / n * d];
    match place {
        Place::Middle => middle,
        Place::Aside3 => aside(3.),
        Place::End => a,
        Place::Aside12 => aside(12.),
    }
}

/// The window passes a label under the pointer only where label picking is on: Select and
/// Dimension (`refresh_sketches`), never a relation gathering its picks.
fn label_for(app: &App, label: Option<u64>) -> Option<u64> {
    let e = app.s.editor.as_ref().unwrap();
    let on = matches!(e.drawing.tool, SketchTool::Pick | SketchTool::Dimension) && !e.gathering_picks();
    label.filter(|_| on)
}

fn status(app: &App, cx: &Cx) -> String {
    app.ui.label(cx, ids!(status)).text()
}

/// What a tool did with the click: the entity a relation it made at once refers to, the pick it
/// keeps waiting for the next, or the sentence it said.
#[derive(Debug, PartialEq)]
enum Outcome {
    Picked(Pick),
    Said(String),
}

fn outcome(app: &App, cx: &Cx, sketch: ItemId, before: &[(u32, Constraint)]) -> Outcome {
    let g = app.s.doc.sketch_geometry(sketch).unwrap();
    let new: Vec<_> = g.constraints.iter().filter(|c| !before.contains(c)).map(|(_, c)| *c).collect();
    let fixed: Vec<_> = new.iter().filter_map(|c| if let Constraint::Fix(p) = c { Some(*p) } else { None }).collect();
    for c in &new {
        if let Constraint::Horizontal(k) | Constraint::Vertical(k) = c { return Outcome::Picked(Pick::Curve(*k)); }
    }
    if !fixed.is_empty() {
        let both = g.curves.iter().find(|(_, c)| c.ends().is_some_and(|(a, b)| fixed.contains(&a) && fixed.contains(&b)));
        return Outcome::Picked(both.map_or(Pick::Point(fixed[0]), |(k, _)| Pick::Curve(*k)));
    }
    if let Some(pick) = app.s.editor.as_ref().unwrap().picked.first() {
        return Outcome::Picked(*pick);
    }
    // A relation refused in words names the line it was asked of: that line was the pick.
    let said = status(app, cx);
    for (k, _) in &g.curves {
        if app.s.doc.sketch_curve_name(sketch, *k).is_some_and(|name| said.starts_with(&format!("{name} "))) {
            return Outcome::Picked(Pick::Curve(*k));
        }
    }
    Outcome::Said(said)
}

fn press_tool(app: &mut App, cx: &mut Cx, tool: Relation) {
    press(app, cx, if tool == Relation::Dimension { SketchCommand::Tool(SketchTool::Dimension) } else { SketchCommand::Constrain(tool) });
}

#[test]
fn a_click_in_a_relation_tool_or_dimension_picks_what_select_picks_or_says_what_it_wants() {
    let mut cells = 0;
    let mut failures = Vec::new();
    for over in [Over::Nothing, Over::Label, Over::HorizontalAxis, Over::VerticalAxis, Over::AnotherLine] {
        for place in [Place::Middle, Place::Aside3, Place::End, Place::Aside12] {
            // The oracle: the Select tool at the same place.
            let (mut cx, mut app, _, _, label, ends) = scene_with(over);
            let at = pixel(ends, place);
            // The label's plate lies over the line's middle: a click there or 3 px aside is on it.
            let label = label.filter(|_| matches!(place, Place::Middle | Place::Aside3));
            press(&mut app, &mut cx, SketchCommand::Tool(SketchTool::Pick));
            let label_here = label_for(&app, label);
            app.sketch_pick(&mut cx, at, label_here, false, false, &Projection);
            let oracle = app.s.editor.as_ref().unwrap().picked.first().copied();
            // By hand: what is under the pointer.
            let by_hand = match place {
                Place::Middle | Place::Aside3 => "line",
                Place::End => "point",
                Place::Aside12 => "nothing",
            };
            let kind = match oracle { Some(Pick::Curve(_)) => "line", Some(Pick::Point(_)) => "point", None => "nothing", Some(_) => "other" };
            if kind != by_hand { failures.push(format!("Select over {over:?} at {place:?}: picked {oracle:?}, by hand a {by_hand}")); }
            for tool in TOOLS {
                cells += 1;
                let (mut cx, mut app, sketch, _, label, _) = scene_with(over);
                let label = label.filter(|_| matches!(place, Place::Middle | Place::Aside3));
                press_tool(&mut app, &mut cx, tool);
                let prompt = if tool == Relation::Dimension { dimensions::TOOL_HINT.to_owned() } else { app.sketch_pick_prompt().unwrap().to_owned() };
                let before = app.s.doc.sketch_geometry(sketch).unwrap().constraints;
                let label_here = label_for(&app, label);
                app.sketch_pick(&mut cx, at, label_here, false, false, &Projection);
                let got = outcome(&app, &cx, sketch, &before);
                let takes_point = !matches!(tool, Relation::Parallel | Relation::Perpendicular | Relation::Equal);
                let want = match oracle {
                    Some(Pick::Point(_)) if !takes_point => Outcome::Said(format!("That pick does not fit this command. {prompt}")),
                    Some(pick) => Outcome::Picked(pick),
                    None if tool == Relation::Dimension => Outcome::Said(format!("Nothing to dimension here. {prompt}")),
                    None => Outcome::Said(format!("No sketch curve or point here. {prompt}")),
                };
                let e = app.s.editor.as_ref().unwrap();
                let open = if tool == Relation::Dimension { e.drawing.tool == SketchTool::Dimension } else { e.gathering_picks() };
                if got != want || !open {
                    failures.push(format!("{tool:?} over {over:?} at {place:?}: {got:?}, want {want:?}{}", if open { "" } else { ", and the tool closed" }));
                }
            }
        }
    }
    assert_eq!(cells, 200);
    assert!(failures.is_empty(), "{} of {cells} cells:\n{}", failures.len(), failures.join("\n"));
}

/// Three pixels at this scale are 0.75 mm. The nearer alternative to a second
/// click can be farther from the first point, and a point outside stays out.
#[test]
fn coincident_uses_the_second_click_and_keeps_a_lone_pick() {
    use dimensions::Projects;
    for (offset, other) in [(0., Some(1)), (0.1, Some(2)), (0.74, Some(2)), (-0.74, Some(1)), (0., None)] {
        let (mut cx, mut app, id) = scene();
        let mut points = Vec::new();
        for delta in [0., -0.3, 0.4, if other.is_none() { 0.76 } else { 1.6 }] {
            if other.is_none() && delta != 0. && delta != 0.76 { continue; }
            points.push(app.s.doc.sketch_add_point(id, [20. + delta, 10.], &[]).unwrap());
        }
        press(&mut app, &mut cx, SketchCommand::Constrain(Relation::Coincident));
        for x in [20., 20. + offset] {
            let at = Projection.project([x, 10.]).unwrap();
            app.sketch_pick(&mut cx, at, None, false, false, &Projection);
        }
        let saved = app.s.doc.save_snapshot().into_document().to_json();
        let doc = Document::from_json(&saved).unwrap();
        let g = doc.sketch_geometry(id).unwrap();
        if let Some(i) = other {
            assert_eq!(g.constraints[0].1, Constraint::Coincident(points[0], points[i]), "{offset}");
        } else {
            assert!(g.constraints.is_empty());
            assert_eq!(app.s.editor.as_ref().unwrap().picked, [Pick::Point(points[0])]);
            assert!(status(&app, &cx).contains("Click another point"), "{}", status(&app, &cx));
        }
    }
}
