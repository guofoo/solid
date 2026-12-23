//! Review EA, items 3, 4, 5, 6 (making) and 12: cases with the place by the reviewer's own
//! arithmetic (written as numbers below; no file of the branch's tests is read).
//! Args: <tag> <shard> <shards> <out.tsv> <tmp-parent> <files-dir>
#[path = "../tests/support/temp_place.rs"]
mod temp_place;

use solid_engine::{FacePick, HolePlacement, Mesh, MeshEngine, Outline, Plane, Plane3, P3, LAST_ALLOWANCE};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternKind};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

const UP: P3 = [0., 0., 1.];
const DY: f64 = 0.8660254037844386; // sqrt(1 - 0.5^2): a r=1 bore centred 0.5 below a cap cuts it 0.866 either side
const DRILL_EDGE: f64 = -4.5 + DY; // -3.6339745962
const DRILL_MID: f64 = (5. + DRILL_EDGE) / 2.; // 0.6830127019

fn build(d: &Document, root: ItemId) -> Result<Arc<Mesh>, String> {
    let s = d.tagged_solid_of(root).ok_or("no solid")?;
    MeshEngine::new().build_within(&s, LAST_ALLOWANCE).map_err(|e| e.message)
}
fn place(d: &Document, stock: ItemId, feat: ItemId) -> Result<(P3, f64, bool), String> {
    let a = build(d, feat)?;
    let b = build(d, stock)?;
    let dv = a.volume - b.volume;
    if dv.abs() < 1e-9 * (1. + b.volume.abs()) { return Err(format!("NOMAT dv={dv:e}")); }
    Ok(([0, 1, 2].map(|k| (a.volume * a.centre[k] - b.volume * b.centre[k]) / dv), dv, a.exact))
}
fn bx(d: &mut Document, c: [f64; 2], s: [f64; 2], z: f64) -> ItemId {
    let k = d.add_sketch_placed(Plane::Xy, [0., 0., z], [0.; 3]).unwrap();
    d.try_sketch_add(k, Outline::Rect { center: c, size: s }).unwrap();
    k
}
fn cut(d: &mut Document, stock: ItemId, c: [f64; 2], s: [f64; 2], z: f64, h: f64) -> ItemId {
    let k = bx(d, c, s, z);
    d.extrude_on_body(CombineMode::Cut, stock, k, h).unwrap().0
}
fn centre_hole(d: &mut Document, stock: ItemId, pt: P3, n: P3, dia: f64, depth: f64) -> Result<ItemId, String> {
    let m = build(d, stock)?;
    let fi = m.face_at(pt, n).ok_or(format!("no face at {pt:?}"))?;
    let (at, name) = m.anchored_hole_entry(m.face_name(fi as usize).ok_or("unnamed")?, FacePick { point: pt, normal: n }).ok_or("anchor")?;
    let h = d.hole(stock, dia, Some(depth), at).ok_or("hole")?;
    let id = solid_engine::placement_matrix([0.; 3], [0.; 3]);
    let (at, c) = HolePlacement::new(&m, id, at, Some(&name)).ok_or("placement")?.centred().map_err(|e| e.message)?;
    d.set_hole_pick(h, at);
    d.set_pick_names(h, vec![Some(c)]);
    Ok(h)
}
fn edges_hole(d: &mut Document, stock: ItemId, pt: P3, e1: P3, e2: P3, dia: f64, depth: f64) -> Result<ItemId, String> {
    let m = build(d, stock)?;
    let fi = m.face_at(pt, UP).ok_or("no face")?;
    let (at, name) = m.anchored_hole_entry(m.face_name(fi as usize).ok_or("unnamed")?, FacePick { point: pt, normal: UP }).ok_or("anchor")?;
    let id = solid_engine::placement_matrix([0.; 3], [0.; 3]);
    let g = HolePlacement::new(&m, id, at, Some(&name)).ok_or("placement")?;
    let i1 = m.edge_at(e1).ok_or("no edge 1")?;
    let i2 = m.edge_at(e2).ok_or("no edge 2")?;
    let n1 = g.edge_at(i1 as usize, e1).map_err(|e| e.message)?;
    let n2 = g.edge_at(i2 as usize, e2).map_err(|e| e.message)?;
    let (at, names) = g.from_edges(&[n1, n2]).map_err(|e| e.message)?;
    let h = d.hole(stock, dia, Some(depth), at).ok_or("hole")?;
    d.set_pick_names(h, names);
    Ok(h)
}
fn drill(d: &mut Document, stock: ItemId, pt: P3, n: P3, dia: f64) -> Result<ItemId, String> {
    let m = build(d, stock)?;
    let fi = m.face_at(pt, n).ok_or(format!("no drill face at {pt:?}"))?;
    let (_, name) = m.anchored_hole_entry(m.face_name(fi as usize).ok_or("unnamed")?, FacePick { point: pt, normal: n }).ok_or("anchor")?;
    let h = d.hole(stock, dia, None, FacePick { point: pt, normal: n }).ok_or("hole")?;
    d.set_pick_names(h, vec![Some(name)]);
    Ok(h)
}
fn finish(d: &mut Document, stock: ItemId, pts: Vec<P3>, size: f64, fillet: bool) -> Result<ItemId, String> {
    let m = build(d, stock)?;
    let mut names = Vec::new();
    for &p in &pts {
        let ei = m.edge_at(p).ok_or(format!("no edge at {p:?}"))?;
        names.push(Some(m.edge_name(ei as usize).ok_or("unnamed edge")?));
    }
    let f = if fillet { d.fillet(stock, size, pts) } else { d.chamfer(stock, size, pts) }.ok_or("finish refused")?;
    d.set_pick_names(f, names);
    Ok(f)
}
fn shell(d: &mut Document, stock: ItemId, pt: P3, n: P3, t: f64) -> Result<ItemId, String> {
    let m = build(d, stock)?;
    let fi = m.face_at(pt, n).ok_or("no shell face")?;
    let name = m.face_name(fi as usize).ok_or("unnamed")?.clone();
    let s = d.shell(stock, t, Some(FacePick { point: pt, normal: n })).ok_or("shell refused")?;
    d.set_pick_names(s, vec![Some(name)]);
    Ok(s)
}

