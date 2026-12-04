//! Review K, part 2: revcut2. The part a cut acts on, the axis, the pieces notice, adopt_staged.
use solid_engine::{Constraint, Engine, Mesh, MeshEngine, Outline, Plane, ProjectedCurve, ProjectedEdge, Segment};
use solid_model::{CombineMode, Document, ItemId, RevolveAxis, Shape, ShapeKind};
use std::collections::HashSet;
use std::f64::consts::PI;

fn boxed(d: &mut Document, size: [f64; 3], at: [f64; 3]) -> ItemId {
    let b = d.add(ShapeKind::Box);
    d.set_shape(b, Shape::Box { width: size[0], height: size[1], depth: size[2] });
    d.set_position(b, at);
    b
}
fn names(d: &Document, ids: &[ItemId]) -> Vec<String> { ids.iter().map(|i| d.item(*i).map_or("?".into(), |x| x.name.clone())).collect() }
/// Run a cut through draft_cut as the window does; say which part it went into and the volume.
fn cut(label: &str, d: &mut Document, sketch: ItemId, command: &str, turn: Option<RevolveAxis>) -> Option<(ItemId, f64)> {
    let draft = d.draft_cut(command, &[sketch], None);
    let draft = match (draft, turn) { (Ok(x), Some(a)) => x.with_turn(a, 360.), (x, _) => x };
    let draft = match draft { Ok(x) => x, Err(e) => { println!("RC2 {label} [{command}]: REFUSED {e}"); return None } };
    let edit = match draft.build(&mut MeshEngine::new(), &|| false) { Ok(x) => x, Err(e) => { println!("RC2 {label} [{command}]: BUILD REFUSED {}", e.message); return None } };
    let v = edit.mesh().volume;
    let pieces = edit.mesh().combination.as_ref().and_then(|c| c.split_pieces);
    match d.commit_extrusion(edit) {
        Ok((c, _)) => {
            let into = d.inputs_of(c).first().map(|i| i.name.clone());
            println!("RC2 {label} [{command}]: cut into {into:?}; volume {v:.6}; split_pieces {pieces:?}");
            Some((c, v))
        }
        Err(e) => { println!("RC2 {label} [{command}]: commit refused {e}"); None }
    }
}
fn query(d: &Document, s: ItemId) -> std::sync::Arc<Mesh> { MeshEngine::new().build(&d.sketch_plane_query(s).unwrap()).unwrap() }
fn line(m: &Mesh, axis: usize, c: f64, source: Option<ItemId>) -> Option<ProjectedEdge> {
    m.sketch_edges.iter().find(|e| e.unique && (source.is_none() || e.source == source) && matches!(e.curve, Some(ProjectedCurve::Line { a, b }) if (a[axis] - c).abs() < 1e-6 && (b[axis] - c).abs() < 1e-6)).cloned()
}
fn project(d: &mut Document, s: ItemId, edge: &ProjectedEdge, point: u32, gap: f64) -> Result<u32, String> {
    d.edit_on_part(s, None, |d| {
        let curve = d.convert_edges(s, std::slice::from_ref(edge), true)?[0];
        d.sketch_constrain(s, Constraint::DistanceToLine(point, curve, gap))
    })
}

