//! What the platform of 2026-12-10 can ask for and the kernel here cannot make is refused in
//! words that name what was asked: never something else in its place, never a panic (decision
//! N-187). A round fillet without a tension, the platform's default, builds as it always did.
use makepad_csg_brep_model::engine::Engine;
use makepad_csg_brep_model::names;
use makepad_csg_cad::{Seg, Shape, Sketch};
use makepad_csg_graph::edges::{EdgeFilter, EdgeName, EdgeSel, Face, FaceName, Role, VertexSel};
use makepad_csg_graph::{BrepEngine, BrepOp, BrepStep, FilletMode, Key, LoftFrame, LoftSection, Plane};

fn key(name: &str) -> Key {
    let mut k = [0; 32];
    k[..name.len()].copy_from_slice(name.as_bytes());
    k
}

/// A 10 mm cube and one step on it.
fn on_cube(op: BrepOp) -> Vec<BrepStep> {
    vec![
        BrepStep { key: key("cube"), op: BrepOp::Box { size: [10.0; 3] }, inputs: Vec::new() },
        BrepStep { key: key("step"), op, inputs: vec![key("cube")] },
    ]
}

/// The words a recipe is refused in; it must not build.
fn refused(steps: Vec<BrepStep>) -> String {
    match Engine::default().measure(steps) {
        Ok(m) => panic!("built a body of volume {} where a refusal was due", m.volume),
        Err(f) => f.message,
    }
}

/// The cube's four edges along Y: they share no vertex, so a fillet of radius r on them takes
/// 4 * (1 - pi/4) * r^2 * 10 off the cube's 1000.
fn upright() -> EdgeSel {
    EdgeSel { any: vec![EdgeFilter { dir: Some([0.0, 1.0, 0.0]), ..EdgeFilter::default() }], ..EdgeSel::default() }
}

/// A selection that picks nothing on the cube: a refusal that comes before the edges are
/// selected says its own words, not "no edge matches".
fn nothing() -> EdgeSel {
    EdgeSel { any: vec![EdgeFilter { y: Some((100.0, 101.0)), ..EdgeFilter::default() }], ..EdgeSel::default() }
}

#[test]
fn a_round_fillet_without_a_tension_builds_as_before() {
    let m = Engine::default()
        .measure(on_cube(BrepOp::Fillet { radius: 1.0, edges: upright(), mode: FilletMode::Round, tension: None }))
        .expect("the round fillet builds");
    let hand = 1000.0 - 4.0 * (1.0 - std::f64::consts::FRAC_PI_4) * 10.0;
    // The kernel's rational arcs measure to a few parts in a billion.
    assert!((m.volume - hand).abs() < 1e-8 * hand, "volume {} against {hand} by hand", m.volume);
}

#[test]
fn a_fillet_of_another_mode_is_refused_in_words_before_its_edges_are_picked() {
    for (mode, name) in [(FilletMode::Chordal, "chordal"), (FilletMode::G2, "g2"), (FilletMode::G3, "g3")] {
        for edges in [upright(), nothing()] {
            let said = refused(on_cube(BrepOp::Fillet { radius: 1.0, edges, mode, tension: None }));
            assert!(said.contains(&format!("fillet mode {name}: only round fillets are made")), "{said}");
            assert!(!said.contains("no edge matches"), "{said}");
        }
    }
    let said = refused(on_cube(BrepOp::Fillet { radius: 1.0, edges: upright(), mode: FilletMode::G2, tension: Some(0.5) }));
    assert!(said.contains("fillet mode g2, tension 0.5: only round fillets are made"), "{said}");
}

#[test]
fn a_round_fillet_with_a_tension_is_refused_in_words() {
    for edges in [upright(), nothing()] {
        let said = refused(on_cube(BrepOp::Fillet { radius: 1.0, edges, mode: FilletMode::Round, tension: Some(0.7) }));
        assert!(said.contains("fillet tension 0.7: only round fillets are made, with no tension"), "{said}");
    }
}

