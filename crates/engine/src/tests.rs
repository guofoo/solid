#[path = "../tests/support/child.rs"]
mod child;
use crate::display::display_mesh;
use crate::mesh_engine::{guarded, Failed};
use crate::*;
use std::f64::consts::PI;
use std::sync::Arc;

fn build(solid: &Solid) -> Arc<Mesh> {
    MeshEngine::new().build(solid).unwrap_or_else(|e| panic!("{solid:?} did not build: {e}"))
}

fn mesh_only(solid: &Solid) -> Arc<Mesh> { MeshEngine::mesh_only().build(solid).unwrap() }

fn error(solid: &Solid) -> String {
    match MeshEngine::new().build(solid) {
        Ok(_) => panic!("{solid:?} built, but it is not a valid solid"),
        Err(e) => e.message,
    }
}

fn cuboid(x: f64, y: f64, z: f64) -> Solid {
    Solid::Box { size: [x, y, z] }
}

fn cylinder(radius: f64, height: f64) -> Solid {
    Solid::Cylinder { radius, top_radius: radius, height }
}

fn placed(solid: Solid, position: P3, rotation: P3) -> Solid {
    Solid::Placed { solid: Box::new(solid), position, rotation }
}

fn plate_with_hole() -> Solid {
    Solid::Boolean { mode: BoolMode::Difference, a: Box::new(cuboid(40.0, 20.0, 30.0)), tools: vec![cylinder(6.0, 60.0)] }
}

/// One of everything the engine builds, with a name for failure messages.
fn samples() -> Vec<(&'static str, Solid)> {
    vec![
        ("box", cuboid(40.0, 20.0, 30.0)),
        ("cylinder", cylinder(15.0, 40.0)),
        ("cone", Solid::Cylinder { radius: 15.0, top_radius: 0.0, height: 40.0 }),
        ("frustum", Solid::Cylinder { radius: 15.0, top_radius: 5.0, height: 40.0 }),
        ("sphere", Solid::Sphere { radius: 20.0 }),
        ("torus", Solid::Torus { radius: 20.0, tube: 6.0 }),
        ("placed box", placed(cuboid(40.0, 20.0, 30.0), [100.0, -5.0, 30.0], [20.0, 40.0, 60.0])),
        ("plate with hole", plate_with_hole()),
        ("union", Solid::Boolean { mode: BoolMode::Union, a: Box::new(cuboid(20.0, 20.0, 20.0)), tools: vec![placed(Solid::Sphere { radius: 12.0 }, [10.0, 10.0, 10.0], [0.0; 3])] }),
        ("intersection", Solid::Boolean { mode: BoolMode::Intersection, a: Box::new(cuboid(20.0, 20.0, 20.0)), tools: vec![Solid::Sphere { radius: 13.0 }] }),
    ]
}

fn close(actual: f64, expected: f64, relative: f64) -> bool {
    (actual - expected).abs() <= relative * expected.abs()
}

fn length(v: [f32; 3]) -> f32 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

#[test]
fn box_volume_is_exact() {
    let volume = build(&cuboid(40.0, 20.0, 30.0)).volume;
    assert!(close(volume, 24000.0, 1e-6), "box volume {volume}");
    // Also far from the origin and turned, where summing about the origin would lose digits.
    let volume = build(&placed(cuboid(40.0, 20.0, 30.0), [1.0e6, 2.0e6, -3.0e6], [10.0, 20.0, 30.0])).volume;
    assert!(close(volume, 24000.0, 1e-6), "placed box volume {volume}");
}

#[test]
fn a_mesh_with_no_enclosed_volume_uses_its_bounds_middle() {
    let mut triangles = makepad_csg_mesh::mesh::make_unit_cube();
    for point in &mut triangles.vertices {
        point.x += 3.;
        point.y += 6.;
        point.z = 9.;
    }
    let mesh = display_mesh(&triangles).unwrap();
    assert_eq!(mesh.volume, 0.);
    assert_eq!(mesh.centre, [3., 6., 9.]);
}

#[test]
fn curved_volumes_are_within_one_percent() {
    let (r, t, h) = (15.0, 5.0, 40.0);
    let cases = [
        ("cylinder", cylinder(r, h), PI * r * r * h),
        ("cone", Solid::Cylinder { radius: r, top_radius: 0.0, height: h }, PI * r * r * h / 3.0),
        ("frustum", Solid::Cylinder { radius: r, top_radius: t, height: h }, PI * h * (r * r + r * t + t * t) / 3.0),
        ("sphere", Solid::Sphere { radius: 20.0 }, 4.0 / 3.0 * PI * 20.0f64.powi(3)),
        ("torus", Solid::Torus { radius: 20.0, tube: 6.0 }, 2.0 * PI * PI * 20.0 * 6.0 * 6.0),
    ];
    for (name, solid, exact) in cases {
        let volume = mesh_only(&solid).volume;
        assert!(close(volume, exact, 0.01), "{name}: volume {volume}, exact {exact}");
        assert!(volume <= exact, "{name}: a faceted solid lies inside the true one ({volume} > {exact})");
    }
}

#[test]
fn box_minus_cylinder_volume() {
    let volume = build(&plate_with_hole()).volume;
    let exact = 24000.0 - PI * 36.0 * 20.0;
    assert!(close(volume, exact, 0.002), "volume {volume}, exact {exact}");
}

#[test]
fn meshes_are_well_formed() {
    for (name, solid) in samples() {
        let mesh = build(&solid);
        assert!(!mesh.indices.is_empty() && mesh.indices.len() % 3 == 0, "{name}: whole triangles");
        assert_eq!(mesh.positions.len(), mesh.normals.len(), "{name}: one normal per vertex");
        assert!(mesh.indices.iter().all(|&i| (i as usize) < mesh.positions.len()), "{name}: indices in range");
        let mut used = vec![false; mesh.positions.len()];
        mesh.indices.iter().for_each(|&i| used[i as usize] = true);
        assert!(used.iter().all(|u| *u), "{name}: no vertex is left unused");
        for n in &mesh.normals {
            assert!((length(*n) - 1.0).abs() < 1e-5, "{name}: normal {n:?} is not unit length");
        }
        let (mut min, mut max) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
        for p in &mesh.positions {
            assert!(p.iter().all(|c| c.is_finite()), "{name}: position {p:?}");
            for axis in 0..3 {
                min[axis] = min[axis].min(p[axis]);
                max[axis] = max[axis].max(p[axis]);
            }
        }
        assert_eq!((mesh.min, mesh.max), (min, max), "{name}: bounds are the box around the positions");
        for edge in &mesh.edges {
            for end in edge {
                assert!((0..3).all(|a| end[a] >= min[a] - 1e-3 && end[a] <= max[a] + 1e-3), "{name}: edge end {end:?} outside the body");
            }
        }
        assert!(mesh.volume > 0.0 && mesh.volume.is_finite(), "{name}: volume {}", mesh.volume);
    }
}

#[test]
fn triangles_wind_counter_clockwise_and_normals_point_out() {
    // For these convex bodies about the origin, "out" is away from the origin.
    for solid in [cuboid(40.0, 20.0, 30.0), cylinder(15.0, 40.0), Solid::Cylinder { radius: 15.0, top_radius: 0.0, height: 40.0 }, Solid::Sphere { radius: 20.0 }] {
        let mesh = build(&solid);
        for t in mesh.indices.chunks(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| mesh.positions[i as usize].map(f64::from));
            let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
            let face = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            let middle = [a[0] + b[0] + c[0], a[1] + b[1] + c[1], a[2] + b[2] + c[2]];
            assert!(face[0] * middle[0] + face[1] * middle[1] + face[2] * middle[2] > 0.0, "{solid:?}: a triangle faces inward");
            for &i in t {
                let n = mesh.normals[i as usize].map(f64::from);
                let along = (n[0] * face[0] + n[1] * face[1] + n[2] * face[2]) / (face[0] * face[0] + face[1] * face[1] + face[2] * face[2]).sqrt();
                assert!(along > 0.85, "{solid:?}: a normal leans {along} from its face");
            }
        }
    }
}

#[test]
fn box_shades_flat_with_its_bounds() {
    let mesh = build(&cuboid(40.0, 20.0, 30.0));
    assert_eq!((mesh.min, mesh.max), ([-20.0, -10.0, -15.0], [20.0, 10.0, 15.0]));
    assert_eq!(mesh.indices.len(), 36);
    assert_eq!(mesh.positions.len(), 24, "8 corners, each split for its 3 faces");
    for (p, n) in mesh.positions.iter().zip(&mesh.normals) {
        let axis = (0..3).find(|&a| n[a].abs() == 1.0).unwrap_or_else(|| panic!("normal {n:?} is not along an axis"));
        assert!((0..3).all(|a| a == axis || n[a] == 0.0), "normal {n:?}");
        assert!(p[axis] * n[axis] > 0.0, "the normal at {p:?} points out of its face");
    }
}