type Edit = Box<dyn Fn(&mut Document) -> bool>;
struct Made { d: Document, stock: ItemId, feat: ItemId, edit: Edit, ha: P3, hj: P3, stock_j: Option<ItemId> }

struct Ctx { tag: String, tmp: PathBuf, files: PathBuf, out: std::fs::File }

fn cls(r: &Result<(P3, f64, bool), String>, hand: P3) -> String {
    match r {
        Ok((p, dv, ex)) => {
            let dd = (0..3).map(|k| (p[k] - hand[k]).powi(2)).sum::<f64>().sqrt();
            let c = if dd <= 1e-6 { "AT_HAND" } else if dd < 2e-3 { "NEAR" } else { "ELSEWHERE" };
            format!("{c}\t{:.9},{:.9},{:.9}\td={dd:.2e}\tdv={dv:.9}\texact={ex}", p[0], p[1], p[2])
        }
        Err(e) => {
            let c = if e.contains(" is gone.") || e.contains(" has split.") { "MAINWORDS" } else { "FAIL_OTHER" };
            format!("{c}\t\t\t\t{}", e.replace(['\n', '\t'], " "))
        }
    }
}

fn catch(f: &dyn Fn() -> Result<Made, String>) -> Result<Made, String> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f())) {
        Ok(r) => r,
        Err(e) => Err(format!("PANIC {}", e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default())),
    }
}

/// Apart, joined, undone, redone, reopened from a saved file; the made documents are kept.
fn five(cx: &mut Ctx, name: &str, f: &dyn Fn() -> Result<Made, String>) {
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| five_in(cx, name, catch(f))));
    if let Err(e) = r {
        let msg = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
        writeln!(cx.out, "{}\t{name}\tany\tPANIC\t\t\t\t{}", cx.tag, msg.replace(['\n', '\t'], " ")).unwrap();
    }
}

fn five_in(cx: &mut Ctx, name: &str, m: Result<Made, String>) {
    let mut m = match m {
        Ok(m) => m,
        Err(e) => { writeln!(cx.out, "{}\t{name}\tsetup\tSETUP_FAIL\t\t\t\t{}", cx.tag, e.replace(['\n', '\t'], " ")).unwrap(); return; }
    };
    let hf = |p: P3| format!("{:.9},{:.9},{:.9}", p[0], p[1], p[2]);
    let mut row = |cx: &mut Ctx, st: &str, r: Result<(P3, f64, bool), String>, h: P3| {
        writeln!(cx.out, "{}\t{name}\t{st}\t{}\thand={}", cx.tag, cls(&r, h), hf(h)).unwrap();
    };
    let r = place(&m.d, m.stock, m.feat);
    row(cx, "apart", r, m.ha);
    let _ = std::fs::create_dir_all(&cx.files);
    let _ = m.d.save(&cx.files.join(format!("{name}-apart.solid.unchecked")));
    if !(m.edit)(&mut m.d) { writeln!(cx.out, "{}\t{name}\tjoined\tEDIT_REFUSED", cx.tag).unwrap(); return; }
    let sj = m.stock_j.unwrap_or(m.stock);
    let r = place(&m.d, sj, m.feat);
    row(cx, "joined", r, m.hj);
    if !m.d.undo() { writeln!(cx.out, "{}\t{name}\tundone\tUNDO_REFUSED", cx.tag).unwrap(); return; }
    let r = place(&m.d, m.stock, m.feat);
    row(cx, "undone", r, m.ha);
    if !m.d.redo() { writeln!(cx.out, "{}\t{name}\tredone\tREDO_REFUSED", cx.tag).unwrap(); return; }
    let r = place(&m.d, sj, m.feat);
    row(cx, "redone", r, m.hj);
    let tp = temp_place::TempPlace::inside(&cx.tmp, "ea-hand");
    let p = tp.join("x.solid");
    m.d.save(&p).unwrap();
    let _ = std::fs::copy(&p, cx.files.join(format!("{name}-joined.solid.unchecked")));
    writeln!(cx.out, "{}\t{name}\tids\tstock={}\tfeat={}", cx.tag, m.stock, m.feat).unwrap();
    let r = Document::open(&p).and_then(|re| place(&re, sj, m.feat));
    row(cx, "reopened", r, m.hj);
    cx.out.flush().unwrap();
}

fn linear_boxes(d: &mut Document, n: usize, spacing: f64) -> ItemId {
    let s = bx(d, [0., 0.], [10., 10.], 0.);
    let b = d.extrude(s, 10.).unwrap();
    d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing, count: n as u32 }).unwrap()
}
fn set_lin(r: ItemId, n: usize, spacing: f64) -> Edit {
    Box::new(move |d: &mut Document| d.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing, count: n as u32 }))
}

