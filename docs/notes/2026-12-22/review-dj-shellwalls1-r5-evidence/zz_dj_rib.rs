use solid_engine::{rounded_within, shown_step, MeshEngine, Outline, Plane, Plane3, Segment};
use solid_model::Document;
use std::time::Duration;

#[test]
fn check_rib_on_main() {
    let p = 1e10_f64;
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xy);
    d.set_position(s, [p, 0., 0.]);
    d.try_sketch_add(s, Outline::Path {
        start: [0., 0.],
        segments: vec![
            Segment::Line { to: [60., 0.] },
            Segment::Line { to: [60., 10.] },
            Segment::Line { to: [10., 10.] },
            Segment::Line { to: [10., 60.] },
            Segment::Line { to: [0., 60.] },
            Segment::Line { to: [0., 0.] },
        ],
    }).unwrap();
    let bracket = d.extrude(s, 40.).unwrap();
    let rs = d.add_sketch(Plane::Xy);
    d.set_position(rs, [p, 0., 20.]);
    d.sketch_add_path(rs, [10., 50.], &[Segment::Line { to: [50., 10.] }], &[]);
    let (kind, _) = d.rib_candidate_for_selection(&[rs, bracket], 15.).expect("rib candidate");
    let rib = d.commit_built_section(d.revision(), &kind).expect("commit rib");
    let back = d.mirror(rib, Plane3::Yz, p / 2., false).unwrap();
    let json = d.to_json();
    std::fs::write(
        "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dj/out/rib_mirrorback_1e10.solid.unchecked",
        &json,
    ).unwrap();
    let saved = Document::from_json(&json).unwrap();
    let solid = saved.tagged_solid_of(back).unwrap();
    let miss = saved.sketch_miss(back);
    for (en, eng) in [("new", MeshEngine::new as fn() -> MeshEngine), ("mesh", MeshEngine::mesh_only)] {
        let m = eng().build_within(&solid, Duration::from_secs(120)).unwrap();
        let v = m.shown_volume(miss);
        let a = m.shown_area(miss);
        let (c, ce) = m.shown_centre(miss);
        println!(
            "MAIN RIB_MIRRORBACK p=1e10 [{en}] exact={} Vw={} (raw={:.6} Ve={:.4e} Vs={}) Aw={} (raw={:.6} Ae={:.4e} As={}) C=({:.4},{:.4},{:.4}) Cs={}",
            m.exact, rounded_within(v.value, v.error), v.value, v.error, shown_step(v.error),
            rounded_within(a.value, a.error), a.value, a.error, shown_step(a.error),
            rounded_within(c[0], ce), rounded_within(c[1], ce), rounded_within(c[2], ce), shown_step(ce)
        );
    }
}
