//! Review DW Round 2: Items 5 (join), 6 (lost copy), and 8 (50 ordinary + 237 tracked).
use solid_engine::{FacePick, Mesh, MeshEngine, Outline, P3, Plane, Plane3, Segment, Solid, shown_step};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternKind, Shape, ShapeKind};
use std::f64::consts::{PI, SQRT_2};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

fn built(solid: &Solid) -> Result<Arc<Mesh>, solid_engine::BuildError> {
    MeshEngine::new().build_within(solid, Duration::from_secs(120))
}

fn tag() -> String {
    std::env::var("DW_TAG").unwrap_or_else(|_| "r2-trial".into())
}

fn tables_dir() -> String {
    "/private/tmp/claude-501/s/283008210176/scratchpad/codex/chamferweld3".into()
}

fn chamfer_at(d: &mut Document, target: ItemId, size: f64, p: P3) -> ItemId {
    let m = built(&d.tagged_solid_of(target).unwrap()).unwrap();
    let ix = m.edge_at(p).expect("edge_at");
    let ch = d.chamfer(target, size, vec![p]).unwrap();
    d.set_pick_names(ch, vec![m.edge_name_at(ix as usize, p)]);
    ch
}

#[test]
fn item8_ordinary_50_and_tracked() {
    // Part A: 50 ordinary Chamfers far from any contact, INCLUDING ordinary Chamfers followed by
    // separated Pattern/Union and touching Union/Mirror (with and without curved intersections!)
    let ord_path = format!("{}/{}-item8-ordinary.tsv", tables_dir(), tag());
    let mut fo = std::fs::File::create(&ord_path).unwrap();
    writeln!(
        fo,
        "case\troute\tv_raw\tv_err\tv_step\ta_raw\ta_err\ta_step\tcx\tcy\tcz\tc_err\tc_step\treason"
    )
    .unwrap();

    let mut write_row = |name: &str, d: &Document, id: ItemId| {
        match built(&d.tagged_solid_of(id).unwrap()) {
            Ok(m) => {
                let route = if m.exact { "exact" } else { "about" };
                let v = m.shown_volume(0.0);
                let a = m.shown_area(0.0);
                let (c, dc) = m.shown_centre(0.0);
                let reason = m.approximation_reason().unwrap_or("-");
                writeln!(
                    fo,
                    "{name}\t{route}\t{:.15}\t{:.15e}\t{}\t{:.15}\t{:.15e}\t{}\t{:.15}\t{:.15}\t{:.15}\t{:.15e}\t{}\t{reason}",
                    v.value, v.error, shown_step(v.error),
                    a.value, a.error, shown_step(a.error),
                    c[0], c[1], c[2], dc, shown_step(dc)
                )
                .unwrap();
            }
            Err(e) => {
                writeln!(fo, "{name}\trefused\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-\t-\t{}", e.message.replace('\t', " ")).unwrap();
            }
        }
    };

    // 1. Boxes (8)
    for (i, &(w, h, dep, s)) in [
        (20., 16., 12., 1.0),
        (30., 20., 10., 2.5),
        (50., 50., 50., 4.0),
        (100., 40., 25., 3.0),
        (8., 8., 8., 0.5),
        (200., 80., 60., 5.0),
        (15., 25., 25., 1.25),
        (42., 18., 16., 0.8),
    ]
    .iter()
    .enumerate()
    {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: w, height: h, depth: dep });
        d.set_position(b, [0.0, 0.0, 0.0]);
        let ch = chamfer_at(&mut d, b, s, [0.0, h / 2.0, dep / 2.0]);
        write_row(&format!("box_{i}"), &d, ch);
    }

    // 2. Cylinders' rims (8)
    for (i, &(r, h, s)) in [
        (10., 20., 1.0),
        (15., 30., 2.0),
        (6., 12., 0.5),
        (25., 40., 3.0),
        (12., 18., 1.5),
        (8., 24., 0.8),
        (20., 35., 2.5),
        (5., 10., 0.4),
    ]
    .iter()
    .enumerate()
    {
        let mut d = Document::new();
        let c = d.add(ShapeKind::Cylinder);
        d.set_shape(c, Shape::Cylinder { radius: r, height: h });
        d.set_position(c, [0.0, 0.0, 0.0]);
        let ch = chamfer_at(&mut d, c, s, [r, h / 2.0, 0.0]);
        write_row(&format!("cyl_{i}"), &d, ch);
    }

    // 3. Lofts (6)
    for (i, &(dx, dy, s)) in [
        (0., 0., 1.0),
        (2., 0., 1.2),
        (0., 2., 0.8),
        (1.5, 1.5, 1.5),
        (-1., 1., 1.0),
        (3., 0.5, 0.6),
    ]
    .iter()
    .enumerate()
    {
        let mut d = Document::new();
        let s0 = d.add_sketch(Plane::Xy);
        d.sketch_add(s0, Outline::Rect { center: [10., 7.], size: [20., 14.] }).unwrap();
        let s1 = d.add_sketch(Plane::Xy);
        d.set_position(s1, [dx, dy, 18.]);
        d.sketch_add(s1, Outline::Rect { center: [10., 7.], size: [16., 10.] }).unwrap();
        let lf = d.loft(&[s0, s1]).unwrap();
        let ch = chamfer_at(&mut d, lf, s, [10.0, 0.0, 0.0]);
        write_row(&format!("loft_{i}"), &d, ch);
    }

    // 4. After Shell (6)
    for (i, &(w, h, dep, wall, s)) in [
        (30., 20., 20., 2.0, 0.8),
        (40., 24., 24., 3.0, 1.0),
        (25., 16., 18., 2.5, 0.6),
        (50., 30., 20., 4.0, 1.5),
        (36., 18., 22., 2.0, 0.5),
        (28., 22., 28., 3.0, 1.2),
    ]
    .iter()
    .enumerate()
    {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: w, height: h, depth: dep });
        d.set_position(b, [0.0, 0.0, 0.0]);
        let sh = d
            .shell(
                b,
                wall,
                Some(FacePick {
                    point: [0.0, h / 2.0, 0.0],
                    normal: [0.0, 1.0, 0.0],
                }),
            )
            .unwrap();
        let ch = chamfer_at(&mut d, sh, s, [0.0, -h / 2.0, dep / 2.0]);
        write_row(&format!("after_shell_{i}"), &d, ch);
    }

    // 5. Ordinary Chamfer FOLLOWED BY separated Pattern / Union / Mirror (10)
    //    (Specifically probes Suspect 1: chamfered=true, distance=0 into separated_union / joined!)
    for (i, &(s, sp)) in [(1.0, 30.0), (1.5, 40.0), (2.0, 200.0), (0.8, 2000.0)].iter().enumerate() {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: 16., height: 12., depth: 14. });
        d.set_position(b, [0.0, 0.0, 0.0]);
        let ch = chamfer_at(&mut d, b, s, [0.0, 6.0, 7.0]);
        let pat = d.pattern(ch, PatternKind::Linear { axis: Axis::X, spacing: sp, count: 2 }).unwrap();
        d.set_whole_body(pat, true);
        write_row(&format!("ord_ch_then_pat_{i}"), &d, pat);
    }
    // Ordinary chamfered cylinder FOLLOWED BY separated Pattern (curved ordinary!)
    for (i, &(r, s, sp)) in [(10., 1.0, 30.0), (12., 1.5, 50.0)].iter().enumerate() {
        let mut d = Document::new();
        let c = d.add(ShapeKind::Cylinder);
        d.set_shape(c, Shape::Cylinder { radius: r, height: 20.0 });
        d.set_position(c, [0.0, 0.0, 0.0]);
        let ch = chamfer_at(&mut d, c, s, [r, 10.0, 0.0]);
        let pat = d.pattern(ch, PatternKind::Linear { axis: Axis::X, spacing: sp, count: 2 }).unwrap();
        d.set_whole_body(pat, true);
        write_row(&format!("ord_cyl_ch_then_pat_{i}"), &d, pat);
    }
    // Ordinary chamfered box + crossing-cylinder hole FOLLOWED BY touching Union and touching Mirror (4)
    // (Specifically probes whether joined() picks up pre-existing curved BSpline trim gap as a false weld!)
    for (i, &(touch_mirror, with_cyl)) in [(false, false), (true, false), (false, true), (true, true)].iter().enumerate() {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: 20., height: 14., depth: 16. });
        d.set_position(b, [0.0, 0.0, 0.0]);
        let base = if with_cyl {
            let c1 = d.add(ShapeKind::Cylinder);
            d.set_shape(c1, Shape::Cylinder { radius: 2.5, height: 20.0 });
            d.set_position(c1, [0.0, 0.0, 0.0]);
            let c2 = d.add(ShapeKind::Cylinder);
            d.set_shape(c2, Shape::Cylinder { radius: 2.0, height: 20.0 });
            d.set_rotation(c2, [0.0, 0.0, 90.0]);
            d.set_position(c2, [0.0, 0.0, 0.0]);
            let u = d.combine(CombineMode::Union, &[c1, c2]).unwrap();
            d.combine(CombineMode::Cut, &[b, u]).unwrap()
        } else {
            b
        };
        let ch = chamfer_at(&mut d, base, 1.0, [0.0, -7.0, -8.0]);
        let root = if touch_mirror {
            d.mirror_with_mode(ch, Plane3::Yz, -10.0, true, true).unwrap()
        } else {
            let other = d.duplicate(&[ch])[0];
            d.set_position(other, [20.0, 0.0, 0.0]);
            d.combine(CombineMode::Union, &[ch, other]).unwrap()
        };
        write_row(&format!("ord_touch_join_{i}"), &d, root);
    }

    // 6. Two-edge (6) and tangent chains (6) = 12 more => total 50 ordinary Chamfers!
    for (i, &(s, p1, p2)) in [
        (1.0, [0., 6., 7.], [0., -6., 7.]),
        (1.5, [0., 6., 7.], [8., 6., 0.]),
        (2.0, [0., 6., 7.], [0., 6., -7.]),
        (1.2, [8., 0., 7.], [-8., 0., 7.]),
        (0.75, [0., 6., 7.], [0., 6., -7.]),
        (1.75, [8., 0., 7.], [0., -6., 7.]),
    ]
    .iter()
    .enumerate()
    {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: 16., height: 12., depth: 14. });
        d.set_position(b, [0.0, 0.0, 0.0]);
        let m = built(&d.tagged_solid_of(b).unwrap()).unwrap();
        let ix1 = m.edge_at(p1).unwrap();
        let ix2 = m.edge_at(p2).unwrap();
        let ch = d.chamfer(b, s, vec![p1, p2]).unwrap();
        d.set_pick_names(ch, vec![m.edge_name_at(ix1 as usize, p1), m.edge_name_at(ix2 as usize, p2)]);
        write_row(&format!("two_edges_{i}"), &d, ch);
    }
    for (i, &(r, l, s)) in [
        (4., 20., 0.8),
        (6., 30., 1.5),
        (5., 18., 1.0),
        (8., 24., 2.0),
        (3., 15., 0.6),
        (7., 28., 1.2),
    ]
    .iter()
    .enumerate()
    {
        let mut d = Document::new();
        let sk = d.add_sketch(Plane::Xy);
        d.sketch_add(
            sk,
            Outline::Path {
                start: [0.0, 0.0],
                segments: vec![
                    Segment::Line { to: [l, 0.0] },
                    Segment::Arc { through: [l + r, r], to: [l, 2.0 * r] },
                    Segment::Line { to: [0.0, 2.0 * r] },
                    Segment::Arc { through: [-r, r], to: [0.0, 0.0] },
                ],
            },
        )
        .unwrap();
        let ex = d.extrude(sk, 16.0).unwrap();
        let ch = chamfer_at(&mut d, ex, s, [l / 2.0, 0.0, 0.0]);
        write_row(&format!("chain_{i}"), &d, ch);
    }

    eprintln!("[item8_ordinary] tag={} count=50", tag());

}
#[test]
fn tracked() {
 let root=PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
 let mut map=std::collections::BTreeMap::new();
 let mut index=std::fs::File::create(format!("{}/{}.index",tables_dir(),tag())).unwrap();
 let mut cases=vec![];
 for rel in include_str!("/private/tmp/claude-501/s/283008210176/scratchpad/codex/chamferweld3/paths").lines(){
 let doc=Document::open(&root.join(rel)).unwrap();
 let mut n=0;
 for it in doc.roots().into_iter().filter(|it|it.is_body()) {
 let s=doc.tagged_solid_of(it.id).unwrap();
 let pos=*map.entry(format!("{s:?}")).or_insert_with(||{cases.push(s);cases.len()-1});
 writeln!(index,"{rel}\t{}\t{pos}",it.id).unwrap(); n+=1;
 }
 if n==0{writeln!(index,"{rel}\t-\t-").unwrap();}
 }
 eprintln!("recipes {}",cases.len());
 let mut marked=std::fs::File::create(format!("{}/{}.marked",tables_dir(),tag())).unwrap();
 for (i,s) in cases.iter().enumerate(){
   if format!("{s:?}").contains("Chamfer"){ writeln!(marked,"{i}").unwrap(); }
 }
 let next=std::sync::atomic::AtomicUsize::new(0);
 let table=std::sync::Mutex::new(std::fs::File::create(format!("{}/{}.data",tables_dir(),tag())).unwrap());
 std::thread::scope(|scope| {
 for _ in 0..4{
 scope.spawn(||{
 for _ in 0..cases.len(){
 let i=next.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
 let Some(s)=cases.get(i) else{break};
 if !format!("{s:?}").contains("Chamfer"){continue;}
 for route in ["final","mesh"]{
 let mut engine=if route=="mesh"{MeshEngine::mesh_only()}else{MeshEngine::new()};
 let line=match engine.build_within(s,Duration::from_secs(120)){
 Ok(m)=>{let v=m.shown_volume(0.);let a=m.shown_area(0.);let(c,e)=m.shown_centre(0.);
 format!("{}\t{:?}\t{:?}",if m.exact{"exact"}else{"about"},[v.value,v.error,a.value,a.error,c[0],c[1],c[2],e].map(f64::to_bits),m.approximation_reason())},
 Err(e)=>format!("error\t{:?}",e.message)};
 writeln!(table.lock().unwrap(),"{i}\t{route}\t{line}").unwrap();
 }
 }
 });
 }
 });
}