#[test]
fn a_vertex_bevel_is_refused_in_words() {
    for (round, how) in [(false, "flat"), (true, "round")] {
        let vertices = VertexSel { named: Vec::new(), near: vec![[5.0, 5.0, 5.0]] };
        let said = refused(on_cube(BrepOp::BevelVertex { size: 1.5, round, vertices }));
        assert!(
            said.contains(&format!("{how} vertex bevel of 1.5 mm on 0 named and 1 picked corner(s): corner vertices are not bevelled on an exact part")),
            "{said}"
        );
    }
}

#[test]
fn a_seam_selection_is_refused_in_words() {
    let seam = EdgeSel { any: vec![upright().any[0].clone(), EdgeFilter { seam: true, ..EdgeFilter::default() }], ..EdgeSel::default() };
    let said = refused(on_cube(BrepOp::Fillet { radius: 1.0, edges: seam.clone(), mode: FilletMode::Round, tension: None }));
    assert!(said.contains("edge filter 1 picks the seams between a boolean's operands: seam edges are not picked on an exact part"), "{said}");
    let said = refused(on_cube(BrepOp::Chamfer { size: 1.0, edges: seam }));
    assert!(said.contains("edge filter 1 picks the seams between a boolean's operands"), "{said}");
}

#[test]
fn a_cubic_segment_in_a_profile_is_refused_in_words() {
    let extrude = |segs: Vec<Seg>| {
        let sketch = Sketch::new(vec![Shape::Path { start: [0.0, 0.0], segs }]);
        vec![BrepStep { key: key("prism"), op: BrepOp::Extrude { sketch, plane: Plane::Xy, height: 5.0, both: false }, inputs: Vec::new() }]
    };
    let cubic = Seg::Cubic { c1: [10.0, 2.0], c2: [10.0, 8.0], to: [0.0, 10.0] };
    let said = refused(extrude(vec![Seg::Line([10.0, 0.0]), cubic.clone()]));
    assert!(said.contains("segment 1: a cubic Bezier segment (to (0.000, 10.000)) is not made on an exact part"), "{said}");
    // After a corner that waits for the segment after it, the cubic is still what is named.
    let said = refused(extrude(vec![Seg::Line([10.0, 0.0]), Seg::Fillet(1.0), cubic]));
    assert!(said.contains("segment 2: a cubic Bezier segment (to (0.000, 10.000)) is not made on an exact part"), "{said}");
}

#[test]
fn a_loft_section_on_a_frame_of_its_own_is_refused_in_words() {
    let square = Sketch::new(vec![Shape::Polygon { points: vec![[-5.0, -5.0], [5.0, -5.0], [5.0, 5.0], [-5.0, 5.0]], fillet: 0.0 }]);
    let tilted = LoftFrame { origin: [0.0, 20.0, 0.0], u: [1.0, 0.0, 0.0], v: [0.0, 0.6, 0.8] };
    let sections = vec![
        LoftSection { sketch: square.clone(), at: 0.0, frame: None },
        LoftSection { sketch: square, at: 20.0, frame: Some(tilted) },
    ];
    let said = refused(vec![BrepStep { key: key("loft"), op: BrepOp::Loft { sections, plane: Plane::Xz }, inputs: Vec::new() }]);
    assert!(said.contains("loft section 1 on a 3D frame of its own: only sections on planes along the loft's plane are made"), "{said}");
}

#[test]
fn a_name_that_carries_an_operand_is_said_and_found_nowhere() {
    let operand = FaceName { origin: key("cube"), role: Role::Operand(3) };
    assert_eq!(names::describe(&operand), "operand(3)");
    let top = FaceName { origin: key("cube"), role: Role::Named(Face::Top) };
    let edges = EdgeSel { named: vec![EdgeName { a: operand, b: top, near: None, chain: false }], ..EdgeSel::default() };
    let said = refused(on_cube(BrepOp::Fillet { radius: 1.0, edges, mode: FilletMode::Round, tension: None }));
    assert!(said.contains("no edge between operand(3) and top is left on this body"), "{said}");
}