#[test]
fn zzk_revcut2_parts() {
    // Two boxes 20 wide at x = 0 and x = 100 (10 x 10 in y, z). A rectangle over B, positioned by a
    // dimension to A's edge (a projection of A only).
    for command in ["Extrude Cut", "Revolve Cut"] {
        let mut d = Document::new();
        let a = boxed(&mut d, [20., 10., 10.], [0., 0., 0.]);
        let b = boxed(&mut d, [20., 10., 10.], [100., 0., 0.]);
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [100., 0.], size: [4., 4.] }).unwrap();
        let m = query(&d, s);
        let e = line(&m, 0, 10., Some(a));
        println!("RC2 projections offered: {}", m.sketch_edges.len());
        if let Some(e) = e { println!("RC2   dimension to A: {:?}", project(&mut d, s, &e, 1, 88.)); }
        let axis = if command == "Revolve Cut" { Some(RevolveAxis::Vertical) } else { None };
        let before = d.to_json();
        cut("profile over B, a projection of A only", &mut d, s, command, axis);
        // The same without the projection: the control.
        let mut d2 = Document::new();
        let _a = boxed(&mut d2, [20., 10., 10.], [0., 0., 0.]);
        let _b = boxed(&mut d2, [20., 10., 10.], [100., 0., 0.]);
        let s2 = d2.add_sketch(Plane::Xy);
        d2.try_sketch_add(s2, Outline::Rect { center: [100., 0.], size: [4., 4.] }).unwrap();
        cut("control: profile over B, no projection", &mut d2, s2, command, axis);
        let _ = (b, before);
    }
    // Projections to both parts; the profile over both.
    let mut d = Document::new();
    let a = boxed(&mut d, [20., 10., 10.], [0., 0., 0.]);
    let b = boxed(&mut d, [20., 10., 10.], [30., 0., 0.]);
    let s = d.add_sketch(Plane::Xy);
    d.try_sketch_add(s, Outline::Rect { center: [15., 0.], size: [24., 4.] }).unwrap();
    let m = query(&d, s);
    if let (Some(ea), Some(eb)) = (line(&m, 0, 10., Some(a)), line(&m, 0, 20., Some(b))) {
        println!("RC2   dims {:?} {:?}", project(&mut d, s, &ea, 1, 7.), project(&mut d, s, &eb, 2, 7.));
    }
    cut("profile over both, projections to both", &mut d, s, "Extrude Cut", None);
    let _ = names(&d, &[a, b]);
    // A projection's part deleted, then the cut.
    let mut d = Document::new();
    let a = boxed(&mut d, [20., 10., 10.], [0., 0., 0.]);
    let _b = boxed(&mut d, [20., 10., 10.], [100., 0., 0.]);
    let s = d.add_sketch(Plane::Xy);
    d.try_sketch_add(s, Outline::Rect { center: [100., 0.], size: [4., 4.] }).unwrap();
    let m = query(&d, s);
    if let Some(e) = line(&m, 0, 10., Some(a)) { let _ = project(&mut d, s, &e, 1, 88.); }
    let _ = d.delete_unasked(&[a], &HashSet::new());
    println!("RC2   A deleted: {:?}", d.item(a).is_some());
    cut("projection's part deleted", &mut d, s, "Extrude Cut", None);
    // A projection's part suppressed? (a root cannot be suppressed; a Duplicate instead)
    let mut d = Document::new();
    let a = boxed(&mut d, [20., 10., 10.], [0., 0., 0.]);
    let s = d.add_sketch(Plane::Xy);
    d.try_sketch_add(s, Outline::Rect { center: [0., 0.], size: [4., 4.] }).unwrap();
    let m = query(&d, s);
    if let Some(e) = line(&m, 0, 10., Some(a)) { let _ = project(&mut d, s, &e, 1, 8.); }
    let copy = d.duplicate(&[a]);
    println!("RC2   duplicate {copy:?} at {:?}", copy.first().and_then(|c| d.item(*c)).map(|i| i.position));
    cut("projection to A, A duplicated in place", &mut d, s, "Extrude Cut", None);
}

