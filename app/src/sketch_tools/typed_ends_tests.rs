//! Points1. Follow the Size field, then the two picks, through the window's handlers.
use super::*;
use crate::dimensions::{Command::Coincident, Projects};
use solid_engine::{Engine, MeshEngine, Segment};
use solid_model::{Document, SketchDatum};

fn saved(app: &App) -> Document {
    let dir = crate::tests::temp_place::TempPlace::new("typed-end");
    let path = dir.join("sketch.solid");
    app.s.doc.save_snapshot().into_document().save(&path).unwrap();
    Document::open(&path).unwrap()
}

#[test]
fn designers_typed_diagonal_closes_and_extrudes() {
    let (mut cx, mut app, id) = open();
    let start = [-60., -40.];
    for p in [start, [-30., -40.], [-30., -20.]] { click(&mut cx, &mut app, p); }
    app.sketch_key(&mut cx, KeyCode::Escape, false);
    line_tool(&mut cx, &mut app);
    click(&mut cx, &mut app, start);
    let size = "36.0555 33.69";
    type_in(&mut cx, &mut app, size);
    return_in_field(&mut cx, &mut app, size);
    let receipt = status(&cx, &app);
    assert!(receipt.contains("Joined at (-30, -20). Segment 36.056 mm at 33.69 degrees. Closed outline"), "{receipt}");
    let mut doc = saved(&app);
    let sk = crate::features::sketch(&doc, id).unwrap();
    assert_eq!(sk.outline_warning(), None);
    assert_eq!(sk.outlines.len(), 1);
    let g = doc.sketch_geometry(id).unwrap();
    assert!(g.constraints.iter().any(|(_, c)| matches!(c, Constraint::Length(_, l) if (*l - 1300_f64.sqrt()).abs() < 1e-6)));
    assert!(g.constraints.iter().any(|(_, c)| matches!(c, Constraint::Angle(..))));
    let feature = doc.extrude(id, 10.).unwrap();
    let body = MeshEngine::new().build_within(&doc.tagged_solid_of(feature).unwrap(), crate::worker_failures::GATE_WAIT).unwrap();
    assert!(body.exact && (body.volume - 30. * 20. / 2. * 10.).abs() < 0.0005, "{}", body.volume);
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Target { Origin, OpenEnd, Corner, Part }

impl Target {
    const ALL: [Self; 4] = [Self::Origin, Self::OpenEnd, Self::Corner, Self::Part];

    fn make(self, app: &mut App, id: ItemId) -> P2 {
        match self {
            Self::Origin => [0., 0.],
            Self::OpenEnd | Self::Corner => {
                let target = [35., 25.];
                let mut edges = vec![Segment::Line { to: target }];
                if self == Self::Corner {
                    edges.extend([[35., 45.], [55., 45.], [55., 25.]].map(|to| Segment::Line { to }));
                }
                app.s.doc.sketch_add_path(id, [55., 25.], &edges, &[]).unwrap();
                target
            }
            Self::Part => {
                let stock = app.s.doc.add(solid_model::ShapeKind::Box);
                let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(stock).unwrap()).unwrap();
                let face = mesh.face_info.iter().position(|f| f.normal == Some([0., 1., 0.])).unwrap();
                let (name, grid, plane) = mesh.sketch_support(face).unwrap();
                let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
                app.s.doc.attach_sketch(id, stock, name.clone(), grid, plane, (frame.position, frame.rotation)).unwrap();
                let support = crate::part_sketch::Support::on_face(&mesh, &name, frame).unwrap();
                let point = support.part_edges().1.iter().filter_map(|edge| edge.curve.ends())
                    .flatten().find(|p| p[0] < 0. && p[1] < 0.).unwrap();
                app.s.part_sketches.insert(id, support);
                point
            }
        }
    }
}

struct Projection;
impl Projects for Projection {
    fn project(&self, [x,y]: P2) -> Option<P2> { Some([400. + 4.*x, 400. - 4.*y]) }
    fn hit(&self, [x,y]: P2) -> Option<(P2, f64)> { Some(([(x-400.)/4., (400.-y)/4.], 2.)) }
}

