//! A Loft's side is named by the line of its first section that lies under it, whatever order
//! the section's outline is stored in, and that name is read back from the file it was saved in
//! (decision N-334, review BE of `loftnames1`).
//!
//! 1. Generated: a rectangle stored from each of its four corners, either way round, and the same
//!    after each of its four lines is deleted and drawn again between its ends; a Loft of two
//!    equal such sections (built as an Extrude) and of unequal ones (rebuilt as rectangles); each
//!    side face. The test finds, from the document's sketch, the line lying under each side
//!    face; the side's name is that line, of the first section.
//! 2. Edits on real documents: a Sketch on Face and a Fillet on the side along Line 2 (+X) of a
//!    Loft 20 x 14 to 10 x 8, 20 high, through the redraw of Line 1 (they follow +X with the
//!    volume they had, nothing said), of Line 2 itself and of the whole outline from another
//!    corner (said gone), and through a first rectangle widened from equal to unequal sections
//!    (they follow +X: the same as the feature picked afresh there).
//! 3. Every kind of reference that can end at a Loft's side, on an unsymmetrical Loft: made, the
//!    Loft moved, saved, reopened: the same faces where they were, the second save byte for byte
//!    the first, and nothing said that was not said before.
use solid_engine::{Constraint, Curve, Engine, FacePick, HolePlacement, Mesh, MeshEngine, Outline, PickName, Plane, ProjectedCurve, Segment};
use solid_model::{Document, DrawRelation, ItemId};
use std::sync::Arc;

fn build(d: &Document, id: ItemId) -> Arc<Mesh> { MeshEngine::new().build(&d.tagged_solid_of(id).unwrap()).unwrap() }
fn rect(c: [f64; 2], w: f64, h: f64) -> Outline { Outline::Rect { center: c, size: [w, h] } }

/// A w x h rectangle about `c` as a path from corner `start` (0 low-left, 1 low-right, 2
/// high-right, 3 high-left), counter-clockwise (`step` 1) or clockwise (`step` 3), its fourth
/// line closing it.
fn path(c: [f64; 2], w: f64, h: f64, start: usize, step: usize) -> Outline {
    let (x, y) = (w / 2., h / 2.);
    let pts = [[c[0] - x, c[1] - y], [c[0] + x, c[1] - y], [c[0] + x, c[1] + y], [c[0] - x, c[1] + y]];
    Outline::Path { start: pts[start], segments: (1..4).map(|i| Segment::Line { to: pts[(start + step * i) % 4] }).collect() }
}

fn sketch(d: &mut Document, z: f64, o: Outline) -> ItemId {
    let s = d.add_sketch_placed(Plane::Xy, [0., 0., z], [0.; 3]).unwrap();
    d.try_sketch_add(s, o).unwrap();
    s
}

/// The lines of sketch `s`, by id, with their ends.
fn lines(d: &Document, s: ItemId) -> Vec<(u32, [f64; 2], [f64; 2])> {
    let g = d.sketch_geometry(s).unwrap();
    let pt = |id| g.points.iter().find(|p| p.0 == id).unwrap().1;
    g.curves.iter().filter_map(|&(id, c)| match c { Curve::Line { a, b } => Some((id, pt(a), pt(b))), _ => None }).collect()
}

/// Line `k` of sketch `s` deleted and drawn again between its two ends, as a designer does.
fn redraw(d: &mut Document, s: ItemId, k: u32) {
    let g = d.sketch_geometry(s).unwrap();
    let pt = |id| g.points.iter().find(|p| p.0 == id).unwrap().1;
    let Curve::Line { a, b } = g.curves.iter().find(|c| c.0 == k).unwrap().1 else { panic!("curve {k} is not a line") };
    d.sketch_remove_curve(s, k).unwrap();
    d.sketch_add_path(s, pt(a), &[Segment::Line { to: pt(b) }], &[DrawRelation::Shared(0, a), DrawRelation::Shared(1, b)]).unwrap();
}