#[test]
fn zzk_revcut2_axis_and_ids() {
    // A shaft r 10 (x from -50 to 55, about the sketch's Horizontal axis) and a groove section.
    for axis_case in ["Horizontal", "drawn centreline", "two centrelines"] {
        let mut d = Document::new();
        let sk = d.add_sketch(Plane::Xy);
        d.try_sketch_add(sk, Outline::Rect { center: [2.5, 5.], size: [105., 10.] }).unwrap();
        let shaft = d.revolve_on(sk, RevolveAxis::Horizontal, 360.).unwrap();
        let g = d.add_sketch(Plane::Xy);
        d.try_sketch_add(g, Outline::Rect { center: [0., 8.], size: [4., 4.] }).unwrap();
        let axis = match axis_case {
            "Horizontal" => RevolveAxis::Horizontal,
            _ => {
                d.sketch_add_path(g, [-30., 0.], &[Segment::Line { to: [30., 0.] }], &[]).unwrap();
                if axis_case == "two centrelines" { d.sketch_add_path(g, [-30., 3.], &[Segment::Line { to: [30., 3.] }], &[]).unwrap(); }
                let lines = d.revolve_centrelines(g);
                println!("RC2 axis {axis_case}: centrelines {lines:?}");
                RevolveAxis::Line(lines[0])
            }
        };
        let r = cut(&format!("groove about {axis_case}"), &mut d, g, "Revolve Cut", Some(axis));
        // Hand figure: a ring of radii 6..10 (clipped at the shaft's 10), 4 long: pi (100 - 36) 4.
        if let Some((c, v)) = r { println!("RC2   removed {:.6} want {:.6}", PI * 100. * 105. - v, PI * 64. * 4.); let _ = c; }
        // Edit the sketch at once.
        let pt = d.sketch_add_point(g, [5., 5.], &[]);
        let ln = d.sketch_add_path(g, [6., 6.], &[Segment::Line { to: [7., 7.] }], &[]);
        let ci = d.try_sketch_add(g, Outline::Circle { center: [20., 20.], radius: 1. });
        let dim = d.sketch_constrain(g, Constraint::Length(1, 4.));
        println!("RC2   edits after the cut: point {:?} line {:?} circle {:?} length {:?}", pt.is_ok(), ln.is_ok(), ci.is_ok(), dim.map_err(|e| e));
        let ids_before = d.to_json();
        let id_line = |t: &str| t.lines().filter(|l| l.contains("next_ids")).map(str::trim).collect::<Vec<_>>().join(" ");
        let roots: Vec<_> = d.roots().iter().filter(|i| i.is_body()).map(|i| i.id).collect();
        let del = d.delete_unasked(&[roots[0]], &HashSet::new());
        let undone = d.undo();
        println!("RC2   Delete {:?} and Undo {undone}: same bytes {}; next_ids before [{}] after [{}]", del.map(|x| x.1), d.to_json() == ids_before, id_line(&ids_before), id_line(&d.to_json()));
        let reopened = Document::from_json(&d.to_json()).map(|x| x.to_json() == d.to_json());
        println!("RC2   reopen same bytes {reopened:?}");
        let _ = shaft;
    }
}