#[test]
fn round_faces_shade_smooth() {
    // A sphere has no crease: one vertex per point, its normal along the radius.
    let sphere = mesh_only(&Solid::Sphere { radius: 20.0 });
    assert_eq!(sphere.positions.len(), 72 * 35 + 2);
    for (p, n) in sphere.positions.iter().zip(&sphere.normals) {
        let along = (p[0] * n[0] + p[1] * n[1] + p[2] * n[2]) / length(*p);
        assert!(along > 0.9999, "sphere normal {n:?} at {p:?}");
    }
    let torus = mesh_only(&Solid::Torus { radius: 20.0, tube: 6.0 });
    assert_eq!(torus.positions.len(), 72 * 36);

    // A cylinder creases at its two rims only: the side's normals are radial, the caps' along Y.
    let cylinder = mesh_only(&cylinder(15.0, 40.0));
    assert_eq!(cylinder.positions.len(), 2 + 4 * 72, "2 cap centres, and each rim point once for the cap and once for the side");
    for (p, n) in cylinder.positions.iter().zip(&cylinder.normals) {
        if n[1].abs() > 0.5 {
            assert!(n[1] * p[1] > 0.0 && (n[1].abs() - 1.0).abs() < 1e-6, "cap normal {n:?} at {p:?}");
        } else {
            let radial = (p[0] * n[0] + p[2] * n[2]) / 15.0;
            assert!(n[1].abs() < 1e-6 && radial > 0.99999, "side normal {n:?} at {p:?}");
        }
    }

    // A cone's tip is one point with a normal for every side triangle, so the side shades evenly.
    let cone = mesh_only(&Solid::Cylinder { radius: 15.0, top_radius: 0.0, height: 40.0 });
    let tip = cone.positions.iter().filter(|p| p[1] == 20.0).count();
    assert_eq!(tip, 72);
}

#[test]
fn edges_are_the_sharp_ones() {
    let mesh = mesh_only(&cuboid(40.0, 20.0, 30.0));
    assert_eq!(mesh.edges.len(), 12, "a box has 12 edges");
    let mut lengths = [0usize; 3];
    for [a, b] in &mesh.edges {
        for end in [a, b] {
            assert!(end[0].abs() == 20.0 && end[1].abs() == 10.0 && end[2].abs() == 15.0, "edge end {end:?} is not a corner");
        }
        let along: Vec<usize> = (0..3).filter(|&axis| a[axis] != b[axis]).collect();
        assert_eq!(along.len(), 1, "edge {a:?} to {b:?} runs along one axis");
        lengths[along[0]] += 1;
    }
    assert_eq!(lengths, [4, 4, 4], "4 edges along each axis");

    assert!(mesh_only(&Solid::Sphere { radius: 20.0 }).edges.is_empty(), "a sphere has no sharp edge");
    assert!(mesh_only(&Solid::Torus { radius: 20.0, tube: 6.0 }).edges.is_empty(), "a torus has no sharp edge");

    let on_rim = |p: &[f32; 3], y: f32| p[1] == y && ((p[0] * p[0] + p[2] * p[2]).sqrt() - 15.0).abs() < 1e-4;
    let mesh = mesh_only(&cylinder(15.0, 40.0));
    assert_eq!(mesh.edges.len(), 2 * 72, "a cylinder's edges are its two rims");
    for y in [-20.0, 20.0] {
        assert_eq!(mesh.edges.iter().filter(|[a, b]| on_rim(a, y) && on_rim(b, y)).count(), 72);
    }
    let mesh = mesh_only(&Solid::Cylinder { radius: 15.0, top_radius: 0.0, height: 40.0 });
    assert_eq!(mesh.edges.len(), 72, "a cone's only edge is its base rim");
    assert!(mesh.edges.iter().all(|[a, b]| on_rim(a, -20.0) && on_rim(b, -20.0)));

    // A hole adds its two rims to the box's 12 edges. Each rim is drawn once all the way round
    // (in more than 72 pieces: the cut leaves extra points along the rim's straight runs).
    let mesh = mesh_only(&plate_with_hole());
    let (straight, round): (Vec<[[f32; 3]; 2]>, Vec<[[f32; 3]; 2]>) = mesh.edges.iter().partition(|[a, b]| (0..3).filter(|&axis| a[axis] != b[axis]).count() == 1);
    assert_eq!(straight.len(), 12);
    let around = 2.0 * 72.0 * 6.0 * (PI / 72.0).sin();
    for y in [-10.0, 10.0] {
        let rim: f64 = round.iter().filter(|[a, b]| a[1] == y && b[1] == y).map(|[a, b]| f64::from(length([b[0] - a[0], 0.0, b[2] - a[2]]))).sum();
        assert!(close(rim, around, 1e-4), "the rim at y = {y} is {rim} long, a 72-sided hole is {around}");
    }
    for [a, b] in &round {
        for end in [a, b] {
            let radius = f64::from(length([end[0], 0.0, end[2]]));
            assert!(end[1].abs() == 10.0 && radius < 6.0 + 1e-4 && radius > 6.0 * (PI / 72.0).cos() - 1e-4, "edge end {end:?} is not on a rim");
        }
    }
}

#[test]
fn placement_matrix_agrees_with_placed() {
    let apply = |m: &[[f64; 4]; 3], p: P3| -> P3 { std::array::from_fn(|row| m[row][0] * p[0] + m[row][1] * p[1] + m[row][2] * p[2] + m[row][3]) };

    // The convention: turn about X, then Y, then Z, then move.
    let m = placement_matrix([1.0, 2.0, 3.0], [90.0, 90.0, 0.0]);
    let p = apply(&m, [0.0, 1.0, 0.0]);
    // About X by 90: +Y goes to +Z. About Y by 90: +Z goes to +X. Then the move.
    assert!((p[0] - 2.0).abs() < 1e-12 && (p[1] - 2.0).abs() < 1e-12 && (p[2] - 3.0).abs() < 1e-12, "{p:?}");
    let p = apply(&placement_matrix([0.0; 3], [0.0, 0.0, 90.0]), [1.0, 0.0, 0.0]);
    assert!(p[0].abs() < 1e-12 && (p[1] - 1.0).abs() < 1e-12 && p[2].abs() < 1e-12, "about Z by 90, +X goes to +Y: {p:?}");
    assert_eq!(placement_matrix([0.0; 3], [0.0; 3]), [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]]);

    let size = [40.0, 20.0, 30.0];
    for (position, rotation) in [([0.0; 3], [0.0; 3]), ([10.0, 20.0, -30.0], [0.0; 3]), ([0.0; 3], [30.0, 0.0, 0.0]), ([5.0, -7.0, 11.0], [25.0, -40.0, 110.0]), ([-100.0, 0.5, 3.0], [0.0, 90.0, 45.0])] {
        let m = placement_matrix(position, rotation);
        let (mut min, mut max) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for corner in 0..8 {
            let local: P3 = std::array::from_fn(|axis| if corner >> axis & 1 == 0 { -0.5 * size[axis] } else { 0.5 * size[axis] });
            let world = apply(&m, local);
            for axis in 0..3 {
                min[axis] = min[axis].min(world[axis]);
                max[axis] = max[axis].max(world[axis]);
            }
        }
        let mesh = build(&placed(Solid::Box { size }, position, rotation));
        for axis in 0..3 {
            assert!((f64::from(mesh.min[axis]) - min[axis]).abs() < 1e-3 && (f64::from(mesh.max[axis]) - max[axis]).abs() < 1e-3, "placed at {position:?} turned {rotation:?}: mesh {:?}..{:?}, matrix {min:?}..{max:?}", mesh.min, mesh.max);
        }
    }
}

#[test]
fn an_identical_solid_is_the_same_mesh() {
    let mut engine = MeshEngine::new();
    let solid = placed(cylinder(15.0, 40.0), [10.0, 0.0, 0.0], [0.0, 0.0, 90.0]);
    let first = engine.build(&solid).unwrap();
    assert!(Arc::ptr_eq(&first, &engine.build(&solid.clone()).unwrap()));
    // -0.0 equals 0.0, so it is the same solid.
    assert!(Arc::ptr_eq(&first, &engine.build(&placed(cylinder(15.0, 40.0), [10.0, -0.0, 0.0], [0.0, 0.0, 90.0])).unwrap()));
    let moved = engine.build(&placed(cylinder(15.0, 40.0), [11.0, 0.0, 0.0], [0.0, 0.0, 90.0])).unwrap();
    assert!(!Arc::ptr_eq(&first, &moved));
    // Still the same after the other one was built, and through batches that keep asking for it.
    for _ in 0..20 {
        engine.begin_batch();
        assert!(Arc::ptr_eq(&first, &engine.build(&solid).unwrap()));
    }
}