/// The lines of the first section lying under each side face of `m` (its edge in the plane
/// z = `z0`), by the face's index: found from the sketch's geometry, not from any name.
fn under(d: &Document, s: ItemId, m: &Mesh, z0: f64) -> Vec<(usize, Vec<u32>)> {
    let ls = lines(d, s);
    let mut out = vec![];
    for (i, f) in m.face_info.iter().enumerate() {
        if f.normal.is_some_and(|n| n[2].abs() > 0.999) { continue; }
        let mut vs: Vec<[f64; 3]> = m.face_triangles().filter(|t| t.0 == i as u32).flat_map(|t| t.1).filter(|p| (p[2] - z0).abs() < 1e-6).collect();
        vs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        vs.dedup();
        let ids = ls.iter().filter(|(_, a, b)| {
            let (u, v) = (b[0] - a[0], b[1] - a[1]);
            vs.iter().filter(|p| {
                let (x, y) = (p[0] - a[0], p[1] - a[1]);
                (x * v - y * u).abs() < 1e-6 && x * u + y * v >= -1e-6 && x * u + y * v <= u * u + v * v + 1e-6
            }).count() >= 2
        }).map(|l| l.0).collect();
        out.push((i, ids));
    }
    out
}

/// N-334 (1), generated: 8 ways of storing a rectangle, each as drawn and after each of its four
/// lines is drawn again (40), by equal and unequal sections (80 Lofts), by their four sides (320
/// cells). Each side is named "side" along the one line under it, of the first section.
#[test]
fn a_lofts_side_is_named_by_the_line_under_it_however_its_outline_is_stored() {
    let (mut cells, mut faults) = (0, vec![]);
    for start in 0..4 {
        for step in [1, 3] {
            for redrawn in [None, Some(0), Some(1), Some(2), Some(3)] {
                for equal in [true, false] {
                    let mut d = Document::new();
                    let a = sketch(&mut d, 0., path([0.; 2], 20., 14., start, step));
                    let b = sketch(&mut d, 20., if equal { path([0.; 2], 20., 14., start, step) } else { path([0.; 2], 10., 8., start, step) });
                    if let Some(j) = redrawn {
                        for s in [a, b] {
                            let mut ids: Vec<u32> = lines(&d, s).iter().map(|l| l.0).collect();
                            ids.sort();
                            redraw(&mut d, s, ids[j]);
                        }
                    }
                    let l = d.loft(&[a, b]).unwrap();
                    let m = build(&d, l);
                    let cell = format!("from corner {start}, {}, {}, {} sections",
                        if step == 1 { "counter-clockwise" } else { "clockwise" },
                        redrawn.map_or("as drawn".into(), |j| format!("its line {} drawn again", j + 1)), if equal { "equal" } else { "unequal" });
                    assert!(m.exact, "{cell}");
                    let sides = under(&d, a, &m, 0.);
                    assert_eq!(sides.len(), 4, "{cell}: four sides");
                    for (i, ids) in sides {
                        cells += 1;
                        let name = m.face_name(i).map(|p| p.faces[0].clone());
                        let ok = matches!((&name, ids.as_slice()), (Some(f), [line]) if f.item == l && f.role == "side" && f.curve == Some(*line)
                            && matches!(f.parents.as_slice(), [p] if p.item == a && p.role == "section"));
                        if !ok { faults.push(format!("{cell}: face {i} lies on line {ids:?} and is named {name:?}")); }
                    }
                }
            }
        }
    }
    eprintln!("a Loft's sides by the line under each: {cells} cells, {} faults", faults.len());
    assert_eq!(cells, 320);
    assert!(faults.is_empty(), "{} of {cells} sides named otherwise than by the line under them:\n{}", faults.len(), faults.join("\n"));
}

/// The history of `root`: its volume, the middles of its faces (where it stands), the rows that
/// failed and why, and how many stored ends are said to be elsewhere.
fn state(d: &Document, root: ItemId) -> (Option<f64>, Vec<String>, Vec<String>, usize) {
    let h = d.build_history(root, &mut MeshEngine::new(), &|| false).unwrap();
    let mut why: Vec<String> = h.rows.iter().filter_map(|(id, r)| r.reason().map(|s| format!("{}: {s}", d.item(*id).unwrap().name))).collect();
    why.sort();
    let Some(m) = h.rows[&root].mesh.as_ref() else { return (None, vec![], why, 0) };
    let mut at: Vec<String> = m.face_info.iter().map(|f| format!("{:.3} {:.3} {:.3}", f.middle[0] + 0., f.middle[1] + 0., f.middle[2] + 0.)).collect();
    at.sort();
    let unheld = h.rows.values().flat_map(|r| r.mesh.iter().map(|m| m.unheld_ends.len())).sum();
    (Some(m.volume), at, why, unheld)
}