fn typed_tools() -> Vec<SketchTool> {
    use SketchTool::*;
    [Line, Rectangle, Circle, Centreline, Slot, Path, Pick, Dimension, CentreRectangle, Trim, Point]
        .into_iter().filter(|&tool| {
            match tool {
                Line | Rectangle | Circle | Centreline | Slot | Path | Pick | Dimension | CentreRectangle | Trim | Point => {}
            }
            let mut d = super::super::Drawing::default();
            d.choose(tool);
            d.click([10., 20.], REACH);
            d.takes_line_size()
        }).collect()
}

fn cell(tool: SketchTool, target: Target, gap: f64, by_click: bool) {
    let (mut cx, mut app, id) = open();
    let at = target.make(&mut app, id);
    assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Tool(tool))));
    let from = [at[0] - 16., at[1] - 12.];
    click(&mut cx, &mut app, from);
    let size = format!("{} 36.86989764584402", 20. + gap);
    let pointer = [from[0] + 8., from[1] + 6.];
    hover(&mut cx, &mut app, pointer);
    type_in(&mut cx, &mut app, &size);
    let join = gap < 0.0005;
    let cue = cue(&cx, &app);
    assert_eq!(cue.status.contains("typed end joins"), join, "{}", cue.status);
    let want = if join { at } else { [at[0] + 0.8*gap, at[1] + 0.6*gap] };
    assert!(near(cue.end.unwrap(), want, 1e-8));
    if by_click { press(&mut cx, &mut app, pointer, false); }
    else { return_in_field(&mut cx, &mut app, &size); }
    let receipt = status(&cx, &app);
    assert_eq!(receipt.contains("Joined"), join, "{receipt}");
    if join { assert!(receipt.contains("Segment 20 mm at 36.87 degrees"), "{receipt}"); }
    assert_eq!(in_progress(&app), !join || matches!(target, Target::Origin | Target::Part));
    assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Constrain(Coincident))));
    let doc = saved(&app);
    let sk = crate::features::sketch(&doc, id).unwrap();
    let g = doc.sketch_geometry(id).unwrap();
    let (line, a, b) = g.curves.iter().filter(|(k, _)| !sk.is_construction(*k))
        .filter_map(|(k, c)| c.ends().map(|(a,b)| (*k,a,b))).last().unwrap();
    let xy = |p| crate::dimensions::lookup(&g.points, p).unwrap();
    assert!(near(xy(a), from, 1e-6) && near(xy(b), want, 1e-6), "{g:?}");
    let length = if join { 20. } else { 20. + gap };
    assert!(g.constraints.iter().any(|(_,c)| matches!(c, Constraint::Length(k,v) if *k == line && (*v-length).abs()<1e-7)));
    assert!(g.constraints.iter().any(|(_,c)| matches!(c, Constraint::Angle(_,k,_) if *k == line)));
    let links = |doc: &Document| doc.sketch_geometry(id).unwrap().constraints.into_iter().filter_map(|(_,c)| match c {
        Constraint::Coincident(p,q) if b == p => Some(q),
        Constraint::Coincident(p,q) if b == q => Some(p),
        _ => None,
    }).collect::<Vec<_>>();
    let before = links(&doc);
    match target {
        Target::OpenEnd | Target::Corner => {
            assert_eq!(g.curves[0].1.ends().unwrap().1 == b, join);
            assert!(before.is_empty());
        }
        Target::Origin => assert_eq!(before.iter().any(|&p| sk.point_datum(p) == Some(SketchDatum::Origin)), join),
        Target::Part => assert_eq!(before.iter().any(|&p| sk.is_part_point(p)), join),
    }
    let pixel = Projection.project(at).unwrap();
    app.sketch_pick(&mut cx, pixel, None, false, false, &Projection);
    assert!(status(&cx, &app).starts_with("Selected"), "{}", status(&cx, &app));
    app.sketch_pick(&mut cx, pixel, None, false, false, &Projection);
    let second = status(&cx, &app);
    let after = saved(&app);
    assert!(!second.contains("No outline selected"), "{second}");
    if !join && target != Target::Part {
        let linked = links(&after);
        assert!(second.starts_with("Coincident added"), "{second}");
        assert_eq!(linked.len(), 1);
        if target == Target::Origin {
            assert_eq!(crate::features::sketch(&after,id).unwrap().point_datum(linked[0]), Some(SketchDatum::Origin));
        } else { assert_eq!(linked[0], g.curves[0].1.ends().unwrap().1); }
    } else {
        // A raw support edge supplies no second sketch point until converted.
        assert_eq!(links(&after), before, "{second}");
        assert_eq!(doc.to_json(), after.to_json(), "{second}");
    }
}