#[test]
fn meshes_nobody_asks_for_are_dropped() {
    let dragged = |step| placed(cuboid(2., 4., 6.), [f64::from(step), 0., 0.], [0.; 3]);
    for mut engine in [MeshEngine::new(), MeshEngine::mesh_only()] {
        let fixed = cuboid(1., 2., 3.);
        let kept = Arc::downgrade(&engine.build(&fixed).unwrap());
        let mut visits = Vec::new();
        for step in 0..12 {
            engine.begin_batch();
            let current = engine.build(&fixed).unwrap();
            assert!(Arc::ptr_eq(&kept.upgrade().unwrap(), &current));
            visits.push(Arc::downgrade(&engine.build(&dragged(step)).unwrap()));
        }
        assert!(visits[11].upgrade().is_some(), "the newest mesh was evicted");
        assert!(visits[9].upgrade().is_some(), "a recent undo mesh was evicted");
        assert!(visits[0].upgrade().is_none(), "the old mesh is still owned");

        let rebuilt = engine.build(&dragged(0)).unwrap();
        assert!(close(rebuilt.volume, 48., 1e-6));
        assert_eq!((rebuilt.min, rebuilt.max), ([-1., -2., -3.], [1., 2., 3.]));
    }
}

#[test]
fn a_worker_waiting_for_cpu_reports_the_wall_watchdog_and_recovers() {
    const NAME: &str =
        "tests::a_worker_waiting_for_cpu_reports_the_wall_watchdog_and_recovers";
    if std::env::var_os("SOLID_TEST_TIMEOUT_CHILD").is_none() {
        child::run_test_in_child(NAME, std::process::Command::new(std::env::current_exe().unwrap())
            .arg("--nocapture")
            .env("SOLID_TEST_TIMEOUT_CHILD", "1")
            .env_remove("SOLID_TEST_HANG_SECONDS")); // Exercise the interactive wall watchdog.
        return;
    }
    use makepad_csg_brep_model::engine::{kernel_threads, KernelThreads};
    use makepad_cpu_budget as cpu;
    use std::{
        sync::mpsc,
        thread,
        time::{Duration, Instant},
    };
    let none = KernelThreads { live: 0, retired: 0 };
    let waiting = KernelThreads { live: 1, retired: 1 };
    let active = KernelThreads { live: 1, retired: 0 };
    let wait_for_exit = || {
        let until = Instant::now() + crate::GATE_WAIT;
        while kernel_threads() != none {
            assert!(Instant::now() < until, "worker still counted: {:?}", kernel_threads());
            thread::sleep(Duration::from_millis(1));
        }
    };
    assert_eq!(kernel_threads(), none);
    let (tx, rx) = mpsc::channel();
    let mut gates = Vec::new();
    for _ in 0..cpu::background_limit() {
        let (release, wait) = mpsc::channel();
        let tx = tx.clone();
        let h = thread::spawn(move || {
            let permit = cpu::admit(cpu::BACKGROUND, cpu::APP, "test");
            tx.send(()).unwrap();
            let _ = wait.recv_timeout(crate::GATE_WAIT);
            cpu::release(permit);
        });
        gates.push((release, h));
    }
    for _ in &gates {
        rx.recv_timeout(crate::GATE_WAIT).unwrap();
    }
    cpu::set_thread_class(cpu::BACKGROUND);
    let mut engine = MeshEngine::new();
    let block = cuboid(20., 12., 16.);
    let preview = MeshEngine::mesh_only().build(&block).unwrap();
    // The worker cannot acquire CPU here. Its elapsed-time watchdog ends the attempt.
    let mesh = engine.refine_for(&block, Ok(preview), Duration::from_millis(100), &|| false).unwrap();
    assert!(!mesh.exact);
    assert_eq!(mesh.approximation_reason(), Some(crate::approximation::Approximation::Watchdog.reason()));
    assert_eq!(kernel_threads(), waiting, "retirement discarded the live kernel thread");
    let notch = Solid::Extrude {
        profile: Profile {
            outlines: vec![
                Outline::Rect {
                    center: [0.; 2],
                    size: [10.; 2],
                },
                Outline::Circle {
                    center: [5., 0.],
                    radius: 2.,
                },
            ],
        },
        plane: Plane::Xy,
        height: 3.,
        both: false,
    };
    let reason = engine.build(&notch).unwrap_err();
    assert_eq!(kernel_threads(), waiting, "a second deadline counted the worker twice");
    for (release, h) in gates {
        release.send(()).unwrap();
        h.join().unwrap();
    }
    assert!(
        reason.message.contains("timed out"),
        "{reason}"
    );
    wait_for_exit();
    assert!(engine.build(&notch).unwrap().exact);
    assert_eq!(kernel_threads(), active, "the replacement inherited retirement");
    drop(engine);
    wait_for_exit();
}

#[test]
fn invalid_input_is_an_error() {
    let nan = f64::NAN;
    let cases = [
        (cuboid(0.0, 20.0, 30.0), "box width"),
        (cuboid(40.0, -1.0, 30.0), "box height"),
        (cuboid(40.0, 20.0, nan), "box depth"),
        (cuboid(f64::INFINITY, 20.0, 30.0), "box width"),
        (cylinder(0.0, 40.0), "cylinder radius"),
        (cylinder(15.0, -40.0), "cylinder height"),
        (Solid::Cylinder { radius: 15.0, top_radius: -1.0, height: 40.0 }, "top radius"),
        (Solid::Cylinder { radius: 15.0, top_radius: nan, height: 40.0 }, "top radius"),
        (Solid::Sphere { radius: 0.0 }, "sphere radius"),
        (Solid::Sphere { radius: nan }, "sphere radius"),
        (Solid::Torus { radius: 20.0, tube: 0.0 }, "tube radius"),
        (Solid::Torus { radius: 20.0, tube: 20.0 }, "smaller than"),
        (Solid::Torus { radius: 5.0, tube: 6.0 }, "smaller than"),
        (Solid::Torus { radius: -20.0, tube: 6.0 }, "torus radius"),
        (placed(cuboid(1.0, 1.0, 1.0), [0.0, nan, 0.0], [0.0; 3]), "position Y"),
        (placed(cuboid(1.0, 1.0, 1.0), [0.0; 3], [0.0, 0.0, f64::INFINITY]), "rotation about Z"),
        (placed(Solid::Sphere { radius: -1.0 }, [0.0; 3], [0.0; 3]), "sphere radius"),
        (Solid::Boolean { mode: BoolMode::Union, a: Box::new(cuboid(1.0, 1.0, 1.0)), tools: vec![cuboid(1.0, 1.0, 1.0), cuboid(1.0, 0.0, 1.0)] }, "box height"),
        (Solid::Boolean { mode: BoolMode::Difference, a: Box::new(Solid::Sphere { radius: nan }), tools: vec![] }, "sphere radius"),
        // Too large for the f32 positions of a display mesh.
        (cuboid(1e200, 1.0, 1.0), "too large"),
    ];
    for (solid, expected) in cases {
        let message = error(&solid);
        assert!(message.contains(expected), "{solid:?}: the message {message:?} should mention {expected:?}");
    }
    // Nothing in common, and everything cut away: errors from the kernel, passed on.
    let apart = placed(cuboid(1.0, 1.0, 1.0), [10.0, 0.0, 0.0], [0.0; 3]);
    assert!(!error(&Solid::Boolean { mode: BoolMode::Intersection, a: Box::new(cuboid(1.0, 1.0, 1.0)), tools: vec![apart] }).is_empty());
    assert!(!error(&Solid::Boolean { mode: BoolMode::Difference, a: Box::new(cuboid(1.0, 1.0, 1.0)), tools: vec![cuboid(2.0, 2.0, 2.0)] }).is_empty());
}

#[test]
fn an_error_leaves_the_engine_working() {
    let mut engine = MeshEngine::new();
    assert!(engine.build(&cuboid(0.0, 1.0, 1.0)).is_err());
    assert!(engine.build(&cuboid(1.0, 1.0, 1.0)).is_ok());
}