fn finish(d: &mut Document, l: ItemId, at: [f64; 3], chamfer: bool) -> ItemId {
    let m = build(d, l);
    let name = m.edge_name(m.edge_at(at).unwrap() as usize).expect("the Loft's edge has a name");
    let f = if chamfer { d.chamfer(l, 1., vec![at]) } else { d.fillet(l, 1., vec![at]) }.unwrap();
    d.set_pick_names(f, vec![Some(name)]);
    f
}

fn sketch_on(d: &mut Document, l: ItemId, face: usize) -> ItemId {
    let m = build(d, l);
    let (name, grid, plane) = m.sketch_support(face).expect("a named flat side carries a sketch");
    let fr = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let s = d.add_sketch(plane);
    d.attach_sketch(s, l, name, grid, plane, (fr.position, fr.rotation)).unwrap();
    d.try_sketch_add(s, rect([0.; 2], 4., 4.)).unwrap();
    d.extrude(s, 3.).unwrap()
}

/// The side face of `m` whose outward normal leans most along `dir` (x or y, by sign).
fn side(m: &Mesh, dir: [f64; 2]) -> usize {
    (0..m.face_info.len()).filter(|&i| m.face_info[i].normal.is_some_and(|n| n[2].abs() < 0.999))
        .max_by(|&i, &j| {
            let k = |i: usize| { let n = m.face_info[i].normal.unwrap(); n[0] * dir[0] + n[1] * dir[1] };
            k(i).total_cmp(&k(j))
        }).unwrap()
}

/// The middle of the extrusion `x` (its bounding box).
fn middle(d: &Document, x: ItemId) -> [f64; 3] {
    let m = build(d, x);
    std::array::from_fn(|i| (f64::from(m.min[i]) + f64::from(m.max[i])) / 2.)
}

