use solid_engine::{rounded_within, shown_step, Mesh, MeshEngine, Outline, Plane, P3, Solid};
use solid_model::{Document, ItemId, Plane3};
use std::time::Duration;

const AS_BEFORE: &str = "The exact kernel cannot keep this Chamfer at its size along both faces, so it is built as before: set back by less than its size where its faces meet at more than a right angle, and by more where they meet at less.";
const R: f64 = 2.5;
const W0: f64 = 20.;
const D0: f64 = 10.;
const W1: f64 = 36.;
const D1: f64 = 18.;
const X1: f64 = 4.;
const H: f64 = 40.;

fn make_stock(d: &mut Document, p: f64) -> ItemId {
    let a = d.add_sketch_placed(Plane::Xz, [p, 0., 0.], [0.; 3]).unwrap();
    d.sketch_add(a, Outline::Rect { center: [0.; 2], size: [W0, D0] }).unwrap();
    let b = d.add_sketch_placed(Plane::Xz, [p + X1, H, 0.], [0.; 3]).unwrap();
    d.sketch_add(b, Outline::Rect { center: [0.; 2], size: [W1, D1] }).unwrap();
    let loft = d.loft(&[a, b]).unwrap();
    d.fillet(loft, R, vec![[p, 0., D0 / 2.]]).unwrap()
}

fn bottom_pick(p: f64) -> P3 {
    let x0 = W0 / 2.;
    let z0 = D0 / 2.;
    let bz = (D1 / 2. - z0) / H;
    let zc = z0 + bz * R - R * (1. + bz * bz).sqrt();
    [p + x0, 0., 0.5 * (zc - z0)]
}

fn link_of(m: &Mesh) -> &'static str {
    match (m.exact, m.approximation_reason()) {
        (true, _) => "Exact",
        (false, Some(AS_BEFORE)) => "Link3_AsBefore",
        (false, _) if !m.finish_runs.is_empty() => "Link2_AtSize",
        (false, _) => "Link4_Plain",
    }
}

fn build_case(size: Option<f64>, placement: &str, p: f64) -> Solid {
    match placement {
        "home" | "out_1e6" | "out_1e7" => {
            let mut d = Document::new();
            let st = make_stock(&mut d, p);
            let id = match size {
                Some(s) => d.chamfer(st, s, vec![bottom_pick(p)]).unwrap(),
                None => st,
            };
            Document::from_json(&d.to_json()).unwrap().tagged_solid_of(id).unwrap()
        }
        "back_place_1e6" | "back_place_1e7" => {
            // Built at p, brought back to origin by Solid::Placed(-p)
            let mut d = Document::new();
            let st = make_stock(&mut d, p);
            let id = match size {
                Some(s) => d.chamfer(st, s, vec![bottom_pick(p)]).unwrap(),
                None => st,
            };
            let s = Document::from_json(&d.to_json()).unwrap().tagged_solid_of(id).unwrap();
            Solid::Placed { solid: Box::new(s), position: [-p, 0., 0.], rotation: [0.; 3] }
        }
        "back_mirror_1e6" | "back_mirror_1e7" => {
            // Built at p, mirrored back to origin in plane X = p / 2
            let mut d = Document::new();
            let st = make_stock(&mut d, p);
            let id = match size {
                Some(s) => d.chamfer(st, s, vec![bottom_pick(p)]).unwrap(),
                None => st,
            };
            let mir = d.mirror_with_mode(id, Plane3::Yz, p / 2., false, true).unwrap();
            Document::from_json(&d.to_json()).unwrap().tagged_solid_of(mir).unwrap()
        }
        "outback_place_1e7" => {
            // Built at home, sent out by Placed(+p) and brought back by Placed(-p)
            let mut d = Document::new();
            let st = make_stock(&mut d, 0.);
            let id = match size {
                Some(s) => d.chamfer(st, s, vec![bottom_pick(0.)]).unwrap(),
                None => st,
            };
            let s = Document::from_json(&d.to_json()).unwrap().tagged_solid_of(id).unwrap();
            let out = Solid::Placed { solid: Box::new(s), position: [p, 0., 0.], rotation: [0.; 3] };
            Solid::Placed { solid: Box::new(out), position: [-p, 0., 0.], rotation: [0.; 3] }
        }
        "outback_mirror_1e7" => {
            // Built at home, mirrored out to p and mirrored back in plane X = p / 2
            let mut d = Document::new();
            let st = make_stock(&mut d, 0.);
            let id = match size {
                Some(s) => d.chamfer(st, s, vec![bottom_pick(0.)]).unwrap(),
                None => st,
            };
            let out = d.mirror_with_mode(id, Plane3::Yz, p / 2., false, true).unwrap();
            let back = d.mirror_with_mode(out, Plane3::Yz, p / 2., false, true).unwrap();
            Document::from_json(&d.to_json()).unwrap().tagged_solid_of(back).unwrap()
        }
        _ => panic!("unknown placement {placement}"),
    }
}

fn main() {
    let budget = Duration::from_secs(120);
    println!("body\tplacement\tp\texact\tlink\traw_v\terr_v\twritten_v\tstep_v\traw_a\terr_a\twritten_a\tstep_a\tcx\tcy\tcz\terr_c\tstep_c");
    let bodies: [(&str, Option<f64>); 4] = [
        ("Stock", None),
        ("Link2_1.6", Some(1.6)),
        ("Link3_2.45", Some(2.45)),
        ("Plain_2.6", Some(2.6)),
    ];
    let placements: [(&str, f64); 9] = [
        ("home", 0.),
        ("out_1e6", 1e6),
        ("out_1e7", 1e7),
        ("back_place_1e6", 1e6),
        ("back_mirror_1e6", 1e6),
        ("back_place_1e7", 1e7),
        ("back_mirror_1e7", 1e7),
        ("outback_place_1e7", 1e7),
        ("outback_mirror_1e7", 1e7),
    ];
    for (bname, size) in bodies {
        for (pname, p) in placements {
            let solid = build_case(size, pname, p);
            let m = MeshEngine::new().build_within(&solid, budget)
                .unwrap_or_else(|e| panic!("{bname} {pname}: {}", e.message));
            let v = m.shown_volume(0.);
            let a = m.shown_area(0.);
            let (c, ce) = m.shown_centre(0.);
            println!(
                "{bname}\t{pname}\t{p:.0}\t{}\t{}\t{:.17e}\t{:.17e}\t{:.17e}\t{:.17e}\t{:.17e}\t{:.17e}\t{:.17e}\t{:.17e}\t{:.17e}\t{:.17e}\t{:.17e}\t{:.17e}\t{:.17e}",
                m.exact,
                link_of(&m),
                v.value, v.error, rounded_within(v.value, v.error), shown_step(v.error),
                a.value, a.error, rounded_within(a.value, a.error), shown_step(a.error),
                c[0], c[1], c[2], ce, shown_step(ce),
            );
        }
    }
}