#[test]
fn extreme_sizes_build_or_fail_cleanly() {
    // Very small and very large bodies: a mesh with unit normals, or an error. Never a panic.
    for scale in [1e-300, 1e-30, 1e-9, 1e-3, 1e6, 1e30, 1e300] {
        for solid in [cuboid(scale, 2.0 * scale, 3.0 * scale), cylinder(scale, scale), Solid::Sphere { radius: scale }, Solid::Torus { radius: scale, tube: 0.25 * scale }] {
            if let Ok(mesh) = MeshEngine::new().build(&solid) {
                assert!(mesh.normals.iter().all(|n| (length(*n) - 1.0).abs() < 1e-5), "{solid:?}: normals");
                assert!(mesh.positions.iter().flatten().all(|c| c.is_finite()), "{solid:?}: positions");
                assert!(mesh.volume.is_finite(), "{solid:?}: volume");
            }
        }
    }
}

#[test]
fn a_panic_in_the_kernel_becomes_an_error() {
    let caught = guarded::<()>(|| panic!("index out of bounds"));
    let caught_string = guarded::<()>(|| panic!("{} went wrong", "something"));
    match caught {
        Err(Failed::Panic(error)) => assert_eq!(error.message, "An unexpected error stopped the body from being built."),
        other => panic!("expected a caught panic, got {other:?}"),
    }
    assert!(matches!(caught_string, Err(Failed::Panic(error)) if error.message == "An unexpected error stopped the body from being built."));
    assert!(matches!(guarded(|| Ok(7)), Ok(7)));
    assert!(matches!(guarded::<()>(|| Err(BuildError::new("no"))), Err(Failed::Error(error)) if error.message == "no"));
}

#[test]
fn the_kernels_own_normals_are_used_when_it_has_them() {
    use makepad_csg_graph::{Evaluator, Graph, Op};
    let mut graph = Graph::new();
    // A sphere of 45 degree facets: far too coarse to be smoothed over by a 30 degree crease angle.
    let id = graph.push(Op::Sphere { radius: 10.0, segments: 8, rings: 4 }).unwrap();
    let mut triangles = (*Evaluator::new().mesh(&graph, id, None).unwrap()).clone();
    assert!(triangles.exact_normals().is_none(), "this test expects the sphere to come without normals");
    let own = display_mesh(&triangles).unwrap();

    // Give every corner the true normal of the sphere there: its position over the radius.
    triangles.corner_normals = triangles.triangles.iter().flatten().map(|&v| triangles.vertices[v as usize] / 10.0).collect();
    let exact = display_mesh(&triangles).unwrap();
    assert_eq!(exact.positions.len(), 8 * 3 + 2, "one vertex per point: the normals agree where triangles meet");
    for (p, n) in exact.positions.iter().zip(&exact.normals) {
        assert!((0..3).all(|a| (p[a] / 10.0 - n[a]).abs() < 1e-6), "normal {n:?} at {p:?}");
    }
    // Worked out here instead, the same sphere is creased: every facet of its bands shades flat.
    assert!(own.positions.len() > 2 * exact.positions.len(), "{} vertices", own.positions.len());

    // Normals that are not unit length are not trusted.
    triangles.corner_normals.iter_mut().for_each(|n| *n = *n * 0.0);
    let ignored = display_mesh(&triangles).unwrap();
    assert_eq!(ignored.normals, own.normals);
}

#[test]
fn disjoint_bodies_have_nothing_to_intersect() {
    let apart = placed(cuboid(2.0, 2.0, 2.0), [10.0, 0.0, 0.0], [0.0; 3]);
    let intersect = Solid::Boolean {
        mode: BoolMode::Intersection,
        a: Box::new(cuboid(2.0, 2.0, 2.0)),
        tools: vec![apart],
    };
    assert_eq!(error(&intersect), "The intersection is empty because the bodies share no volume.");
}

#[test]
fn a_cut_that_removes_the_whole_base_is_empty() {
    let cut = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(cuboid(1.0, 1.0, 1.0)),
        tools: vec![cuboid(2.0, 2.0, 2.0)],
    };
    let placed_cut = placed(cut, [1.0, 2.0, 3.0], [0.0; 3]);
    assert_eq!(error(&placed_cut), "The cut removes the entire base body.");
}

fn stl_count(bytes: &[u8]) -> u32 {
    u32::from_le_bytes(bytes[80..84].try_into().unwrap())
}

fn stl_vector(bytes: &[u8]) -> [f32; 3] {
    std::array::from_fn(|axis| f32::from_le_bytes(bytes[4 * axis..4 * axis + 4].try_into().unwrap()))
}

#[test]
fn a_box_stl_has_twelve_outward_facets() {
    let mesh = build(&cuboid(4.0, 6.0, 8.0));
    let mut bytes = Vec::new();
    write_stl(&[(&mesh, placement_matrix([0.0; 3], [0.0; 3]))], &mut bytes).unwrap();
    assert_eq!(bytes.len(), 84 + 50 * 12);
    assert!(bytes[..80].windows(5).any(|word| word == b"Solid"));
    assert!(!bytes[..6].eq_ignore_ascii_case(b"solid "));
    assert_eq!(stl_count(&bytes), 12);
    for facet in bytes[84..].chunks_exact(50) {
        let normal = stl_vector(facet);
        assert!((length(normal) - 1.0).abs() < 1e-6);
        let points = [stl_vector(&facet[12..]), stl_vector(&facet[24..]), stl_vector(&facet[36..])];
        for point in points {
            assert!((0..3).map(|axis| point[axis] * normal[axis]).sum::<f32>() > 0.0);
        }
        assert_eq!(&facet[48..], &[0, 0]);
    }
}

#[test]
fn stl_places_vertices_and_computes_normals_after_placement() {
    let mesh = build(&cuboid(4.0, 6.0, 8.0));
    let mut bytes = Vec::new();
    let matrix = [[0.0, -1.0, 0.0, 10.0], [2.0, 0.0, 0.0, -5.0], [0.0, 0.0, 0.5, 7.0]];
    write_stl(&[(&mesh, matrix), (&mesh, placement_matrix([0.0; 3], [0.0; 3]))], &mut bytes).unwrap();
    assert_eq!(stl_count(&bytes), 24);
    assert_eq!(bytes.len(), 84 + 50 * 24);
    for (facet, indices) in bytes[84..].chunks_exact(50).take(12).zip(mesh.indices.chunks_exact(3)) {
        let normal = stl_vector(facet);
        assert!((length(normal) - 1.0).abs() < 1e-6);
        for (point, &index) in facet[12..48].chunks_exact(12).zip(indices) {
            let [x, y, z] = mesh.positions[index as usize];
            let placed = stl_vector(point);
            assert_eq!(placed, [10.0 - y, -5.0 + 2.0 * x, 7.0 + 0.5 * z]);
            let [x, y, z] = placed;
            assert!((x - 10.0) * normal[0] + (y + 5.0) * normal[1] + (z - 7.0) * normal[2] > 0.0);
        }
    }
}

#[test]
fn stl_skips_degenerate_triangles_and_counts_only_written_facets() {
    let mut mesh = (*build(&cuboid(4.0, 6.0, 8.0))).clone();
    mesh.indices.extend([0, 0, 0]);
    let n = mesh.positions.len() as u32;
    mesh.positions.extend([[0.0; 3], [1.0; 3], [2.0; 3]]);
    mesh.indices.extend([n, n + 1, n + 2]);
    // The second placement also collapses after narrowing its coordinates to STL's f32.
    let mut bytes = Vec::new();
    let identity = placement_matrix([0.0; 3], [0.0; 3]);
    let distant = placement_matrix([1e15; 3], [0.0; 3]);
    assert!(write_stl(&[(&mesh, identity), (&mesh, distant)], &mut bytes).is_err());
    assert!(bytes.is_empty());
    write_stl(&[(&mesh, identity)], &mut bytes).unwrap();
    assert_eq!(stl_count(&bytes), 12);
    assert_eq!(bytes.len(), 84 + 50 * 12);
}

#[test]
fn exporting_no_bodies_writes_an_empty_stl() {
    let mut bytes = Vec::new();
    write_stl(&[], &mut bytes).unwrap();
    assert_eq!(bytes.len(), 84);
    assert_eq!(stl_count(&bytes), 0);
}

#[test]
fn a_rebuilt_blind_hole_starts_at_the_nearest_entry_surface() {
    let hole = |x| Solid::Hole { shape: Default::default(), solid: Box::new(cuboid(40., 40., 30.)), diameter: 5., depth: Some(3.),
        at: FacePick { point: [x, 10., 0.], normal: [0., 1., 0.] } };
    let mesh = build(&hole(0.));
    assert!(mesh.positions.iter().any(|p| (p[1] - 17.).abs() < 1e-5));
    assert!(!mesh.positions.iter().any(|p| (p[1] - 11.).abs() < 1e-5));
    assert!(error(&hole(50.)).contains("hole axis"));
}