/// Item 3: two boxes 10x10x10, copy 2 at x 10..20 apart; joined at spacing 10 (touching) or 8 (overlapping).
fn item3(cx: &mut Ctx, idx: &mut usize, shard: usize, shards: usize) {
    let laters = ["none", "notch", "strip14", "strip18", "drill", "chamferX", "filletX", "chamferY", "filletY", "chamferOther"];
    for (g, sp) in [("touch", 10.), ("overlap", 8.)] {
        let shift = 15. - sp; // copy 2 moves by -shift
        for l in laters {
            for reader in ["centre", "edges"] {
                *idx += 1;
                if *idx % shards != shard { continue; }
                let name = format!("i3_{g}_{l}_{reader}");
                let made = || -> Result<Made, String> {
                    let mut d = Document::new();
                    let r = linear_boxes(&mut d, 2, 15.);
                    let stock = match l {
                        "none" => r,
                        "notch" => cut(&mut d, r, [12.5, -4.75], [2., 2.5], 8., 3.),
                        "strip14" => cut(&mut d, r, [18., 0.], [8., 14.], 8., 3.),
                        "strip18" => cut(&mut d, r, [20., 0.], [4., 14.], 8., 3.),
                        "drill" => drill(&mut d, r, [-5., -4.5, 9.5], [-1., 0., 0.], 2.)?,
                        "chamferX" => finish(&mut d, r, vec![[20., 0., 10.]], 0.5, false)?,
                        "filletX" => finish(&mut d, r, vec![[20., 0., 10.]], 0.5, true)?,
                        "chamferY" => finish(&mut d, r, vec![[15., -5., 10.]], 0.5, false)?,
                        "filletY" => finish(&mut d, r, vec![[15., -5., 10.]], 0.5, true)?,
                        "chamferOther" => finish(&mut d, r, vec![[-5., 0., 10.]], 0.5, false)?,
                        _ => unreachable!(),
                    };
                    // Centre by hand: the middle of the picked cap's extent in x and in y.
                    let (xa, xj_touch, xj_over, y) = match l {
                        "strip14" => (12., 9.5, 8., 0.),     // x 10..14 | 5..14 | 3..13 (the cut meets nothing)
                        "strip18" => (14., 10., 8., 0.),     // x 10..18 | 5..15 | 3..13
                        "drill" => (15., 10., 8., DRILL_MID), // y -3.634..5
                        "chamferX" | "filletX" => (14.75, 9.75, 7.75, 0.),
                        "chamferY" | "filletY" => (15., 10., 8., 0.25), // y -4.5..5
                        _ => (15., 10., 8., 0.),
                    };
                    let xj = if sp == 10. { xj_touch } else { xj_over };
                    let (feat, ha, hj) = if reader == "centre" {
                        let pick = match l { "strip14" => [12., 1., 10.], _ => [15., 1., 10.] };
                        let h = centre_hole(&mut d, stock, pick, UP, 2., 2.)?;
                        (h, [xa, y, 9.], [xj, y, 9.])
                    } else {
                        // Two edges: the cap's -Y edge and -X edge; picked at (12, 0): 2 from -X, (0 - ey) from -Y.
                        let ey = match l { "drill" => DRILL_EDGE, "chamferY" | "filletY" => -4.5, _ => -5. };
                        let h = edges_hole(&mut d, stock, [12., 0., 10.], [10.5, ey, 10.], [10., 0., 10.], 2., 2.)?;
                        (h, [12., 0., 9.], [12. - shift, 0., 9.])
                    };
                    Ok(Made { d, stock, feat, edit: set_lin(r, 2, sp), ha, hj, stock_j: None })
                };
                five(cx, &name, &made);
            }
        }
    }
}