/// N-334 (1), the edits: a Loft 20 x 14 to 10 x 8, 20 high, its volume by hand 20/6 (280 + 4 *
/// 165 + 80) = 3400. A Sketch on Face (a 4 x 4 square extruded 3: 48) and a Fillet of 1 on the
/// top edge of the side along Line 2 (+X). Line 1 drawn again: both follow +X with what they had,
/// nothing said. Line 2 drawn again, or the whole outline from another corner: both said gone.
/// Two equal right-first sections, the first then widened to 22 x 14: both follow +X, the Fillet
/// as the same Fillet picked afresh at that edge.
#[test]
fn a_reference_to_a_lofts_side_follows_its_line_through_edits_of_the_section() {
    let fill_volume = |d: &Document, f: ItemId| state(d, f).0.unwrap();
    let mut lines_out = vec![];
    for edit in ["Line 1 drawn again", "Line 2 drawn again", "the outline drawn again from another corner"] {
        for fillet in [false, true] {
            let mut d = Document::new();
            let a = sketch(&mut d, 0., rect([0.; 2], 20., 14.));
            let b = sketch(&mut d, 20., rect([0.; 2], 10., 8.));
            let l = d.loft(&[a, b]).unwrap();
            let m = build(&d, l);
            assert!((m.volume - 3400.).abs() < 1e-6, "the Loft: {}", m.volume);
            let line2 = lines(&d, a).into_iter().find(|(_, p, q)| p[0] == 10. && q[0] == 10.).unwrap().0;
            assert_eq!(d.sketch_curve_name(a, line2).as_deref(), Some("Line 2"));
            let root = if fillet { finish(&mut d, l, [5., 0., 20.], false) } else { sketch_on(&mut d, l, side(&m, [1., 0.])) };
            let before = state(&d, root);
            assert!(before.2.is_empty() && before.3 == 0, "{before:?}");
            let line1 = lines(&d, a).into_iter().find(|(_, p, q)| p[1] == -7. && q[1] == -7.).unwrap().0;
            match edit {
                "Line 1 drawn again" => redraw(&mut d, a, line1),
                "Line 2 drawn again" => redraw(&mut d, a, line2),
                _ => {
                    assert!(d.sketch_remove(a, 1));
                    d.try_sketch_add(a, path([0.; 2], 20., 14., 1, 1)).unwrap();
                }
            }
            let after = state(&d, root);
            let what = if fillet { "a Fillet on the +X side's top edge" } else { "a Sketch on Face on the +X side" };
            if edit == "Line 1 drawn again" {
                assert_eq!(after, before, "{what}, {edit}: it follows +X with what it had, nothing said");
                if !fillet { assert!((before.0.unwrap() - 48.).abs() < 1e-6 && middle(&d, root)[0] > 7., "{what}: {:?}", middle(&d, root)); }
                lines_out.push(format!("{what}, {edit}: {:.6} as before, nothing said", after.0.unwrap()));
            } else {
                let said = after.2.join(" ; ");
                assert!(said.contains("is gone") || said.contains("no longer"), "{what}, {edit}: said gone, not {after:?}");
                lines_out.push(format!("{what}, {edit}: {said}"));
            }
        }
    }
    // Equal sections (an Extrude) made unequal (rebuilt as rectangles).
    for fillet in [false, true] {
        let mut d = Document::new();
        let a = sketch(&mut d, 0., path([0.; 2], 20., 14., 1, 1));
        let b = sketch(&mut d, 20., path([0.; 2], 20., 14., 1, 1));
        let l = d.loft(&[a, b]).unwrap();
        let m = build(&d, l);
        let root = if fillet { finish(&mut d, l, [10., 0., 20.], false) } else { sketch_on(&mut d, l, side(&m, [1., 0.])) };
        assert!(d.sketch_set(a, 1, path([0.; 2], 22., 14., 1, 1)));
        let after = state(&d, root);
        let what = if fillet { "a Fillet on the +X side's top edge" } else { "a Sketch on Face on the +X side" };
        assert!(after.2.is_empty(), "{what}, widened: {after:?}");
        if fillet {
            // The same Fillet picked afresh on the +X top edge of the widened Loft, and on the
            // +Y one, which differs.
            let fresh = |at: [f64; 3]| {
                let mut e = Document::new();
                let a = sketch(&mut e, 0., path([0.; 2], 22., 14., 1, 1));
                let b = sketch(&mut e, 20., path([0.; 2], 20., 14., 1, 1));
                let l = e.loft(&[a, b]).unwrap();
                let f = finish(&mut e, l, at, false);
                fill_volume(&e, f)
            };
            let (x, y) = (fresh([10., 0., 20.]), fresh([0., 7., 20.]));
            assert!((after.0.unwrap() - x).abs() < 1e-6 && (x - y).abs() > 1e-3, "{what}, widened: {:?}, afresh on +X {x}, on +Y {y}", after.0);
            lines_out.push(format!("{what}, equal sections made unequal: {:.6}, afresh on +X {x:.6} (on +Y {y:.6})", after.0.unwrap()));
        } else {
            let mid = middle(&d, root);
            assert!(mid[0] > 9. && mid[1].abs() < 2., "{what}, widened: the extrusion stands at {mid:?}");
            lines_out.push(format!("{what}, equal sections made unequal: the extrusion at x {:.3}, y {:.3}", mid[0], mid[1]));
        }
    }
    eprintln!("{}", lines_out.join("\n"));
}