#[test]
fn shell_opens_only_the_picked_island_and_caches_each_opening() {
    let cube = cuboid(10., 10., 10.);
    let pair = Solid::Boolean { mode: BoolMode::Union, a: Box::new(cube.clone()),
        tools: vec![placed(cube, [20., 0., 0.], [0.; 3])] };
    let shell = |x| Solid::Shell { solid: Box::new(pair.clone()), thickness: 1.,
        open: vec![FacePick { point: [x, 5., 0.], normal: [0., 1., 0.] }] };
    let mut engine = MeshEngine::new();
    let left = engine.build(&shell(0.)).unwrap();
    let right = engine.build(&shell(20.)).unwrap();
    assert!((left.volume - 912.).abs() < 1e-4, "{}", left.volume);
    assert!((right.volume - 912.).abs() < 1e-4);
    assert!(!Arc::ptr_eq(&left, &right));
    let same_face = engine.build(&shell(1.)).unwrap();
    assert!(!Arc::ptr_eq(&left, &same_face));
    assert!(Arc::ptr_eq(&same_face, &engine.build(&shell(1.)).unwrap()));
    assert!(left.positions.iter().any(|p| p[0] > 10. && p[1] == 4.));
    assert!(right.positions.iter().any(|p| p[0] < 10. && p[1] == 4.));

    let reflected = |x| Solid::Mirror { solid: Box::new(shell(x)), plane: Plane3::Yz, offset: 0., keep: false };
    let first = engine.build(&reflected(0.)).unwrap();
    let second = engine.build(&reflected(1.)).unwrap();
    assert!(!Arc::ptr_eq(&first, &second));
    assert!(Arc::ptr_eq(&second, &engine.build(&reflected(1.)).unwrap()));
}

#[test]
fn intersecting_profiles_refuse_extrude_and_revolve() {
    let rect = |x, y| Outline::Rect { center: [x, y], size: [10.; 2] };
    for second in [rect(10., 0.), rect(14., 3.)] {
        let profile = Profile { outlines: vec![rect(10., 0.), second] };
        for solid in [Solid::Extrude { profile: profile.clone(), plane: Plane::Xy, height: 10., both: false },
            Solid::Revolve { profile: profile.clone(), plane: Plane::Xy, angle: 90. },
            Solid::RevolveAbout { profile, plane: Plane::Xy, axis: [[-20., 1.], [-19., 5.]], angle: 90. }] {
            assert!(error(&solid).contains("two outlines overlap"));
        }
    }
}

#[test]
fn stl_refuses_even_partial_precision_loss_before_writing_the_header() {
    let mesh = build(&cuboid(40., 20., 30.));
    let good = placement_matrix([0.; 3], [0.; 3]);
    let mut empty = (*mesh).clone();
    empty.indices.clear();
    assert!(write_stl(&[(&empty, good)], &mut Vec::new()).unwrap_err().to_string().contains("too far from the origin for STL"));
    let flat = build(&placed(cuboid(40., 20., 30.), [1e10; 3], [0.; 3]));
    assert!(write_stl(&[(&flat, good)], &mut Vec::new()).unwrap_err().to_string().contains("too far from the origin for STL"));
    for offset in [[1e10; 3], [1e10, 0., 0.]] {
        let mut bytes = Vec::new();
        let bad = placement_matrix(offset, [0.; 3]);
        let err = write_stl(&[(&mesh, good), (&mesh, bad)], &mut bytes).unwrap_err();
        assert!(err.to_string().contains("too far from the origin for STL"));
        assert!(bytes.is_empty());
    }
}

#[test]
fn a_shallow_tray_needs_room_for_only_one_floor() {
    let shell = Solid::Shell { solid: Box::new(cuboid(40., 3., 30.)), thickness: 2.,
        open: vec![FacePick { point: [0., 1.5, 0.], normal: [0., 1., 0.] }] };
    assert!((build(&shell).volume - (3600. - 36. * 26.)).abs() < 1e-4);
}

#[test]
fn crossing_circles_are_refused_even_between_tessellation_vertices() {
    let angle = std::f64::consts::PI / 72.;
    let profile = Profile { outlines: vec![
        Outline::Circle { center: [10., 0.], radius: 1. },
        Outline::Circle { center: [10. + 1.9999 * angle.cos(), 1.9999 * angle.sin()], radius: 1. },
    ] };
    let solid = Solid::Extrude { profile, plane: Plane::Xy, both: false, height: 1. };
    assert!(error(&solid).contains("two outlines overlap"));
}

#[test]
fn a_slanted_revolve_builds_both_externally_tangent_circles() {
    // Projecting these centres into radial coordinates rounds their separation above 2 mm.
    let profile = Profile { outlines: vec![
        Outline::Circle { center: [10., 0.], radius: 1. },
        Outline::Circle { center: [12., 0.], radius: 1. },
    ] };
    for end in [[-19., 5.], [-19., 4.]] {
        let turn = |profile| Solid::RevolveAbout { profile, plane: Plane::Xy, axis: [[-20., 1.], end], angle: 90. };
        let separate: f64 = profile.outlines.iter().map(|o| build(&turn(Profile { outlines: vec![o.clone()] })).volume).sum();
        assert!(close(build(&turn(profile.clone())).volume, separate, 0.002));
    }
}

#[test]
fn unions_keep_apart_copies_and_fuse_touching_and_overlapping_copies() {
    for (spacing, expected_volume, edges, faces) in [
        (10., 72., 36, 18),
        (4., 72., 12, 6),
        (2., 48., 12, 6),
    ] {
        let mesh = build(&Solid::Boolean {
            mode: BoolMode::Union,
            a: Box::new(cuboid(4., 3., 2.)),
            tools: (1..3)
                .map(|i| placed(cuboid(4., 3., 2.), [i as f64 * spacing, 0., 0.], [0.; 3]))
                .collect(),
        });
        assert!(close(mesh.volume, expected_volume, 1e-6), "{spacing}: {}", mesh.volume);
        assert_eq!(mesh.edge_info.len(), edges, "sharp edges at spacing {spacing}");
        assert_eq!(mesh.face_info.len(), faces, "faces at spacing {spacing}");
    }
}

#[test]
fn a_cold_union_build_reports_the_cost_of_fifty_copies_and_larger_patterns() {
    let round = cylinder(2., 3.);
    let round_volume = mesh_only(&round).volume;
    let pair = mesh_only(&Solid::Boolean {
        mode: BoolMode::Union,
        a: Box::new(round.clone()),
        tools: vec![placed(round.clone(), [3., 0., 0.], [0.; 3])],
    });
    let overlap = 2. * round_volume - pair.volume;
    assert!(overlap > 0.);
    for (label, solid, spacing, adjacent_overlap) in [
        ("apart boxes", cuboid(4., 3., 2.), 10., 0.),
        ("apart cylinders", round.clone(), 10., 0.),
        ("touching boxes", cuboid(4., 3., 2.), 4., 0.),
        ("overlapping cylinders", round, 3., overlap),
    ] {
        let single = mesh_only(&solid).volume;
        let counts: &[u32] = if cfg!(debug_assertions) {
            &[50]
        } else if adjacent_overlap > 0. {
            &[25, 32, 40, 50, 100, 200]
        } else {
            &[50, 100, 200]
        };
        for &count in counts {
            let pattern = Solid::Boolean {
                mode: BoolMode::Union,
                a: Box::new(solid.clone()),
                tools: (1..count)
                    .map(|i| placed(solid.clone(), [f64::from(i) * spacing, 0., 0.], [0.; 3]))
                    .collect(),
            };
            let mut engine = MeshEngine::mesh_only();
            let start = std::time::Instant::now();
            let mesh = engine.build(&pattern).unwrap();
            eprintln!("{count} {label}: {:.2?}", start.elapsed());
            let expected = f64::from(count) * single - f64::from(count - 1) * adjacent_overlap;
            assert!(close(mesh.volume, expected, 1e-6), "{label}: {}", mesh.volume);
        }
    }
}