/// Item 4: later steps on the other repeats. Each returns (doc, repeat, edit, picked-cap point apart, cap centre apart, joined).
fn item4(cx: &mut Ctx, idx: &mut usize, shard: usize, shards: usize) {
    // --- Circular: 4 boxes x 7..17 about Z; the picked copy at 90 deg is x -5..5, y 7..17; joined (sketch moved -7): y 0..10.
    let circ = || -> (Document, ItemId, Edit) {
        let mut d = Document::new();
        let s = bx(&mut d, [12., 0.], [10., 10.], 0.);
        let b = d.extrude(s, 10.).unwrap();
        let r = d.pattern(b, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 360., count: 4 }).unwrap();
        (d, r, Box::new(move |d: &mut Document| { d.set_position(s, [-7., 0., 0.]); true }))
    };
    type Later = (&'static str, Box<dyn Fn(&mut Document, ItemId) -> Result<ItemId, String>>, [f64; 2], [f64; 2], f64);
    let circ_laters: Vec<Later> = vec![
        ("none", Box::new(|_d, r| Ok(r)), [0., 12.], [0., 5.], 9.),
        ("cutPicked", Box::new(|d, r| Ok(cut(d, r, [4.5, 13.], [5., 14.], 8., 3.))), [-1.5, 12.], [0., 5.], 9.), // x 2..7, y 6..20: apart x -5..2; joined a corner notch only
        ("cutPickedNothingJoined", Box::new(|d, r| Ok(cut(d, r, [0., 19.], [14., 12.], 8., 3.))), [0., 10.], [0., 5.], 9.), // y 13..25
        ("drillFromOther", Box::new(|d, r| drill(d, r, [-4.5, -17., 9.5], [0., -1., 0.], 2.)), [DRILL_MID, 12.], [DRILL_MID, 5.], 9.),
        ("filletPicked", Box::new(|d, r| finish(d, r, vec![[0., 17., 10.]], 0.5, true)), [0., 11.75], [0., 4.75], 9.),
        ("chamferPicked", Box::new(|d, r| finish(d, r, vec![[0., 17., 10.]], 0.5, false)), [0., 11.75], [0., 4.75], 9.),
        ("shellPicked", Box::new(|d, r| shell(d, r, [0., 17., 5.], [0., 1., 0.], 1.)), [0., 12.], [0., 5.], 9.5),
        ("shellOther", Box::new(|d, r| shell(d, r, [17., 0., 5.], [1., 0., 0.], 1.)), [0., 12.], [0., 5.], 9.5),
    ];
    for (l, f, ha, hj, z) in circ_laters {
        *idx += 1;
        if *idx % shards != shard { continue; }
        let made = || -> Result<Made, String> {
            let (mut d, r, edit) = circ();
            let stock = f(&mut d, r)?;
            let pick = if l == "cutPicked" { [-2., 12., 10.] } else if l == "cutPickedNothingJoined" { [0., 9., 10.] } else { [1., 12., 10.] };
            let h = centre_hole(&mut d, stock, pick, UP, 2., 2.)?;
            Ok(Made { d, stock, feat: h, edit, ha: [ha[0], ha[1], z], hj: [hj[0], hj[1], z], stock_j: None })
        };
        five(cx, &format!("i4_circ_{l}"), &made);
    }
    // --- Mirror (kept): seed x -5..5, mirror plane x = 7.5 -> copy x 10..20; joined plane x = 5 -> copy x 5..15.
    // --- Feature Pattern: plate z 0..4, bosses z 4..14 at x -5..5 and 10..20; joined spacing 10.
    for kind in ["mirror", "featlin", "featmir"] {
        let top = if kind == "mirror" { 10. } else { 14. };
        let mk = move || -> (Document, ItemId, Edit) {
            let mut d = Document::new();
            if kind == "mirror" {
                let s = bx(&mut d, [0., 0.], [10., 10.], 0.);
                let b = d.extrude(s, 10.).unwrap();
                let r = d.mirror_with_mode(b, Plane3::Yz, 7.5, true, true).unwrap();
                (d, r, Box::new(move |d: &mut Document| d.set_mirror(r, Plane3::Yz, 5., true)))
            } else {
                let ps = bx(&mut d, [10., 0.], [40., 24.], 0.);
                let plate = d.extrude(ps, 4.).unwrap();
                let bs = bx(&mut d, [0., 0.], [10., 10.], 4.);
                let boss = d.extrude_on_body(CombineMode::Union, plate, bs, 10.).unwrap().0;
                if kind == "featlin" {
                    let r = d.pattern(boss, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }).unwrap();
                    if d.item(r).unwrap().kind.whole_body() == Some(true) { d.set_whole_body(r, false); }
                    (d, r, Box::new(move |d: &mut Document| d.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 })))
                } else {
                    let r = d.mirror_with_mode(boss, Plane3::Yz, 7.5, true, false).unwrap();
                    (d, r, Box::new(move |d: &mut Document| d.set_mirror(r, Plane3::Yz, 5., true)))
                }
            }
        };
        let z9 = top - 1.;
        let laters: Vec<Later> = vec![
            ("none", Box::new(|_d, r| Ok(r)), [15., 0.], [10., 0.], z9),
            ("cutStrip14", Box::new(move |d, r| Ok(cut(d, r, [18., 0.], [8., 14.], top - 2., 3.))), [12., 0.], [9.5, 0.], z9),
            ("cutStrip18NothingJoined", Box::new(move |d, r| Ok(cut(d, r, [20., 0.], [4., 14.], top - 2., 3.))), [14., 0.], [10., 0.], z9),
            ("drillFromOther", Box::new(move |d, r| drill(d, r, [-5., -4.5, top - 0.5], [-1., 0., 0.], 2.)), [15., DRILL_MID], [10., DRILL_MID], z9),
            ("filletPicked", Box::new(move |d, r| finish(d, r, vec![[20., 0., top]], 0.5, true)), [14.75, 0.], [9.75, 0.], z9),
            ("chamferPicked", Box::new(move |d, r| finish(d, r, vec![[20., 0., top]], 0.5, false)), [14.75, 0.], [9.75, 0.], z9),
            ("shellPicked", Box::new(move |d, r| shell(d, r, [20., 0., top - 3.], [1., 0., 0.], 1.)), [15., 0.], [10., 0.], top - 0.5),
            ("shellOther", Box::new(move |d, r| shell(d, r, [-5., 0., top - 3.], [-1., 0., 0.], 1.)), [15., 0.], [10., 0.], top - 0.5),
        ];
        for (l, f, ha, hj, z) in laters {
            *idx += 1;
            if *idx % shards != shard { continue; }
            let made = || -> Result<Made, String> {
                let (mut d, r, edit) = mk();
                let stock = f(&mut d, r)?;
                let pick = if l == "cutStrip14" { [12., 1., top] } else { [15., 1., top] };
                let h = centre_hole(&mut d, stock, pick, UP, 2., 2.)?;
                Ok(Made { d, stock, feat: h, edit, ha: [ha[0], ha[1], z], hj: [hj[0], hj[1], z], stock_j: None })
            };
            five(cx, &format!("i4_{kind}_{l}"), &made);
        }
    }
    // --- 3 x 3 grid (Pattern of a Pattern), spacing 15 -> 10 both ways, the pick on the middle copy (x 10..20, y 10..20).
    let grid = || -> (Document, ItemId, Edit) {
        let mut d = Document::new();
        let s = bx(&mut d, [0., 0.], [10., 10.], 0.);
        let b = d.extrude(s, 10.).unwrap();
        let inner = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 3 }).unwrap();
        let outer = d.pattern(inner, PatternKind::Linear { axis: Axis::Y, spacing: 15., count: 3 }).unwrap();
        (d, outer, Box::new(move |d: &mut Document| {
            d.set_pattern(inner, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 3 })
                && d.set_pattern(outer, PatternKind::Linear { axis: Axis::Y, spacing: 10., count: 3 })
        }))
    };
    let grid_laters: Vec<Later> = vec![
        ("none", Box::new(|_d, r| Ok(r)), [15., 15.], [10., 10.], 9.),
        ("cutPicked18", Box::new(|d, r| Ok(cut(d, r, [20., 15.], [4., 6.], 8., 3.))), [14., 15.], [10., 10.], 9.), // x 18..22, y 12..18
        // Entered on the left copy of the middle row (moves with it by -5 in y): the bore at y = entry y.
        ("drillFromOther", Box::new(|d, r| drill(d, r, [-5., 10.5, 9.5], [-1., 0., 0.], 2.)), [15., 15.6830127019], [10., 10.6830127019], 9.),
        ("filletPicked", Box::new(|d, r| finish(d, r, vec![[20., 15., 10.]], 0.5, true)), [14.75, 15.], [9.75, 10.], 9.),
        ("chamferPicked", Box::new(|d, r| finish(d, r, vec![[20., 15., 10.]], 0.5, false)), [14.75, 15.], [9.75, 10.], 9.),
        ("shellPicked", Box::new(|d, r| shell(d, r, [15., 15., 0.], [0., 0., -1.], 1.)), [15., 15.], [10., 10.], 9.5),
        ("shellOther", Box::new(|d, r| shell(d, r, [-5., 0., 5.], [-1., 0., 0.], 1.)), [15., 15.], [10., 10.], 9.5),
    ];
    for (l, f, ha, hj, z) in grid_laters {
        *idx += 1;
        if *idx % shards != shard { continue; }
        let made = || -> Result<Made, String> {
            let (mut d, r, edit) = grid();
            let stock = f(&mut d, r)?;
            let h = centre_hole(&mut d, stock, [14., 16., 10.], UP, 2., 2.)?;
            Ok(Made { d, stock, feat: h, edit, ha: [ha[0], ha[1], z], hj: [hj[0], hj[1], z], stock_j: None })
        };
        five(cx, &format!("i4_grid_{l}"), &made);
    }
}

