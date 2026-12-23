//! A step at a sloping wall has four faces at one corner. Their inward
//! offsets meet at two triple points, joined by a new edge (Solid N-717).
use super::p2::{shell_brep_simple, OffsetOptions, ShellOptions};
use crate::boolean::api_brep::boolean_union;
use crate::curve::curve::Curve;
use crate::geom::attribute::{AttributeStore, ObjectKey};
use crate::kernel::{Kernel, UpstreamFixes};
use crate::mass::integrator::properties::{brep_volume, face_area, PropertyAttributes};
use crate::math::Vec3;
use crate::primitive::api_curves::create_line_segment;
use crate::primitive::api_primitives::create_box;
use crate::sweep::api_brep::create_linear_sweep;
use crate::topology::{brep::p1, edgeuse::p1 as eu, face, loopuse, Brep, FaceId};

fn stock(k: &mut Kernel) -> Brep {
    let points =
        [(-80., 0.), (80., 0.), (70., 40.), (-80., 40.)].map(|(x, z)| Vec3::new(x, -70., z));
    let curves: Vec<Curve> = (0..4)
        .map(|i| {
            create_line_segment(points[i], points[(i + 1) % 4])
                .unwrap()
                .into()
        })
        .collect();
    let profile: Vec<_> = curves.iter().map(Some).collect();
    let base = create_linear_sweep(k, &profile, Vec3::Y, 140., true).unwrap();
    let step = create_box(k, Vec3::new(-80., 0., 40.), 150., 70., 12.).unwrap();
    boolean_union(k, base, step).unwrap()
}

fn corners(body: &Brep, f: FaceId) -> Vec<Vec3> {
    face::p4::vertices(body, f, None, false, None)
        .unwrap()
        .into_iter()
        .map(|v| body.vertex(v).unwrap().point)
        .collect()
}

// All edges are straight. Sum the signed triangle fan of each material
// loop separately so holes subtract and concave loops cancel their overlap.
fn triangle_volume(body: &Brep) -> f64 {
    let mut six = 0.;
    for f in p1::faces(body, None).unwrap() {
        let up = face::p2::upward_faceuse(body, f).unwrap().unwrap();
        let region = eu::faceuse_region(body, up).unwrap().unwrap();
        let material = if body.region(region).unwrap().is_void() != 0 {
            body.faceuse(up).unwrap().mate.unwrap()
        } else {
            up
        };
        for lu in eu::faceuse_loopuses(body, material, false, None).unwrap() {
            let points: Vec<_> = loopuse::vertices(body, lu, None)
                .unwrap()
                .into_iter()
                .map(|v| body.vertex(v.unwrap()).unwrap().point)
                .collect();
            for pair in points[1..].windows(2) {
                six += points[0].dot(pair[0].cross(pair[1]));
            }
        }
    }
    six.abs() / 6.
}

#[test]
fn inset_step_has_both_triple_points() {
    assert!(!UpstreamFixes::default().offset_close_inset_loop_gaps);
    let mut k = Kernel::default();
    k.fixes = UpstreamFixes::all();
    let part = stock(&mut k);
    assert_eq!(p1::num_faces(&part), 9);
    let floor: Vec<_> = p1::faces(&part, None)
        .unwrap()
        .into_iter()
        .filter(|&f| corners(&part, f).iter().all(|p| p.z.abs() < 1e-8))
        .collect();
    assert_eq!(floor.len(), 1);
    let t = 0.05;
    let mut body = shell_brep_simple(
        &mut k,
        &part,
        ShellOptions {
            offset: OffsetOptions {
                distance: -t,
                extend_convex_edges: true,
                merge_results: true,
            },
            ..ShellOptions::default()
        },
        &floor,
    )
    .unwrap();

    // x + z/4 = 80 - s*t meets z = 40-t and x = 70-t on y = t.
    let s = 1_f64.hypot(0.25);
    let deck = 40. - t;
    let lower = Vec3::new(80. - s * t - deck / 4., t, deck);
    let upper = Vec3::new(70. - t, t, 40. - 4. * (s - 1.) * t);
    let mut uses = [0; 2];
    let mut shared = 0;
    let faces = p1::faces(&body, None).unwrap();
    for &f in &faces {
        let points = corners(&body, f);
        let has = [lower, upper].map(|q| points.iter().any(|p| p.distance(q) < 1e-7));
        for i in 0..2 {
            uses[i] += usize::from(has[i]);
        }
        if has == [true, true] {
            shared += 1;
        }
    }
    assert_eq!(
        (uses, shared),
        ([3, 3], 2),
        "both triples must bound the new edge"
    );

    // The inner solid is a trapezoidal prism plus a rectangular step
    // and the small triangular strip between the two triple points.
    let left = -80. + t;
    let depth = 140. - 2. * t;
    let run = 70. - 2. * t;
    let bottom = 80. - s * t - left;
    let shoulder = lower.x - left;
    let cap = upper.x - left;
    let rise = upper.z - deck;
    let end = (bottom + shoulder) * deck / 2.;
    let step = cap * 12. + (shoulder - cap) * rise / 2.;
    let expected = (160. + 150.) * 20. * 140. + 150. * 70. * 12. - end * depth - step * run;
    let attrs = PropertyAttributes {
        store: &AttributeStore::default(),
        key_of: &|_| ObjectKey(0),
    };
    let volume = brep_volume(&k, &mut body, 1e-9, &attrs).unwrap();
    let triangles = triangle_volume(&body);
    for v in [volume, triangles] {
        assert!(
            (v - expected).abs() < 1e-6,
            "volume {v}, expected {expected}"
        );
    }

    // Select each inner face by plane, independently of the kernel's order.
    for (normal, offset, area) in [
        (Vec3::X, left, depth * deck + 12. * run),
        (Vec3::Z, 52. - t, cap * run),
        (Vec3::X, upper.x, (12. - rise) * run),
        (
            Vec3::new(1., 0., 0.25),
            80. - s * t,
            s * (deck * depth + rise * run),
        ),
        (Vec3::Y, t, step),
        (Vec3::Z, deck, shoulder * (depth - run)),
        (Vec3::Y, -70. + t, end),
        (Vec3::Y, 70. - t, end + step),
    ] {
        let matches: Vec<_> = faces
            .iter()
            .copied()
            .filter(|&f| {
                corners(&body, f)
                    .iter()
                    .all(|p| (p.dot(normal) - offset).abs() < 1e-7)
            })
            .collect();
        assert_eq!(matches.len(), 1, "plane {normal:?} at {offset}");
        let measured = face_area(&k, &mut body, matches[0], 1e-9).unwrap();
        assert!(
            (measured - area).abs() < 1e-6,
            "plane {normal:?} at {offset}: {measured} vs {area}"
        );
    }
}