#[test]
fn zzk_revcut2_pieces() {
    let report = |d: &Document, id: ItemId| MeshEngine::new().build(&d.tagged_solid_of(id).unwrap()).map(|m| (m.combination.as_ref().and_then(|c| c.split_pieces), format!("{:.3}", m.volume), m.exact));
    // A box 40 x 20 x 30 cut by a slab 4 wide in x, through the whole height: two pieces.
    let mut d = Document::new();
    let b = boxed(&mut d, [40., 20., 30.], [0.; 3]);
    let t = boxed(&mut d, [4., 18., 40.], [0., 1., 0.]);
    let c = d.combine(CombineMode::Cut, &[b, t]).unwrap();
    println!("RC2 PIECES slot 18 of 20 high: {:?}", report(&d, c));
    d.set_shape(t, Shape::Box { width: 4., height: 30., depth: 40. });
    println!("RC2 PIECES slot made through by an edit of the tool: {:?}", report(&d, c));
    d.undo();
    println!("RC2 PIECES after Undo: {:?}", report(&d, c));
    // The stock made thinner upstream (the designer's rim): box height 20 -> 16, the tool 18 high from y=-8 to 10.
    d.set_shape(b, Shape::Box { width: 40., height: 16., depth: 30. });
    println!("RC2 PIECES stock thinned under the tool: {:?}", report(&d, c));
    // Three pieces: two slots.
    let mut d = Document::new();
    let b = boxed(&mut d, [40., 20., 30.], [0.; 3]);
    let t1 = boxed(&mut d, [4., 30., 40.], [-8., 0., 0.]);
    let t2 = boxed(&mut d, [4., 30., 40.], [8., 0., 0.]);
    let c = d.combine(CombineMode::Cut, &[b, t1, t2]).unwrap();
    println!("RC2 PIECES two slots in one cut: {:?}", report(&d, c));
    // Second cut that removes a whole loose piece: pieces go from 2 to...
    let t3 = boxed(&mut d, [12., 30., 40.], [16., 0., 0.]);
    let c2 = d.combine(CombineMode::Cut, &[c, t3]).unwrap();
    println!("RC2 PIECES a later cut removes the right-hand piece whole: {:?}", report(&d, c2));
    // A cavity is no piece.
    let mut d = Document::new();
    let b = boxed(&mut d, [40., 20., 30.], [0.; 3]);
    let t = boxed(&mut d, [4., 4., 4.], [0.; 3]);
    let c = d.combine(CombineMode::Cut, &[b, t]).unwrap();
    println!("RC2 PIECES a cavity: {:?}", report(&d, c));
    // A Hole that severs: a 30 mm hole through a 20 mm-wide bar along y.
    let mut d = Document::new();
    let b = boxed(&mut d, [20., 10., 60.], [0.; 3]);
    let h = d.hole(b, 22., None, solid_engine::FacePick { point: [0., 5., 0.], normal: [0., 1., 0.] }).unwrap();
    println!("RC2 PIECES a Hole of 22 through a bar 20 wide: {:?}", report(&d, h));
    // A Mirror of a severing cut.
    let mut d = Document::new();
    let b = boxed(&mut d, [40., 20., 30.], [0.; 3]);
    let t = boxed(&mut d, [4., 30., 40.], [8., 0., 0.]);
    let c = d.combine(CombineMode::Cut, &[b, t]).unwrap();
    let m = d.mirror_with_mode(c, solid_model::Plane3::Yz, 0., true, false);
    println!("RC2 PIECES mirror of the cut (feature): {:?} -> {:?}", m, m.map(|m| report(&d, m)));
    let saved = d.to_json();
    let back = Document::from_json(&saved).unwrap();
    println!("RC2 PIECES the cut after save/reopen: {:?}", report(&back, c));
}

#[test]
fn zzk_revcut2_sheave_and_projected_axes() {
    let text = include_str!("../../../docs/notes/2026-12-03/by-hand-8/parts/sheave-rc2.solid");
    let mut d = Document::from_json(text).unwrap();
    let lines = d.revolve_centrelines(15);
    println!("RC2 SHEAVE centrelines of Sketch 5: {lines:?} (curves 3, 4 are projections)");
    let before = MeshEngine::new().build(&d.tagged_solid_of(14).unwrap()).map(|m| m.volume);
    let r = cut("sheave Sketch 5 about its centreline", &mut d, 15, "Revolve Cut", lines.first().map(|&l| RevolveAxis::Line(l)));
    // Hand figure: the groove section x 8..11 (3 long), radii 20..26 about the x axis, if all in material.
    if let (Ok(b), Some((_, v))) = (before, r) { println!("RC2 SHEAVE removed {:.6}; a full ring pi (26^2 - 20^2) 3 = {:.6}", b - v, PI * (676. - 400.) * 3.); }
    // Only projections: drop the drawn centreline (curve 1) from a copy.
    let mut d = Document::from_json(text).unwrap();
    let removed = d.sketch_remove_curve(15, 1);
    println!("RC2 SHEAVE centreline removed {:?}: centrelines now {:?}", removed.is_ok(), d.revolve_centrelines(15));
    let draft = d.draft_cut("Revolve Cut", &[15], None).map(|_| "drafted");
    println!("RC2 SHEAVE no drawn centreline, projections only: draft {draft:?}");
}