/// N-334 (2): every kind of reference that can stand on a Loft's side, on a Loft 20 x 14 to 10 x
/// 8 whose top is off centre (at x 2, y 1), so no two of its sides are alike: made, the Loft moved
/// 3 along y, saved, reopened. Reopened, each stands where it stood (its volume and the middles of
/// its faces), the reopened file saves byte for byte as the first, and nothing is said that was
/// not said before.
#[test]
fn every_reference_to_a_lofts_side_reopens_where_it_was_saved() {
    let mut faults = vec![];
    let kinds = ["a Fillet's pick", "a Chamfer's pick", "a Sketch on Face", "a Shell's open face", "a Hole on the face",
        "a Hole's edge distances", "a Linear Pattern's direction", "a Circular Pattern's axis", "a sketch's line on the face",
        "a sketch's line on a free plane"];
    for kind in kinds {
        let mut d = Document::new();
        let a = sketch(&mut d, 0., rect([0.; 2], 20., 14.));
        let b = sketch(&mut d, 20., rect([2., 1.], 10., 8.));
        let l = d.loft(&[a, b]).unwrap();
        let m = build(&d, l);
        let drill = FacePick { point: [2., 1., 20.], normal: [0., 0., 1.] };
        let top = m.face_at(drill.point, drill.normal).unwrap() as usize;
        let (fe, re) = ([2., -3., 20.], [7., 1., 20.]);
        let root = match kind {
            "a Fillet's pick" => finish(&mut d, l, re, false),
            "a Chamfer's pick" => finish(&mut d, l, re, true),
            "a Sketch on Face" => sketch_on(&mut d, l, side(&m, [1., 0.])),
            "a Shell's open face" | "a Hole on the face" => {
                let i = side(&m, [1., 0.]);
                let at = FacePick { point: m.face_info[i].middle, normal: m.face_info[i].normal.unwrap() };
                let f = if kind == "a Shell's open face" { d.shell(l, 1., Some(at)) } else { d.hole(l, 2., Some(3.), at) }.unwrap();
                d.set_pick_names(f, vec![m.face_name(i).cloned()]);
                f
            }
            "a Hole's edge distances" => {
                let p = HolePlacement::new(&m, solid_engine::placement_matrix([0.; 3], [0.; 3]), drill, m.face_name(top)).unwrap();
                let x = p.edge_at(m.edge_at(fe).unwrap() as usize, fe).unwrap();
                let y = p.edge_at(m.edge_at(re).unwrap() as usize, re).unwrap();
                let (_, names) = p.from_edges(&[x, y]).unwrap();
                let (at, names) = p.at_edge_distances(&names, [3., 2.]).unwrap();
                let h = d.hole(l, 2., None, at).unwrap();
                d.set_pick_names(h, names);
                h
            }
            "a Linear Pattern's direction" | "a Circular Pattern's axis" => {
                let h = d.hole(l, 1., None, drill).unwrap();
                let body = build(&d, h);
                let i = body.edge_at(fe).unwrap() as usize;
                if kind == "a Linear Pattern's direction" { d.pattern_on_edge(h, 2., 3, body.straight_edge_name(i).unwrap()).unwrap() } else {
                    let p = d.pattern_about_pick(h, 90., 2, body.edge_name(i).unwrap()).unwrap();
                    assert!(d.set_whole_body(p, true));
                    p
                }
            }
            _ => {
                let (s, es) = if kind == "a sketch's line on the face" {
                    let (name, grid, plane) = m.sketch_support(top).unwrap();
                    let fr = m.resolve_sketch_plane(&name, &grid, plane).unwrap();
                    let s = d.add_sketch(plane);
                    let es = m.project_edges(&name, fr).unwrap();
                    d.attach_sketch(s, l, name, grid, plane, (fr.position, fr.rotation)).unwrap();
                    (s, es.to_vec())
                } else {
                    let s = d.add_sketch_placed(Plane::Xy, [0., 0., 40.], [0.; 3]).unwrap();
                    let q = MeshEngine::new().build(&d.sketch_projection_query(s, &[l], &Default::default(), &Default::default()).unwrap()).unwrap();
                    (s, q.sketch_edges.to_vec())
                };
                d.try_sketch_add(s, rect([0.; 2], 10., 3.)).unwrap();
                let line2 = lines(&d, a).into_iter().find(|(_, p, q)| p[0] == 10. && q[0] == 10.).unwrap().0;
                let e = es.into_iter().find(|e| e.unique && e.name.faces.iter().any(|f| f.role == "side" && f.curve == Some(line2))
                    && e.name.faces.iter().any(|f| f.role == "section cap") && matches!(e.curve, Some(ProjectedCurve::Line { .. })))
                    .expect("the +X side's top edge to convert");
                let c = d.edit_on_part(s, None, |d| d.convert_edges(s, &[e], true)).unwrap()[0];
                d.edit_on_part(s, None, |d| d.sketch_constrain_many(s, &[Constraint::Equal(1, c), Constraint::Length(2, 3.)])).unwrap();
                d.extrude(s, 3.).unwrap()
            }
        };
        d.set_position(l, [0., 3., 0.]);
        let saved = state(&d, root);
        let text = d.to_json();
        let reopened = Document::from_json(&text).unwrap();
        let again = state(&reopened, root);
        let mut wrong = vec![];
        if again != saved { wrong.push(format!("reopened {again:?}, saved {saved:?}")); }
        if reopened.to_json() != text { wrong.push("the reopened file does not save byte for byte as the first".into()); }
        if !reopened.open_notes().is_empty() { wrong.push(format!("said on opening: {:?}", reopened.open_notes())); }
        if saved.0.is_none() || !saved.2.is_empty() { wrong.push(format!("not built as saved: {saved:?}")); }
        if !wrong.is_empty() { faults.push(format!("{kind}: {}", wrong.join("; "))); }
    }
    // Review AL's `loft-start`: a Chamfer on a block's edge that ends at a Loft's side, picked
    // again so its stored end names the side; the Loft moved 12 inward says so; saved and
    // reopened, it says the same.
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/notes/2026-12-12/review-al-5-evidence/parts/loft-start.solid.unchecked");
    let mut d = Document::open(&path).unwrap();
    let id = |d: &Document, name: &str| d.items().iter().find(|i| i.name == name).unwrap().id;
    let (cut, root, loft) = (id(&d, "Cut 1"), id(&d, "Chamfer 1"), id(&d, "Loft 1"));
    let Some(solid_model::Kind::Chamfer { edges, .. }) = d.item(root).map(|i| i.kind.clone()) else { panic!("no Chamfer") };
    let part = build(&d, cut);
    d.set_pick_names(root, edges.iter().map(|at| part.edge_name(part.edge_at(*at).unwrap() as usize)).collect());
    d.set_position(loft, [0., 12., 0.]);
    let saved = state(&d, root);
    let text = d.to_json();
    let reopened = Document::from_json(&text).unwrap();
    let again = state(&reopened, root);
    if saved.3 != 1 || again != saved || reopened.to_json() != text || !reopened.open_notes().is_empty() {
        faults.push(format!("loft-start picked again: saved {saved:?}, reopened {again:?}, notes {:?}, same text {}", reopened.open_notes(), reopened.to_json() == text));
    }
    eprintln!("references to a Loft's side reopened: {} kinds and loft-start, {} faults", kinds.len(), faults.len());
    assert!(faults.is_empty(), "{} of {} reopen elsewhere or say otherwise:\n{}", faults.len(), kinds.len() + 1, faults.join("\n"));
}