#[test]
fn typed_ends_by_target_distance_and_act() {
    let mut cells = 0;
    let mut failed = Vec::new();
    for tool in typed_tools() {
        for target in Target::ALL {
            for gap in [0., 0.0001, 0.0004, 0.0006, 0.01] {
                for click in [false, true] {
                    cells += 1;
                    if std::panic::catch_unwind(|| cell(tool, target, gap, click)).is_err() {
                        failed.push(format!("{tool:?} {target:?} {gap} click={click}"));
                    }
                }
            }
        }
    }
    assert!(cells > 0);
    eprintln!("{cells} typed ends, {} failed", failed.len());
    assert!(failed.is_empty(), "{failed:?}");
}


/// Both displayed values change, even though the landing rounds to the same place.
/// Keeping a horizontal here would move one of the two points.
#[test]
fn joined_side_reports_and_holds_the_new_size() {
    let (mut cx, mut app, id) = open();
    let target = [20.0006, 10.0002];
    let p = app.s.doc.sketch_add_point(id, target, &[]).unwrap();
    click(&mut cx, &mut app, [10., 10.]);
    type_in(&mut cx, &mut app, "10.0002 0");
    return_in_field(&mut cx, &mut app, "10.0002 0");
    let receipt = status(&cx, &app);
    assert!(receipt.contains("Segment 10.001 mm at 0.001 degrees"), "{receipt}");
    let g = saved(&app).sketch_geometry(id).unwrap();
    let (a,b) = g.curves[0].1.ends().unwrap();
    assert_eq!(b,p);
    assert!(near(crate::dimensions::lookup(&g.points,a).unwrap(), [10., 10.], 1e-6));
    assert!(near(crate::dimensions::lookup(&g.points,b).unwrap(), target, 1e-6));
    assert!(g.constraints.iter().any(|(_,c)| matches!(c, Constraint::Angle(_,_,v) if (*v - 0.001146).abs()<1e-6)));
    assert!(g.constraints.iter().any(|(_,c)| matches!(c, Constraint::Length(_,v) if (*v - 10.0006).abs()<1e-6)));
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Keep { Both, Length, Angle, Neither }

fn join_cell(target: Target, keep: Keep, by_click: bool) {
    let (mut cx, mut app, id) = open();
    let triangle = target == Target::OpenEnd;
    let end = if triangle { [-30., -20.] } else { target.make(&mut app, id) };
    let start = [end[0] - 30., end[1] - 20.];
    if triangle {
        // Click both legs, type only the horizontal leg, or type both legs (review AO).
        click(&mut cx, &mut app, start);
        for (p, text, typed) in [
            ([end[0], start[1]], "30 0", matches!(keep, Keep::Length | Keep::Neither)),
            (end, "20 90", keep == Keep::Neither),
        ] {
            if typed {
                type_in(&mut cx, &mut app, text);
                return_in_field(&mut cx, &mut app, text);
            } else { click(&mut cx, &mut app, p); }
        }
        finish(&mut cx, &mut app);
        if keep == Keep::Angle {
            // Dimension the distance between the open ends before drawing the diagonal.
            let g = app.s.doc.sketch_geometry(id).unwrap();
            let a = g.curves[0].1.ends().unwrap().0;
            let b = g.curves[1].1.ends().unwrap().1;
            app.s.doc.sketch_constrain(id, Constraint::Distance(a, b, 1300_f64.sqrt())).unwrap();
        }
    } else {
        // The target is held. Leave the start free, on a vertical, at a distance
        // from the target, or fixed.
        let a = app.s.doc.sketch_add_point(id, start, &[]).unwrap();
        let constraint = match keep {
            Keep::Both => None,
            Keep::Neither => Some(Constraint::Fix(a)),
            Keep::Length => {
                let guide = app.s.doc.sketch_add_point(id, [start[0], start[1] - 15.], &[]).unwrap();
                app.s.doc.sketch_constrain(id, Constraint::Fix(guide)).unwrap();
                Some(Constraint::VerticalPoints(a, guide))
            }
            Keep::Angle => {
                let b = if target == Target::Origin {
                    app.s.doc.sketch_datum(id, SketchDatum::Origin).unwrap()
                } else {
                    let on = app.s.on_curve_at(end, end, REACH, Snap::Grid).unwrap();
                    let snap = app.s.part_snaps(&on).remove(0);
                    let solid_model::DrawRelation::Coincident(_, b) = snap.draw_relation(&mut app.s.doc, id, 0).unwrap()
                        else { panic!("expected a part corner") };
                    b
                };
                Some(Constraint::Distance(a, b, 1300_f64.sqrt()))
            }
        };
        if let Some(c) = constraint { app.s.doc.sketch_constrain(id, c).unwrap(); }
    }
    let length = matches!(keep, Keep::Both | Keep::Length);
    let angle = matches!(keep, Keep::Both | Keep::Angle);
    let left = if triangle { 2 } else { 0 };
    assert_eq!(app.s.doc.sketch_state(id).unwrap().freedom, left + length as usize + angle as usize);
    // A sketch that now follows a corner of the part takes the line once it is checked
    // against the part (N-323).
    if crate::features::sketch(&app.s.doc, id).is_some_and(|s| !s.part_curves.is_empty()) {
        app.document_changed(&mut cx);
        if app.s.unchecked_editor().is_some() {
            crate::refresh::tests::round(&mut app, &mut cx);
            assert!(app.s.unchecked_editor().is_none(), "the sketch's check arrives");
        }
    }
    line_tool(&mut cx, &mut app);
    click(&mut cx, &mut app, start);
    let pointer = [start[0] + 15., start[1] + 10.];
    hover(&mut cx, &mut app, pointer);
    let size = "36.0555 33.69";
    type_in(&mut cx, &mut app, size);
    if by_click { press(&mut cx, &mut app, pointer, false); }
    else { return_in_field(&mut cx, &mut app, size); }
    finish(&mut cx, &mut app);
    let receipt = status(&cx, &app);
    let mut doc = saved(&app);
    let g = doc.sketch_geometry(id).unwrap();
    let sk = crate::features::sketch(&doc, id).unwrap();
    let (line, curve) = g.curves.iter().filter(|(k, _)| !sk.is_construction(*k)).last().unwrap();
    let (a, b) = curve.ends().unwrap();
    let span = |doc: &Document| {
        let points = doc.sketch_geometry(id).unwrap().points;
        let xy = |p| crate::dimensions::lookup(&points, p).unwrap();
        super::super::distance(xy(a), xy(b))
    };
    assert!((span(&doc) - 1300_f64.sqrt()).abs() < 1e-6, "{receipt} {g:?}");
    assert_eq!(sk.outlines.len(), triangle as usize, "{receipt}");
    if target == Target::Part && keep == Keep::Angle {
        // Dimension already converted this corner. The line shares its point directly.
        assert!(sk.is_part_point(b), "{g:?}");
    } else if !triangle {
        assert!(g.constraints.iter().any(|(_, c)| match *c {
            Constraint::Coincident(p, q) if p == b || q == b => {
                let other = if p == b { q } else { p };
                if target == Target::Part { sk.is_part_point(other) }
                else { sk.point_datum(other) == Some(SketchDatum::Origin) }
            }
            _ => false,
        }), "{g:?}");
    }
    assert_eq!(doc.sketch_state(id).unwrap().freedom, left, "{g:?}");
    let len = g.constraints.iter().find(|(_, c)| matches!(c, Constraint::Length(k, _) if k == line));
    let ang = g.constraints.iter().find(|(_, c)| matches!(c, Constraint::Angle(_, k, _) if k == line));
    assert_eq!((len.is_some(), ang.is_some()), (length, angle), "{receipt} {g:?}");
    assert!(receipt.contains("Joined at") && receipt.contains("Segment 36.056 mm at 33.69 degrees"), "{receipt}");
    match keep {
        Keep::Both => {
            assert!(!receipt.contains("not added"), "{receipt}");
            if triangle { assert_eq!(receipt, "Joined at (-30, -20). Segment 36.056 mm at 33.69 degrees. Closed outline"); }
        }
        Keep::Length => assert!(receipt.contains("The angle follows from the join and was not added"), "{receipt}"),
        Keep::Angle => assert!(receipt.contains("The length follows from the join and was not added"), "{receipt}"),
        Keep::Neither => assert!(receipt.contains("The length and angle follow from the join and were not added"), "{receipt}"),
    }
    if let Some(&(key, _)) = len {
        doc.sketch_set_dimension(id, key, 40.).unwrap();
        assert!((span(&doc) - 40.).abs() < 1e-6);
    }
    if let Some(&(key, Constraint::Angle(_, _, degrees))) = ang {
        doc.sketch_set_dimension(id, key, degrees + 5.).unwrap();
        let edited = doc.sketch_geometry(id).unwrap();
        let xy = |p| crate::dimensions::lookup(&edited.points, p).unwrap();
        let heading = (xy(b)[1] - xy(a)[1]).atan2(xy(b)[0] - xy(a)[0]).to_degrees().rem_euclid(360.);
        assert!((heading - degrees - 5.).abs() < 1e-5, "{heading} {degrees}");
    }
    if triangle && keep == Keep::Neither {
        for (mm, vertical) in [(30., 20.), (20., 25.)] {
            let &(key, _) = g.constraints.iter().find(|(_, c)| matches!(c, Constraint::Length(_, v) if *v == mm)).unwrap();
            doc.sketch_set_dimension(id, key, mm + 5.).unwrap();
            assert!((span(&doc) - 35_f64.hypot(vertical)).abs() < 1e-6);
        }
    }
}

#[test]
fn joined_sizes_by_freedom_target_and_act() {
    let mut failed = Vec::new();
    let mut cells = 0;
    for target in [Target::OpenEnd, Target::Origin, Target::Part] {
        for keep in [Keep::Both, Keep::Length, Keep::Angle, Keep::Neither] {
            for click in [false, true] {
                cells += 1;
                if std::panic::catch_unwind(|| join_cell(target, keep, click)).is_err() {
                    failed.push((target, keep, click));
                }
            }
        }
    }
    eprintln!("{cells} joined sizes, {} failed", failed.len());
    assert!(failed.is_empty(), "{failed:?}");
}

#[test]
fn joined_axes_by_freedom_and_act() {
    let mut failed = Vec::new();
    let mut cells = 0;
    for (end, text, axis) in [([40., 10.], "30 0", "horizontal"), ([10., 40.], "30 90", "vertical")] {
        for held in [false, true] {
            for by_click in [false, true] {
                cells += 1;
                if std::panic::catch_unwind(|| axis_cell(end, text, axis, held, by_click)).is_err() {
                    failed.push((axis, held, by_click));
                }
            }
        }
    }
    eprintln!("{cells} joined axes, {} failed", failed.len());
    assert!(failed.is_empty(), "{failed:?}");
}

fn axis_cell(end: P2, text: &str, axis: &str, held: bool, by_click: bool) {
    let (mut cx, mut app, id) = open();
    let start = [10., 10.];
    let a = app.s.doc.sketch_add_point(id, start, &[]).unwrap();
    let b = app.s.doc.sketch_add_point(id, end, &[]).unwrap();
    if held {
        let c = if axis == "horizontal" { Constraint::HorizontalPoints(a, b) }
            else { Constraint::VerticalPoints(a, b) };
        app.s.doc.sketch_constrain(id, c).unwrap();
    }
    click(&mut cx, &mut app, start);
    type_in(&mut cx, &mut app, text);
    if by_click { press(&mut cx, &mut app, [25., 25.], false); }
    else { return_in_field(&mut cx, &mut app, text); }
    let receipt = status(&cx, &app);
    let mut doc = saved(&app);
    let g = doc.sketch_geometry(id).unwrap();
    assert_eq!(doc.sketch_state(id).unwrap().freedom, 2, "{receipt} {g:?}");
    let direction = if axis == "horizontal" { Constraint::Horizontal(g.curves[0].0) } else { Constraint::Vertical(g.curves[0].0) };
    assert_eq!(g.constraints.iter().any(|(_, c)| *c == direction), !held, "{g:?}");
    assert_eq!(receipt.contains(&format!("The {axis} direction follows from the join and was not added")), held, "{receipt}");
    let &(key, _) = g.constraints.iter().find(|(_, c)| matches!(c, Constraint::Length(..))).unwrap();
    doc.sketch_set_dimension(id, key, 35.).unwrap();
}

#[path = "join_tests.rs"]
mod joins;
