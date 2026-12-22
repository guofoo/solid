use solid_engine::{Outline, Plane, P3};
use solid_model::{Document, Plane3, Shape, ShapeKind};
use std::path::Path;

const R: f64 = 2.5;
const W0: f64 = 20.;
const D0: f64 = 10.;
const W1: f64 = 36.;
const D1: f64 = 18.;
const X1: f64 = 4.;
const H: f64 = 40.;

fn bottom_pick(p: f64) -> P3 {
    let x0 = W0 / 2.;
    let z0 = D0 / 2.;
    let bz = (D1 / 2. - z0) / H;
    let zc = z0 + bz * R - R * (1. + bz * bz).sqrt();
    [p + x0, 0., 0.5 * (zc - z0)]
}

fn main() {
    let dir = Path::new("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dm/parts");
    std::fs::create_dir_all(dir).unwrap();

    // 1. Ordinary part (up to 1 m, at the origin): 240.5 x 160.25 x 80.75 mm Box
    {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: 240.5, height: 160.25, depth: 80.75 });
        d.set_position(b, [0., 0., 0.]);
        d.save(&dir.join("ordinary.solid")).unwrap();
    }

    // 2. Plate of 20 m or more: 28000.4 x 0.5 x 24000.6 mm Box at origin
    //    Volume = 336,013,200.12 mm3; Area = 1,344,104,801.48 mm2; reach = 14000.2 mm
    //    before step = 0.001 (writes 336013200.12); trial step = 0.1 (4*eps*reach*area = 0.01671, writes 336013200.1)
    {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: 28000.4, height: 0.5, depth: 24000.6 });
        d.set_position(b, [0., 0., 0.]);
        d.save(&dir.join("plate28m.solid")).unwrap();
    }

    // 3. Chamfered part built by Link 2, 1e7 mm out and brought back (DM_LOFT + Fillet 2.5 + Chamfer 1.6 at 1e7, Mirrored back in X = 5e6)
    {
        let p = 1e7_f64;
        let mut d = Document::new();
        let a = d.add_sketch_placed(Plane::Xz, [p, 0., 0.], [0.; 3]).unwrap();
        d.sketch_add(a, Outline::Rect { center: [0.; 2], size: [W0, D0] }).unwrap();
        let b = d.add_sketch_placed(Plane::Xz, [p + X1, H, 0.], [0.; 3]).unwrap();
        d.sketch_add(b, Outline::Rect { center: [0.; 2], size: [W1, D1] }).unwrap();
        let loft = d.loft(&[a, b]).unwrap();
        let fil = d.fillet(loft, R, vec![[p, 0., D0 / 2.]]).unwrap();
        let ch = d.chamfer(fil, 1.6, vec![bottom_pick(p)]).unwrap();
        let _mir = d.mirror_with_mode(ch, Plane3::Yz, p / 2., false, true).unwrap();
        d.save(&dir.join("chamfer_link2_1e7_back.solid")).unwrap();
    }

    println!("Saved 3 window parts to {}", dir.display());
}