/// N-334 (2), the name's form: a Loft's side names its first section, so a Loft whose first
/// section becomes another sketch does not take the old name to that sketch's line of the same
/// number: the Fillet on the side along Line 2 is said gone when the sections are swapped.
#[test]
fn a_lofts_side_name_holds_its_section_and_is_gone_when_another_sketch_becomes_first() {
    let mut d = Document::new();
    let a = sketch(&mut d, 0., rect([0.; 2], 20., 14.));
    let b = sketch(&mut d, 20., rect([0.; 2], 10., 8.));
    let l = d.loft(&[a, b]).unwrap();
    let f = finish(&mut d, l, [5., 0., 20.], false);
    let name: PickName = d.item(f).unwrap().pick_names[0].clone().unwrap();
    let side = name.faces.iter().find(|s| s.role == "side").unwrap();
    assert!(matches!(side.parents.as_slice(), [p] if p.item == a && p.role == "section"), "{side:?}");
    // The same Loft with its sections taken the other way: the first section is now b.
    let text = d.to_json().replace(&format!("\"sections\": [{a}, {b}]"), &format!("\"sections\": [{b}, {a}]"));
    assert_ne!(text, d.to_json(), "the sections are swapped in the file");
    let swapped = Document::from_json(&text).unwrap();
    let after = state(&swapped, f);
    assert!(after.2.iter().any(|w| w.contains("is gone")), "the swapped Loft's Fillet: {after:?}");
}