#[test]
fn each_mirror_plane_builds_outward_solids_that_can_be_cut() {
    use crate::display::{cross, dot, sub};

    let center = [12., 15., 18.];
    let size = [4., 6., 8.];
    let original = placed(Solid::Box { size }, center, [0.; 3]);
    for (axis, plane) in [Plane3::Yz, Plane3::Xz, Plane3::Xy].into_iter().enumerate() {
        let offset = 3.;
        let mut reflected = center;
        reflected[axis] = 2. * offset - center[axis];
        for keep in [false, true] {
            let mirrored = Solid::Mirror { solid: Box::new(original.clone()), plane, offset, keep };
            let mesh = build(&mirrored);
            let min = std::array::from_fn(|i| (reflected[i] - size[i] / 2.) as f32);
            let max = std::array::from_fn(|i| {
                ((if keep { center[i] } else { reflected[i] }) + size[i] / 2.) as f32
            });
            assert_eq!((mesh.min, mesh.max), (min, max));
            let expected = if keep { 384. } else { 192. };
            assert!(close(mesh.volume, expected, 1e-6));
            let mut signed = 0.;
            for t in mesh.indices.chunks_exact(3) {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| mesh.positions[i as usize].map(f64::from));
                let normal = cross(sub(b, a), sub(c, a));
                let body_center = if a[axis] > offset { center } else { reflected };
                signed += dot(a, cross(b, c)) / 6.;
                assert!(dot(normal, sub(a, body_center)) > 0., "{plane:?}: triangle faces in");
                for &i in t {
                    assert!(dot(normal, mesh.normals[i as usize].map(f64::from)) > 0.);
                }
            }
            assert!(close(signed, expected, 1e-6), "signed volume {signed}");
            let cut = build(&Solid::Boolean {
                mode: BoolMode::Difference,
                a: Box::new(mirrored),
                tools: vec![placed(cuboid(2., 10., 2.), reflected, [0.; 3])],
            });
            assert!(close(cut.volume, expected - 24., 1e-6), "{plane:?}: cut volume {}", cut.volume);
        }
    }
}

#[test]
fn keeping_a_mirror_fuses_touching_or_overlapping_halves() {
    for (offset, expected) in [(2., 48.), (1., 36.)] {
        let mesh = build(&Solid::Mirror {
            solid: Box::new(cuboid(4., 3., 2.)),
            plane: Plane3::Yz,
            offset,
            keep: true,
        });
        assert!(close(mesh.volume, expected, 1e-6));
        assert_eq!(mesh.face_info.len(), 6);
        assert_eq!(mesh.edge_info.len(), 12);
    }
}

#[test]
fn a_mirror_refuses_a_nonfinite_offset() {
    let message = error(&Solid::Mirror {
        solid: Box::new(cuboid(4., 3., 2.)),
        plane: Plane3::Yz,
        offset: f64::NAN,
        keep: false,
    });
    assert!(message.contains("mirror offset"), "{message}");
}

#[test]
fn stl_rejects_a_squashed_rotated_body_even_when_all_facets_survive() {
    let mesh = build(&cuboid(40., 20., 30.));
    for (z, accepted) in [(1000., true), (1e8, false), (1e10, false)] {
        let mut bytes = vec![];
        let matrix = placement_matrix([0., 0., z], [20., 30., 40.]);
        assert_eq!(write_stl(&[(&mesh, matrix)], &mut bytes).is_ok(), accepted);
        if accepted { assert_eq!(stl_count(&bytes), 12); } else { assert!(bytes.is_empty()); }
    }
}

#[test]
fn stl_rejects_internal_placement_when_two_extent_errors_cancel_in_the_volume() {
    let body = cuboid(40.08, 19.96, 30.);
    let mesh = build(&placed(body, [2e7, 2e7, 0.], [0.; 3]));
    let mut bytes = Vec::new();
    assert!(write_stl(&[(&mesh, placement_matrix([0.; 3], [0.; 3]))], &mut bytes).is_err());
    assert!(bytes.is_empty());
}

#[test]
fn stl_rounding_can_drop_a_sliver_from_a_closed_surface() {
    let cube = makepad_csg_mesh::mesh::make_unit_cube();
    for (distance, offset) in [(1e-9, 0.), (1e-5, 1000.)] {
        // Subdivide one facet very close to a corner. Rounding at display creation
        // or at final placement brings that point back to the original corner.
        let mut split = cube.clone();
        let [a, b, c] = split.triangles.remove(0);
        let [p, q, r] = [a, b, c].map(|i| split.vertices[i as usize]);
        let v = split.add_vertex(p + (q - p) * distance + (r - p) * distance);
        split.triangles.extend([[a, b, v], [b, c, v], [c, a, v]]);
        let placement = placement_matrix([offset; 3], [0.; 3]);
        let mut bytes = Vec::new();
        write_stl(&[(&display_mesh(&split).unwrap(), placement)], &mut bytes).unwrap();
        let mut reference = Vec::new();
        write_stl(
            &[(&display_mesh(&cube).unwrap(), placement)],
            &mut reference,
        )
        .unwrap();
        let facets = |stl: &[u8]| {
            let mut triples: Vec<_> = stl[84..]
                .chunks_exact(50)
                .map(|record| {
                    let p = [12, 24, 36].map(|i| stl_vector(&record[i..]).map(f32::to_bits));
                    [p, [p[1], p[2], p[0]], [p[2], p[0], p[1]]]
                        .into_iter()
                        .min()
                        .unwrap()
                })
                .collect();
            triples.sort_unstable();
            triples
        };
        assert_eq!(stl_count(&bytes), 12);
        assert_eq!(facets(&bytes), facets(&reference));
    }
}

#[test]
fn stl_rounding_names_an_open_fine_feature_before_writing() {
    let mut cube = makepad_csg_mesh::mesh::make_unit_cube();
    let [a, b, c] = cube.triangles.remove(0);
    let [p, q, r] = [a, b, c].map(|i| cube.vertices[i as usize]);
    // The small triangle at edge AB flattens onto the middle of that edge.
    // Its neighbours now have two short edges opposite one unbroken edge.
    let v = cube.add_vertex(p + (q - p) * 0.5 + (r - p) * 1e-9);
    cube.triangles.extend([[a, b, v], [b, c, v], [c, a, v]]);
    let mut bytes = Vec::new();
    let error = write_stl(
        &[(
            &display_mesh(&cube).unwrap(),
            placement_matrix([0.; 3], [0.; 3]),
        )],
        &mut bytes,
    )
    .unwrap_err();
    assert!(error.to_string().contains("too fine for STL"), "{error}");
    assert!(bytes.is_empty());
}

#[test]
fn stl_rounding_names_oversized_and_distant_bodies_separately() {
    // CLI export builds the body before passing it to the STL writer.
    let oversized = error(&cuboid(1e40, 20., 30.));
    assert!(
        oversized.contains("too large") && oversized.contains("Scale it down"),
        "{oversized}"
    );
    let mesh = build(&cuboid(4., 6., 8.));
    let mut scale = placement_matrix([0.; 3], [0.; 3]);
    scale[0][0] = f64::from(f32::MAX);
    for (matrix, reason) in [
        (scale, "too large for STL"),
        (
            placement_matrix([1e12; 3], [0.; 3]),
            "too far from the origin for STL",
        ),
    ] {
        let mut bytes = Vec::new();
        let error = write_stl(&[(&mesh, matrix)], &mut bytes).unwrap_err();
        assert!(error.to_string().contains(reason), "{error}");
        assert!(bytes.is_empty());
    }
}

#[test]
fn stl_rounding_measures_the_body_without_a_zero_area_facet() {
    let mut cube = makepad_csg_mesh::mesh::make_unit_cube();
    let corner = cube.vertices[0];
    let a = cube.add_vertex(corner * 20.);
    let b = cube.add_vertex(corner * 40.);
    cube.add_triangle(0, a, b);
    let mesh = display_mesh(&cube).unwrap();
    let mut bytes = Vec::new();
    write_stl(&[(&mesh, placement_matrix([0.; 3], [0.; 3]))], &mut bytes).unwrap();
    assert_eq!(stl_count(&bytes), 12);
}

#[test]
fn stl_rounding_refuses_a_centred_shell_that_loses_its_wall_volume() {
    let mut shell = makepad_csg_mesh::mesh::make_unit_cube();
    let inside = shell.clone();
    let offset = shell.vertices.len() as u32;
    shell
        .vertices
        .extend(inside.vertices.iter().map(|p| *p * (1. - 1e-9)));
    shell.triangles.extend(
        inside
            .triangles
            .iter()
            .map(|&[a, b, c]| [a + offset, c + offset, b + offset]),
    );
    let mesh = display_mesh(&shell).unwrap();
    assert!(mesh.volume > 0.);
    let mut bytes = Vec::new();
    let err = write_stl(&[(&mesh, placement_matrix([0.; 3], [0.; 3]))], &mut bytes).unwrap_err();
    assert!(
        err.to_string()
            .contains("too fine for STL to preserve the body's size or volume"),
        "{err}"
    );
    assert!(bytes.is_empty());
}

#[test]
fn stl_does_not_export_a_placement_that_flattens_a_body_to_two_sheets() {
    let mesh = build(&cuboid(4., 6., 8.));
    let mut matrix = placement_matrix([0.; 3], [0.; 3]);
    matrix[2][2] = 0.;
    let mut bytes = Vec::new();
    let err = write_stl(&[(&mesh, matrix)], &mut bytes).unwrap_err();
    assert!(err.to_string().contains("no enclosed volume"), "{err}");
    assert!(bytes.is_empty());
}

