// Generates the 3 .solid documents for Item 8 (In the window).
use solid_engine::{Constraint, FacePick, Outline, Plane, Segment, P2};
use solid_model::Document;

fn rot(p: P2, deg: f64) -> P2 {
    let (s, c) = deg.to_radians().sin_cos();
    [p[0] * c - p[1] * s, p[0] * s + p[1] * c]
}

fn rect_pts(w: f64, h: f64, deg: f64) -> Vec<P2> {
    [[-w / 2., -h / 2.], [w / 2., -h / 2.], [w / 2., h / 2.], [-w / 2., h / 2.]]
        .iter()
        .map(|&p| rot(p, deg))
        .collect()
}

fn l_pts(w: f64, h: f64, nw: f64, nh: f64) -> Vec<P2> {
    vec![
        [-w / 2., -h / 2.],
        [w / 2., -h / 2.],
        [w / 2., h / 2. - nh],
        [w / 2. - nw, h / 2. - nh],
        [w / 2. - nw, h / 2.],
        [-w / 2., h / 2.],
    ]
}

fn path_outline(pts: &[P2]) -> Outline {
    Outline::Path {
        start: pts[0],
        segments: pts[1..].iter().map(|&to| Segment::Line { to }).collect(),
    }
}

#[test]
fn df_item8_gen_docs() {
    let dir = std::env::var("DF_DOC_DIR").expect("DF_DOC_DIR");
    std::fs::create_dir_all(&dir).unwrap();

    // 1. Square turned 20 deg: 30x30 at z=0 to 30x30 turned 20 deg at z=25.
    {
        let mut doc = Document::new();
        let s1 = doc.add_sketch_placed(Plane::Xy, [0., 0., 0.], [0.; 3]).unwrap();
        doc.try_sketch_add(s1, path_outline(&rect_pts(30., 30., 0.))).unwrap();
        let s2 = doc.add_sketch_placed(Plane::Xy, [0., 0., 25.], [0.; 3]).unwrap();
        doc.try_sketch_add(s2, path_outline(&rect_pts(30., 30., 20.))).unwrap();
        let _loft = doc.loft(&[s1, s2]).unwrap();
        std::fs::write(format!("{dir}/doc1_sq20.solid"), doc.to_json()).unwrap();
    }

    // 2. Loft 40x20 to 30x20 over 25 mm, top moved 10 mm along long side (+X), 1 mm Shell top open.
    // Put a width dimension (40 mm) on Sketch 1's bottom edge so we can also edit Sketch 1's size cleanly!
    {
        let mut doc = Document::new();
        let s1 = doc.add_sketch_placed(Plane::Xy, [0., 0., 0.], [0.; 3]).unwrap();
        doc.try_sketch_add(s1, Outline::Rect { center: [0., 0.], size: [40., 20.] }).unwrap();
        // Sketch 1 has 4 lines (1,2,3,4) with horizontal/vertical relations from Rect.
        // Constrain Length(1, 40.0) and Length(2, 20.0) so editing Length 1 in the window
        // cleanly changes the 40x20 rectangle to 50x20.
        doc.sketch_constrain(s1, Constraint::Length(1, 40.0)).unwrap();
        doc.sketch_constrain(s1, Constraint::Length(2, 20.0)).unwrap();
        let s2 = doc.add_sketch_placed(Plane::Xy, [10., 0., 25.], [0.; 3]).unwrap();
        doc.try_sketch_add(s2, Outline::Rect { center: [0., 0.], size: [30., 20.] }).unwrap();
        let loft = doc.loft(&[s1, s2]).unwrap();
        let _shell = doc.shell(loft, 1.0, Some(FacePick { point: [10., 0., 25.], normal: [0., 0., 1.] })).unwrap();
        std::fs::write(format!("{dir}/doc2_lean_shell.solid"), doc.to_json()).unwrap();
    }

    // 3. L of 40x30 less 15x12 lofted 25 mm to 30x24 less 10x10, at 10x size, 0.05 mm wall, top open.
    {
        let mut doc = Document::new();
        let s1 = doc.add_sketch_placed(Plane::Xy, [0., 0., 0.], [0.; 3]).unwrap();
        doc.try_sketch_add(s1, path_outline(&l_pts(400., 300., 150., 120.))).unwrap();
        let s2 = doc.add_sketch_placed(Plane::Xy, [0., 0., 250.], [0.; 3]).unwrap();
        doc.try_sketch_add(s2, path_outline(&l_pts(300., 240., 100., 100.))).unwrap();
        let loft = doc.loft(&[s1, s2]).unwrap();
        let _shell = doc.shell(loft, 0.05, Some(FacePick { point: [-75., -60., 250.], normal: [0., 0., 1.] })).unwrap();
        std::fs::write(format!("{dir}/doc3_l10_shell.solid"), doc.to_json()).unwrap();
    }
}