/// Item 5: one step to the side.
fn item5(cx: &mut Ctx, idx: &mut usize, shard: usize, shards: usize) {
    let mut go = |cx: &mut Ctx, name: &str, f: &dyn Fn() -> Result<Made, String>| {
        *idx += 1;
        if *idx % shards != shard { return; }
        five(cx, name, f);
    };
    // A drill through three copies, the pick on the third (x 30 apart, 20 joined).
    go(cx, "i5_drill3_pick3", &|| {
        let mut d = Document::new();
        let r = linear_boxes(&mut d, 3, 15.);
        let dr = drill(&mut d, r, [-5., -4.5, 9.5], [-1., 0., 0.], 2.)?;
        let h = centre_hole(&mut d, dr, [30., 1., 10.], UP, 2., 2.)?;
        Ok(Made { d, stock: dr, feat: h, edit: set_lin(r, 3, 10.), ha: [30., DRILL_MID, 9.], hj: [20., DRILL_MID, 9.], stock_j: None })
    });
    // Three Holes on three copies, in every order; each Hole measured against the one before.
    for order in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
        for which in 0..3 {
            let name = format!("i5_three_{}{}{}_h{}", order[0] + 1, order[1] + 1, order[2] + 1, which + 1);
            go(cx, &name, &|| {
                let mut d = Document::new();
                let r = linear_boxes(&mut d, 3, 15.);
                let mut prev = r;
                let mut ids = vec![];
                for &c in &order {
                    let h = centre_hole(&mut d, prev, [15. * c as f64, 1., 10.], UP, 2., 2.)?;
                    ids.push((prev, h, c));
                    prev = h;
                }
                let (stock, feat, c) = ids[which];
                Ok(Made { d, stock, feat, edit: set_lin(r, 3, 10.), ha: [15. * c as f64, 0., 9.], hj: [10. * c as f64, 0., 9.], stock_j: None })
            });
        }
    }
    // A Hole on copy 2 repeated by a later Pattern along Y (3 mm): the pair's centre (x, 1.5).
    go(cx, "i5_hole_then_pattern", &|| {
        let mut d = Document::new();
        let r = linear_boxes(&mut d, 2, 15.);
        let h = centre_hole(&mut d, r, [15., 1., 10.], UP, 2., 2.)?;
        let p = d.pattern(h, PatternKind::Linear { axis: Axis::Y, spacing: 3., count: 2 }).ok_or("pattern of hole refused")?;
        Ok(Made { d, stock: r, feat: p, edit: set_lin(r, 2, 10.), ha: [15., 1.5, 9.], hj: [10., 1.5, 9.], stock_j: None })
    });
    // A Cut that takes the picked copy away whole when joined (x 3..16): apart the cap is x 16..20 -> 18.
    go(cx, "i5_cut_takes_copy", &|| {
        let mut d = Document::new();
        let r = linear_boxes(&mut d, 2, 15.);
        let c = cut(&mut d, r, [9.5, 0.], [13., 14.], -1., 12.);
        let h = centre_hole(&mut d, c, [18., 1., 10.], UP, 2., 2.)?;
        Ok(Made { d, stock: c, feat: h, edit: set_lin(r, 2, 10.), ha: [18., 0., 9.], hj: [f64::NAN; 3], stock_j: None })
    });
    // A Cut (slot x 9..11) that splits the picked cap in two only when joined: apart cap x 11..20 -> 15.5.
    go(cx, "i5_cut_splits_cap", &|| {
        let mut d = Document::new();
        let r = linear_boxes(&mut d, 2, 15.);
        let c = cut(&mut d, r, [10., 0.], [2., 14.], 8., 3.);
        let h = centre_hole(&mut d, c, [15.5, 1., 10.], UP, 2., 2.)?;
        Ok(Made { d, stock: c, feat: h, edit: set_lin(r, 2, 10.), ha: [15.5, 0., 9.], hj: [f64::NAN; 3], stock_j: None })
    });
    // An added body (Union, 2 mm up from z 10) covering copy 2's cap at y 4..7 over x 4..20, so the cap is
    // y -5..4 both apart (x 10..20) and joined at spacing 9 (x 4..14): centre y -0.5. With a second
    // rectangle on copy 1 alone (x -3..-1), the tool is two pieces; on copy 2 alone one floats.
    for two in [false, true] {
        let name = if two { "i5_union_two_pieces" } else { "i5_union_one_piece" };
        go(cx, name, &|| {
            let mut d = Document::new();
            let r = linear_boxes(&mut d, 2, 15.);
            let k = d.add_sketch_placed(Plane::Xy, [0., 0., 10.], [0.; 3]).unwrap();
            d.try_sketch_add(k, Outline::Rect { center: [12., 5.5], size: [16., 3.] }).unwrap();
            if two { d.try_sketch_add(k, Outline::Rect { center: [-2., 0.], size: [2., 2.] }).unwrap(); }
            let u = d.extrude_on_body(CombineMode::Union, r, k, 2.).unwrap().0;
            let h = centre_hole(&mut d, u, [15., -1., 10.], UP, 2., 2.)?;
            Ok(Made { d, stock: u, feat: h, edit: set_lin(r, 2, 9.), ha: [15., -0.5, 9.], hj: [9., -0.5, 9.], stock_j: None })
        });
    }
    // Picked apart on copy 2 after a Chamfer on its +X top edge; then joined (spacing 10); then the
    // Chamfer suppressed (undo brings it back), or taken out (released): x 9.75 -> 10.
    go(cx, "i5_suppress_later", &|| {
        let mut d = Document::new();
        let r = linear_boxes(&mut d, 2, 15.);
        let f = finish(&mut d, r, vec![[20., 0., 10.]], 0.5, false)?;
        let h = centre_hole(&mut d, f, [15., 1., 10.], UP, 2., 2.)?;
        if !d.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }) { return Err("join refused".into()); }
        Ok(Made { d, stock: f, feat: h, edit: Box::new(move |d: &mut Document| d.set_suppressed(f, true)), ha: [9.75, 0., 9.], hj: [10., 0., 9.], stock_j: None })
    });
    go(cx, "i5_release_later", &|| {
        let mut d = Document::new();
        let r = linear_boxes(&mut d, 2, 15.);
        let f = finish(&mut d, r, vec![[20., 0., 10.]], 0.5, false)?;
        let h = centre_hole(&mut d, f, [15., 1., 10.], UP, 2., 2.)?;
        if !d.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }) { return Err("join refused".into()); }
        Ok(Made { d, stock: f, feat: h, edit: Box::new(move |d: &mut Document| d.release(f)), ha: [9.75, 0., 9.], hj: [10., 0., 9.], stock_j: Some(r) })
    });
    // The Pattern's count edited to 1 (copy 2 gone) and back.
    go(cx, "i5_count_gone", &|| {
        let mut d = Document::new();
        let r = linear_boxes(&mut d, 2, 15.);
        let h = centre_hole(&mut d, r, [15., 1., 10.], UP, 2., 2.)?;
        Ok(Made { d, stock: r, feat: h, edit: set_lin(r, 1, 10.), ha: [15., 0., 9.], hj: [f64::NAN; 3], stock_j: None })
    });
    go(cx, "i5_count_back_joined", &|| {
        let mut d = Document::new();
        let r = linear_boxes(&mut d, 2, 15.);
        let h = centre_hole(&mut d, r, [15., 1., 10.], UP, 2., 2.)?;
        d.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 1 });
        Ok(Made { d, stock: r, feat: h, edit: set_lin(r, 2, 10.), ha: [f64::NAN; 3], hj: [10., 0., 9.], stock_j: None })
    });
    // The seed body turned 17 deg about Z (the copies' direction against the body), spacing 15 -> 10 (overlapping).
    go(cx, "i5_turned17", &|| {
        let mut d = Document::new();
        let s = bx(&mut d, [0., 0.], [10., 10.], 0.);
        let b = d.extrude(s, 10.).unwrap();
        d.set_rotation(b, [0., 0., 17.]);
        let r = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }).unwrap();
        let h = centre_hole(&mut d, r, [15., 1., 10.], UP, 2., 2.)?;
        Ok(Made { d, stock: r, feat: h, edit: set_lin(r, 2, 10.), ha: [15., 0., 9.], hj: [10., 0., 9.], stock_j: None })
    });
    // Scale and distance: boxes of side a, spacing 1.5a -> a, at x offset o; hole d = a/5, depth a/5.
    for (nm, a, o) in [("tenth", 1.0, 0.), ("x1000", 10000., 0.), ("far10km", 10., 1e7), ("far90km", 10., 9e7)] {
        go(cx, &format!("i5_scale_{nm}"), &|| {
            let mut d = Document::new();
            let s = bx(&mut d, [o, 0.], [a, a], 0.);
            let b = d.extrude(s, a).unwrap();
            let r = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 1.5 * a, count: 2 }).unwrap();
            let h = centre_hole(&mut d, r, [o + 1.5 * a, 0.1 * a, a], UP, a / 5., a / 5.)?;
            Ok(Made { d, stock: r, feat: h, edit: set_lin(r, 2, a), ha: [o + 1.5 * a, 0., a - a / 10.], hj: [o + a, 0., a - a / 10.], stock_j: None })
        });
        go(cx, &format!("i5_scale_{nm}_chamfer"), &|| {
            let mut d = Document::new();
            let s = bx(&mut d, [o, 0.], [a, a], 0.);
            let b = d.extrude(s, a).unwrap();
            let r = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 1.5 * a, count: 2 }).unwrap();
            let f = finish(&mut d, r, vec![[o + 2. * a, 0., a]], a / 20., false)?;
            let h = centre_hole(&mut d, f, [o + 1.5 * a, 0.1 * a, a], UP, a / 5., a / 5.)?;
            let c = a / 40.; // the cap loses a/20 at +X: its middle moves by a/40
            Ok(Made { d, stock: f, feat: h, edit: set_lin(r, 2, a), ha: [o + 1.5 * a - c, 0., a - a / 10.], hj: [o + a - c, 0., a - a / 10.], stock_j: None })
        });
    }
    // Twenty copies (spacing 12 -> 10), the pick on copy 1, 10, 20, each alone.
    for k in [1usize, 10, 20] {
        go(cx, &format!("i5_twenty_pick{k}"), &|| {
            let mut d = Document::new();
            let r = linear_boxes(&mut d, 20, 12.);
            let x = 12. * (k - 1) as f64;
            let h = centre_hole(&mut d, r, [x, 1., 10.], UP, 2., 2.)?;
            Ok(Made { d, stock: r, feat: h, edit: set_lin(r, 20, 10.), ha: [x, 0., 9.], hj: [10. * (k - 1) as f64, 0., 9.], stock_j: None })
        });
    }
}