/// A single body's tessellation with independently indexed, outward-facing 10 mm cubes.
fn stl_contact_cubes(centres: &[P3]) -> Mesh {
    let cube = makepad_csg_mesh::mesh::make_unit_cube();
    let mut mesh = makepad_csg_mesh::mesh::TriMesh::new();
    for &[x, y, z] in centres {
        let first = mesh.vertices.len() as u32;
        mesh.vertices.extend(cube.vertices.iter().map(|p| {
            let mut q = *p * 10.;
            q.x += x;
            q.y += y;
            q.z += z;
            q
        }));
        mesh.triangles
            .extend(cube.triangles.iter().map(|tri| tri.map(|i| first + i)));
    }
    display_mesh(&mesh).unwrap()
}

#[test]
fn stl_edge_contact_refuses_the_reviewers_gap_only_at_the_distant_placement() {
    let mesh = stl_contact_cubes(&[[75000.; 3], [75010.0001, 75000., 75000.]]);
    let mut bytes = Vec::new();
    let err = write_stl(&[(&mesh, placement_matrix([0.; 3], [0.; 3]))], &mut bytes).unwrap_err();
    assert!(
        err.to_string().contains("too far from the origin for STL"),
        "{err}"
    );
    assert!(bytes.is_empty());

    write_stl(
        &[(
            &mesh,
            placement_matrix([-75005.00005, -75000., -75000.], [0.; 3]),
        )],
        &mut bytes,
    )
    .unwrap();
    assert_eq!(stl_count(&bytes), 24);
    let inner_x: Vec<_> = bytes[84..]
        .chunks_exact(50)
        .flat_map(|record| [12, 24, 36].map(|i| stl_vector(&record[i..])[0]))
        .filter(|x| x.abs() < 1.)
        .collect();
    assert!(inner_x.iter().any(|&x| x < 0.) && inner_x.iter().any(|&x| x > 0.));
}

#[test]
fn stl_edge_contact_preserves_two_shells_already_sharing_an_edge() {
    let mesh = stl_contact_cubes(&[[75000.; 3], [75010., 75010., 75000.]]);
    let mut bytes = Vec::new();
    write_stl(&[(&mesh, placement_matrix([0.; 3], [0.; 3]))], &mut bytes).unwrap();
    assert_eq!(stl_count(&bytes), 24);
    let mut uses = [0; 2];
    for record in bytes[84..].chunks_exact(50) {
        let [a, b, c] = [12, 24, 36].map(|i| stl_vector(&record[i..]));
        for (p, q) in [(a, b), (b, c), (c, a)] {
            if [p, q].iter().all(|v| v[..2] == [75005., 75005.]) {
                uses[usize::from(p[2] < q[2])] += 1;
            }
        }
    }
    assert_eq!(uses, [2, 2]);
}

#[test]
fn stl_edge_contact_reports_a_feature_too_fine_if_centring_cannot_restore_the_gap() {
    // A genuine shared edge elsewhere cannot authorize the new contact.
    let mesh = stl_contact_cubes(&[
        [-40., 10., 0.],
        [-30., 0., 0.],
        [0.; 3],
        [10.00000001, 0., 0.],
    ]);
    let mut bytes = Vec::new();
    let err = write_stl(&[(&mesh, placement_matrix([0.; 3], [0.; 3]))], &mut bytes).unwrap_err();
    assert!(
        err.to_string()
            .contains("too fine for STL to keep separate surfaces apart"),
        "{err}"
    );
    assert!(bytes.is_empty());
}

#[test]
fn stl_edge_contact_checks_separate_bodies_in_the_same_file() {
    let cube = build(&cuboid(10., 10., 10.));
    let first = placement_matrix([75000.; 3], [0.; 3]);
    let export = |second, bytes: &mut Vec<u8>| {
        write_stl(
            &[(&cube, first), (&cube, placement_matrix(second, [0.; 3]))],
            bytes,
        )
    };
    let mut bytes = Vec::new();
    let error = export([75010.0001, 75000., 75000.], &mut bytes).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("too far from the origin for STL"),
        "{error}"
    );
    assert!(bytes.is_empty());
    export([75010., 75010., 75000.], &mut bytes).unwrap();
    assert_eq!(stl_count(&bytes), 24);
}

#[test]
fn stl_edge_contact_keeps_a_local_gap_in_the_source_comparison() {
    // Adding this placement even in f64 would hide the gap in the reference.
    let mesh = stl_contact_cubes(&[[0.; 3], [10.0000000000001, 0., 0.]]);
    let mut bytes = Vec::new();
    let error = write_stl(&[(&mesh, placement_matrix([75000.; 3], [0.; 3]))], &mut bytes).unwrap_err();
    assert!(error.to_string().contains("too far from the origin for STL"), "{error}");
    assert!(bytes.is_empty());
}

#[test]
fn stl_gap_to_an_inset_face_is_preserved_or_refused() {
    let big = build(&cuboid(10., 10., 10.));
    let small = build(&cuboid(8., 8., 8.));
    let export = |x, gap, y, turn, bytes: &mut Vec<u8>| {
        write_stl(&[
            (&big, placement_matrix([x, 0., 0.], [0.; 3])),
            (&small, placement_matrix([x + 9. + gap, y, 0.], [turn, 0., 0.])),
        ], bytes)
    };
    let gap_in_file = |bytes: &[u8]| {
        assert_eq!(stl_count(bytes), 24);
        let xs = |body| bytes[84 + body * 600..84 + (body + 1) * 600].chunks_exact(50)
            .flat_map(|record| [12, 24, 36].map(|i| stl_vector(&record[i..])[0]));
        xs(1usize).fold(f32::INFINITY, f32::min) - xs(0usize).fold(f32::NEG_INFINITY, f32::max)
    };
    for (x, gap) in [(0., 0.002), (75000., 0.02)] {
        let mut bytes = Vec::new();
        export(x, gap, 0., 0., &mut bytes).unwrap();
        assert!(gap_in_file(&bytes) > 0.0019);
    }
    // Disjoint faces in the same rounded plane and already touching inset faces are valid.
    for (gap, y) in [(0.002, 12.), (0., 0.)] {
        export(75000., gap, y, 0., &mut Vec::new()).unwrap();
    }
    // Containment, partial overlap, and crossing face edges without a common vertex.
    for (y, turn) in [(0., 0.), (7., 0.), (0., 45.)] {
        let mut bytes = Vec::new();
        let result = export(75000., 0.002, y, turn, &mut bytes);
        assert!(result.is_err(), "accepted a serialized gap of {} mm", gap_in_file(&bytes));
        assert!(result.unwrap_err().to_string().contains("too far from the origin"));
        assert!(bytes.is_empty());
    }
}

#[test]
fn stl_gap_from_a_face_to_a_tilted_edge_in_one_body() {
    let mut mesh = makepad_csg_mesh::mesh::make_unit_cube();
    for p in &mut mesh.vertices {
        *p = *p * 10.;
    }
    let mut small = makepad_csg_mesh::mesh::make_unit_cube();
    let c = std::f64::consts::FRAC_1_SQRT_2;
    for p in &mut small.vertices {
        let (x, y) = (p.x * 8., p.y * 8.);
        p.x = 5. + 8. * c + 0.002 + (x - y) * c;
        p.y = (x + y) * c;
        p.z *= 8.;
    }
    let offset = mesh.vertices.len() as u32;
    mesh.vertices.extend(small.vertices);
    mesh.triangles.extend(small.triangles.iter().map(|t| t.map(|i| i + offset)));
    let body = display_mesh(&mesh).unwrap();
    let mut bytes = Vec::new();
    let error = write_stl(&[(&body, placement_matrix([75000., 0., 0.], [0.; 3]))], &mut bytes).unwrap_err();
    assert!(error.to_string().contains("too far from the origin"), "{error}");
    assert!(bytes.is_empty());
    write_stl(&[(&body, placement_matrix([0.; 3], [0.; 3]))], &mut bytes).unwrap();
    assert_eq!(stl_count(&bytes), 24);
}

#[test]
fn stl_touching_boxes_survive_equivalent_quarter_turns() {
    let size = [10., 8., 60.];
    let left = build(&Solid::Box { size });
    let mut errors = Vec::new();
    for axis in 0..3 {
        for angle in [0., 90., 180., 270., 360.] {
            let mut rotation = [0.; 3];
            rotation[axis] = angle;
            let mut size = size;
            if angle == 90. || angle == 270. {
                size.swap((axis + 1) % 3, (axis + 2) % 3);
            }
            let right = build(&Solid::Box { size });
            for origin in [0., 75000.] {
                for dy in [0., 8.] {
                    let mut bytes = Vec::new();
                    let result = write_stl(&[
                        (&left, placement_matrix([origin; 3], [0.; 3])),
                        (&right, placement_matrix([origin + 10., origin + dy, origin], rotation)),
                    ], &mut bytes);
                    if let Err(error) = result {
                        errors.push((axis, angle, origin, dy, error.to_string()));
                        continue;
                    }
                    assert_eq!(stl_count(&bytes), 24);
                    // The two shells really share the requested face (4 corners) or edge (2).
                    let vertices = |body: usize| {
                        bytes[84 + body * 600..84 + (body + 1) * 600].chunks_exact(50)
                            .flat_map(|facet| [12, 24, 36].map(|i| stl_vector(&facet[i..]).map(f32::to_bits)))
                            .collect::<std::collections::HashSet<_>>()
                    };
                    assert_eq!(vertices(0).intersection(&vertices(1)).count(), if dy == 0. { 4 } else { 2 });
                }
            }
        }
    }
    assert!(errors.is_empty(), "{} of 60 contacts refused: {errors:?}", errors.len());
}

#[test]
fn stl_rotational_roundoff_does_not_hide_a_real_gap() {
    let body = build(&cuboid(10., 8., 60.));
    let mut bytes = Vec::new();
    // 1e-12 mm is much smaller than one STL step at x=5 but larger than
    // accumulated f64 rotation error on these 60 mm boxes.
    let result = write_stl(&[
        (&body, placement_matrix([0.; 3], [0.; 3])),
        (&body, placement_matrix([10. + 1e-12, 0., 0.], [360., 0., 0.])),
    ], &mut bytes);
    assert!(result.unwrap_err().to_string().contains("too far from the origin"));
    assert!(bytes.is_empty());
}

#[test]
fn stl_oblique_inset_faces_distinguish_contact_from_clearance() {
    let large = build(&cuboid(10., 10., 10.));
    let small = build(&cuboid(5., 5., 5.));
    // A 3:4:5 rotation gives oblique face planes with exactly representable
    // corners when the gap is zero. The two faces have different boundaries.
    let placement = |x: f64, along: f64| [
        [0.6, -0.8, 0., x + 0.6 * along],
        [0.8,  0.6, 0., x + 0.8 * along],
        [0.,   0.,  1., 0.],
    ];
    for (x, gap, succeeds) in [(0., 0.002, true), (75000., 0., true), (75000., 0.002, false)] {
        let mut bytes = Vec::new();
        let result = write_stl(&[(&large, placement(x, 0.)), (&small, placement(x, 7.5 + gap))], &mut bytes);
        if succeeds {
            result.unwrap();
            assert_eq!(stl_count(&bytes), 24);
        } else {
            assert!(result.unwrap_err().to_string().contains("too far from the origin"));
            assert!(bytes.is_empty());
        }
    }
    // The triangles' axis-aligned boxes overlap, but their coplanar corners miss.
    write_stl(&[
        (&large, placement_matrix([75000., 0., 0.], [0.; 3])),
        (&small, placement_matrix([75007.501, 8., 8.], [45., 0., 0.])),
    ], &mut Vec::new()).unwrap();
}

#[test]
fn stl_long_inset_faces_do_not_hide_a_gap_on_an_independent_axis() {
    let a = build(&cuboid(10., 10., 2e13));
    let b = build(&cuboid(8., 8., 1e13));
    let mut bytes = Vec::new();
    let result = write_stl(&[
        (&a, placement_matrix([75000., 0., 0.], [0.; 3])),
        (&b, placement_matrix([75009.002, 0., 0.], [360., 0., 0.])),
    ], &mut bytes);
    assert!(result.unwrap_err().to_string().contains("too far from the origin"));
    assert!(bytes.is_empty());
}

#[test]
fn combination_notices_distinguish_a_cavity_a_gap_a_touch_and_a_redundant_tool() {
    let stock = Solid::Box { size:[20.;3] };
    let cube = |x| Solid::Placed { solid: Box::new(Solid::Box { size:[4.;3] }), position:[x,0.,0.], rotation:[0.;3] };
    for mut engine in [MeshEngine::mesh_only(),MeshEngine::new()] {
        for (mode,tools,no_effect,apart) in [
            (BoolMode::Difference,vec![cube(30.)],Some(0),false),
            (BoolMode::Difference,vec![cube(0.)],None,false),
            (BoolMode::Union,vec![cube(12.)],None,false),
            (BoolMode::Union,vec![cube(13.)],None,true),
            (BoolMode::Union,vec![cube(11.),cube(0.)],Some(1),false),
        ] {
            let solid=Solid::Boolean { mode,a:Box::new(stock.clone()),tools };
            let mesh=engine.build(&solid).unwrap();
            let report=mesh.combination.unwrap();
            assert_eq!((report.unchanged_tool,report.separate_pieces),(no_effect,apart),"{solid:?}");
        }
    }
}

// Review E, S1: a part that was already in two pieces. Only a piece the tools add is reported.
#[test]
fn a_part_already_in_two_pieces_is_reported_apart_only_for_a_piece_the_tools_add() {
    let stock = Solid::Boolean { mode: BoolMode::Union, a: Box::new(Solid::Box { size: [20.; 3] }),
        tools: vec![placed(Solid::Box { size: [20.; 3] }, [100., 0., 0.], [0.; 3])] };
    let cube = |x, y| placed(Solid::Box { size: [4.; 3] }, [x, y, 0.], [0.; 3]);
    for mut engine in [MeshEngine::mesh_only(), MeshEngine::new()] {
        assert!(engine.build(&stock).unwrap().combination.unwrap().separate_pieces);
        for (tools, apart) in [
            (vec![cube(0., 12.)], false),
            (vec![cube(0., 12.), cube(100., 12.)], false),
            (vec![cube(0., 11.)], false),
            (vec![cube(0., 12.), cube(50., 0.)], true),
            (vec![cube(50., 0.)], true),
        ] {
            let solid = Solid::Boolean { mode: BoolMode::Union, a: Box::new(stock.clone()), tools };
            let report = engine.build(&solid).unwrap().combination.unwrap();
            assert_eq!(report.separate_pieces, apart, "{solid:?}");
        }
    }
}

#[test]
fn non_plane_flat_face_uses_measured_trim_gap_and_falls_back_to_assumed_fit() {
    use std::collections::{HashMap, HashSet};
    let make_face = |id| makepad_csg_graph::BrepEntity {
        id,
        kind: "plane",
        size: 100.,
        at: [0., 0., 10.],
        normal: Some([0., 0., 1.]),
        convex: false,
        smooth: false,
        radius: None,
        names: Vec::new(),
        faces: Vec::new(),
        points: Vec::new(),
    };
    let edge = makepad_csg_graph::BrepEntity {
        id: 1,
        kind: "line",
        size: 50.,
        at: [0., 0., 10.],
        normal: None,
        convex: true,
        smooth: false,
        radius: None,
        names: Vec::new(),
        faces: vec![10, 20],
        points: vec![[0., 0., 10.], [50., 0., 10.]],
    };
    let faces = vec![make_face(10), make_face(20)];
    let bounds = [[0., 0., 0.], [50., 50., 10.]]; // middle.z = 5, reach = 5
    let cyls = HashMap::new();

    // True kernel planes: straight line carries zero fitted trim error.
    let f0 = crate::digits::fitted_trims(&[edge.clone()], &faces, &cyls, &HashSet::new(), &HashMap::new(), bounds);
    assert_eq!(f0.area, 0.);
    assert_eq!(f0.volume, 0.);

    // Face 10 held as non-plane flat face with measured trim gap 3e-6 mm.
    let non_plane: HashSet<u32> = [10].into_iter().collect();
    let measured: HashMap<(u32, u32), Option<f64>> = [((1, 10), Some(3e-6))].into_iter().collect();
    let f1 = crate::digits::fitted_trims(&[edge.clone()], &faces, &cyls, &non_plane, &measured, bounds);
    assert!((f1.area - 50. * 3e-6).abs() < 1e-15);
    assert!((f1.volume - 50. * 3e-6 * 5.).abs() < 1e-15);

    // Same non-plane flat face when trim gap is unmeasured (None): falls back to ASSUMED_FIT.
    let unmeasured: HashMap<(u32, u32), Option<f64>> = [((1, 10), None)].into_iter().collect();
    let f2 = crate::digits::fitted_trims(&[edge], &faces, &cyls, &non_plane, &unmeasured, bounds);
    assert!((f2.area - 50. * crate::digits::ASSUMED_FIT).abs() < 1e-15);
    assert!((f2.volume - 50. * crate::digits::ASSUMED_FIT * 5.).abs() < 1e-15);
}