fn cyl(d: &mut Document, c: [f64; 2], r: f64, z: f64) -> ItemId {
    let k = d.add_sketch_placed(Plane::Xy, [0., 0., z], [0.; 3]).unwrap();
    d.try_sketch_add(k, Outline::Circle { center: c, radius: r }).unwrap();
    k
}
fn more(cx: &mut Ctx, idx: &mut usize, shard: usize, shards: usize) {
    let mut go = |cx: &mut Ctx, name: &str, f: &dyn Fn() -> Result<Made, String>| {
        *idx += 1;
        if *idx % shards != shard { return; }
        five(cx, name, f);
    };
    // Item 2 (A): an Intersect after the pattern that keeps both copies (box x -3..30), the pick on copy 2's cap.
    go(cx, "c2_intersect_keeps_both", &|| {
        let mut d = Document::new();
        let r = linear_boxes(&mut d, 2, 15.);
        let k = bx(&mut d, [13.5, 0.], [33., 12.], -1.);
        let t = d.extrude(k, 12.).unwrap();
        let i = d.combine(CombineMode::Intersect, &[r, t]).ok_or("intersect refused")?;
        let h = centre_hole(&mut d, i, [15., 1., 10.], UP, 2., 2.)?;
        Ok(Made { d, stock: i, feat: h, edit: set_lin(r, 2, 10.), ha: [15., 0., 9.], hj: [10., 0., 9.], stock_j: None })
    });
    // Item 2 (B): a Shell of both copies opening copy 2's -Y side, t 1; the pick on copy 2's cap (the top wall is 1 thick).
    go(cx, "c2_shell_side_open", &|| {
        let mut d = Document::new();
        let r = linear_boxes(&mut d, 2, 15.);
        let s = shell(&mut d, r, [15., -5., 5.], [0., -1., 0.], 1.)?;
        let h = centre_hole(&mut d, s, [15., 1., 10.], UP, 2., 2.)?;
        Ok(Made { d, stock: s, feat: h, edit: set_lin(r, 2, 10.), ha: [15., 0., 9.5], hj: [10., 0., 9.5], stock_j: None })
    });
    // Item 2 (C): a Hole "up to next" is not in this probe's helpers; instead a Union whose added box
    // spans both copies' caps (x 0..20 at y 3..5, z 10..12) after the pattern, the pick on copy 2's cap.
    go(cx, "c2_union_bridge", &|| {
        let mut d = Document::new();
        let r = linear_boxes(&mut d, 2, 15.);
        let k = bx(&mut d, [10., 4.], [20., 2.], 10.);
        let u = d.extrude_on_body(CombineMode::Union, r, k, 2.)?.0;
        let h = centre_hole(&mut d, u, [15., -1., 10.], UP, 2., 2.)?;
        // copy 2's cap alone: x 10..20 (apart) less the bridge's foot y 3..5 -> y -5..3, middle -1
        Ok(Made { d, stock: u, feat: h, edit: set_lin(r, 2, 10.), ha: [15., -1., 9.], hj: [10., -1., 9.], stock_j: None })
    });

    // Already joined when picked (the accepted class): Stage 1's 4.5c, boxes turned 45 deg, spacing 10,
    // a centred Hole on copy 1's crossed +X+Y side, measured by main's HolePlacement::new; then spacing 10 -> 11.
    // Main's own centre of the trimmed side face, by my arithmetic, is (1.7929, 3.8640, 5); copy 1's whole side
    // centre is (2.8284, 2.8284, 5); the hole (d 2, depth 2) sits 1 inside along the normal.
    go(cx, "aj_turned45_side_centre", &|| {
        let mut d = Document::new();
        let s = bx(&mut d, [0., 0.], [10., 10.], 0.);
        let b = d.extrude(s, 10.).unwrap();
        d.set_rotation(b, [0., 0., 45.]);
        let r = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }).unwrap();
        let n = [std::f64::consts::FRAC_1_SQRT_2, std::f64::consts::FRAC_1_SQRT_2, 0.];
        let h = centre_hole(&mut d, r, [2.5, 4.5710678118654755, 5.], n, 2., 2.)?;
        let k = std::f64::consts::FRAC_1_SQRT_2;
        Ok(Made { d, stock: r, feat: h, edit: set_lin(r, 2, 11.), ha: [2.8284271247 - k, 2.8284271247 - k, 5.], hj: [2.8284271247 - k, 2.8284271247 - k, 5.], stock_j: None })
    });
    // Already joined: boxes spacing 8 (overlapping), a centred Hole on copy 2's top (merged with copy 1's?).
    go(cx, "aj_overlap8_top_centre", &|| {
        let mut d = Document::new();
        let r = linear_boxes(&mut d, 2, 8.);
        let h = centre_hole(&mut d, r, [10., 1., 10.], UP, 2., 2.)?;
        Ok(Made { d, stock: r, feat: h, edit: set_lin(r, 2, 9.), ha: [4., 0., 9.], hj: [4.5, 0., 9.], stock_j: None })
    });
    // Already joined: boxes spacing 8, a Cut notch first takes copy 1's +Y top corner so the tops are not one face?
    // (No: kept simple.) A centred Hole on copy 2's +X side (x 13), untouched by copy 1.
    go(cx, "aj_overlap8_side_centre", &|| {
        let mut d = Document::new();
        let r = linear_boxes(&mut d, 2, 8.);
        let h = centre_hole(&mut d, r, [13., 1., 5.], [1., 0., 0.], 2., 2.)?;
        Ok(Made { d, stock: r, feat: h, edit: set_lin(r, 2, 9.), ha: [12., 0., 5.], hj: [13., 0., 5.], stock_j: None })
    });

    // Item 5, Position: picked apart, joined at spacing 10, then the Pattern item moved 3 in y / turned 17 deg about Z.
    go(cx, "i5x_position_move", &|| {
        let mut d = Document::new();
        let r = linear_boxes(&mut d, 2, 15.);
        let h = centre_hole(&mut d, r, [15., 1., 10.], UP, 2., 2.)?;
        if !d.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }) { return Err("join refused".into()); }
        Ok(Made { d, stock: r, feat: h, edit: Box::new(move |d: &mut Document| { d.set_position(r, [0., 3., 0.]); true }), ha: [10., 0., 9.], hj: [10., 3., 9.], stock_j: None })
    });
    go(cx, "i5x_position_turn17", &|| {
        let mut d = Document::new();
        let r = linear_boxes(&mut d, 2, 15.);
        let h = centre_hole(&mut d, r, [15., 1., 10.], UP, 2., 2.)?;
        if !d.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }) { return Err("join refused".into()); }
        let (c, s) = (17f64.to_radians().cos(), 17f64.to_radians().sin());
        Ok(Made { d, stock: r, feat: h, edit: Box::new(move |d: &mut Document| { d.set_rotation(r, [0., 0., 17.]); true }), ha: [10., 0., 9.], hj: [10. * c, 10. * s, 9.], stock_j: None })
    });
    // Item 5, delete the later step: a Chamfer 0.5 on copy 2's +X top edge (picked apart), joined at 10, then the Chamfer removed.
    go(cx, "i5x_delete_later", &|| {
        let mut d = Document::new();
        let r = linear_boxes(&mut d, 2, 15.);
        let f = finish(&mut d, r, vec![[20., 0., 10.]], 0.5, false)?;
        let h = centre_hole(&mut d, f, [15., 1., 10.], UP, 2., 2.)?;
        if !d.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }) { return Err("join refused".into()); }
        Ok(Made { d, stock: f, feat: h, edit: Box::new(move |d: &mut Document| { let gone = d.remove(&[f]); !gone.is_empty() }), ha: [9.75, 0., 9.], hj: [10., 0., 9.], stock_j: Some(r) })
    });

    // Item 12, limit 1 as stage 1 built it: cylinders r 5, h 10 stacked along Z (spacing 15 -> 10, so the sides merge
    // into one face), a Radial Hole (d 2, depth 3) on the last copy, From its start 5. Hand z: apart 15(n-1)+5, joined 10(n-1)+5;
    // hand x is the bore's own centroid, the same on every copy: taken from the copies-apart build of two (the n = 2 row).
    for n in [2usize, 3, 4, 6, 8, 10, 12, 14, 15, 16, 20] {
        go(cx, &format!("l1_stacked_{n}_radial_last"), &|| {
            let mut d = Document::new();
            let s = cyl(&mut d, [0., 0.], 5., 0.);
            let c = d.extrude(s, 10.).unwrap();
            let r = d.pattern(c, PatternKind::Linear { axis: Axis::Z, spacing: 15., count: n as u32 }).unwrap();
            let m = build(&d, r)?;
            let z = 15. * (n - 1) as f64 + 5.;
            let pt: P3 = [5., 0., z];
            let fi = m.face_at(pt, [1., 0., 0.]).ok_or("no side")?;
            let mut pick = m.cylinder_hole_pick(solid_engine::MeshHit { part: solid_engine::MeshPart::Face(fi), point: pt, normal: [1., 0., 0.] }).map_err(|e| e.message)?.ok_or("no pick")?;
            pick.location.from_end = 5.;
            pick.location.upper = false;
            let h = d.hole_on_cylinder(r, pick, 2.).ok_or("radial refused")?;
            d.set_hole(h, 2., Some(3.));
            let (p, _, _) = place(&d, r, h)?;
            Ok(Made { d, stock: r, feat: h, edit: Box::new(move |d: &mut Document| d.set_pattern(r, PatternKind::Linear { axis: Axis::Z, spacing: 10., count: n as u32 })), ha: [p[0], 0., z], hj: [p[0], 0., 10. * (n - 1) as f64 + 5.], stock_j: None })
        });
    }
    // Item 12, limit 1: twenty cylinders r 5, spacing 12 -> 8 (overlapping), the pick on copy 20's top.
    go(cx, "l1_twenty_cylinders_pick20", &|| {
        let mut d = Document::new();
        let s = cyl(&mut d, [0., 0.], 5., 0.);
        let b = d.extrude(s, 10.).unwrap();
        let r = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 12., count: 20 }).unwrap();
        let h = centre_hole(&mut d, r, [228., 1., 10.], UP, 2., 2.)?;
        Ok(Made { d, stock: r, feat: h, edit: set_lin(r, 20, 8.), ha: [228., 0., 9.], hj: [152., 0., 9.], stock_j: None })
    });
    go(cx, "l1_sixteen_cylinders_pick16", &|| {
        let mut d = Document::new();
        let s = cyl(&mut d, [0., 0.], 5., 0.);
        let b = d.extrude(s, 10.).unwrap();
        let r = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 12., count: 16 }).unwrap();
        let h = centre_hole(&mut d, r, [180., 1., 10.], UP, 2., 2.)?;
        Ok(Made { d, stock: r, feat: h, edit: set_lin(r, 16, 8.), ha: [180., 0., 9.], hj: [120., 0., 9.], stock_j: None })
    });
    go(cx, "l1_three_cylinders_pick3", &|| {
        let mut d = Document::new();
        let s = cyl(&mut d, [0., 0.], 5., 0.);
        let b = d.extrude(s, 10.).unwrap();
        let r = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 12., count: 3 }).unwrap();
        let h = centre_hole(&mut d, r, [24., 1., 10.], UP, 2., 2.)?;
        Ok(Made { d, stock: r, feat: h, edit: set_lin(r, 3, 8.), ha: [24., 0., 9.], hj: [16., 0., 9.], stock_j: None })
    });
    // Item 12, limit 3: a Shell opening copy 2's top, t 1; the pick on copy 2's inner floor (z 1), depth 0.5.
    go(cx, "l3_shell_inner_floor", &|| {
        let mut d = Document::new();
        let r = linear_boxes(&mut d, 2, 15.);
        let s = shell(&mut d, r, [15., 0., 10.], UP, 1.)?;
        let h = centre_hole(&mut d, s, [15., 1., 1.], UP, 2., 0.5)?;
        Ok(Made { d, stock: s, feat: h, edit: set_lin(r, 2, 10.), ha: [15., 0., 0.75], hj: [10., 0., 0.75], stock_j: None })
    });
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let shard: usize = a[2].parse().unwrap();
    let shards: usize = a[3].parse().unwrap();
    let mut cx = Ctx { tag: a[1].clone(), out: std::fs::File::create(&a[4]).unwrap(), tmp: PathBuf::from(&a[5]), files: PathBuf::from(&a[6]) };
    std::panic::set_hook(Box::new(|_| {}));
    let mut idx = 0usize;
    more(&mut cx, &mut idx, shard, shards);
}
