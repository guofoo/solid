//! BU. Exact reverses win even next to a seam that needs a weld.
use super::*;
use makepad_csg_math::dvec3;

fn tetra(k: f64) -> TriMesh {
    let mut m = TriMesh::new();
    m.vertices = vec![
        dvec3(0., 0., 0.),
        dvec3(0., 0., k),
        dvec3(k, 0., 0.),
        dvec3(0., k, 0.),
    ];
    m.triangles = vec![[0, 2, 1], [0, 1, 3], [1, 2, 3], [0, 3, 2]];
    m
}

#[test]
fn seams_have_the_same_reach_at_every_scale() {
    let mut errors = Vec::new();
    for k in [0.01, 1., 100.] {
        for (fraction, expected) in [(4e-9, true), (6e-9, false)] {
            let mut m = tetra(k);
            m.vertices.push(dvec3(fraction * k, 0., 0.));
            m.triangles[0][0] = 4;
            if closed(&m) != expected {
                errors.push((k, fraction, expected));
            }
        }
    }
    assert!(
        errors.is_empty(),
        "(scale, seam/span, expected closed) {errors:?}"
    );
}

#[test]
fn short_paired_edges_are_preserved_even_with_an_unmatched_seam() {
    for k in [0.01, 1., 100.] {
        let mut m = tetra(k);
        m.vertices[2].x = 1e-10 * k;
        assert!(closed(&m), "paired edge at {k}");
        m.vertices.push(dvec3(0., 0., k * (1. + 1e-10)));
        m.triangles[0][2] = 4;
        assert!(closed(&m), "paired edge with seam at {k}");

        // Two entire skins closer than the weld reach. Welding first
        // makes their four paired faces look like a doubled tetrahedron.
        let mut walls = tetra(k);
        let shift = dvec3(1., 1., 1.) * (k * 5e-10);
        let inner = tetra(k * (1. - 3e-9));
        walls.vertices.extend(inner.vertices.iter().map(|p| *p + shift));
        for [a, b, c] in inner.triangles {
            walls.triangles.push([a + 4, c + 4, b + 4]);
        }
        assert!(closed(&walls), "paired edge on neighbouring skins at {k}");
    }
}

#[test]
fn split_edge_is_sealed_only_if_the_opposing_segments_cover_it() {
    for k in [0.01, 1., 100.] {
        let mut m = tetra(k);
        m.vertices.push(dvec3(0., 0., 0.5 * k));
        m.triangles[0] = [0, 2, 4];
        m.triangles.push([4, 2, 1]);
        assert!(closed(&m), "sealed T at {k}");
        m.vertices[4].y = k * 1e-5;
        assert!(!closed(&m), "gap at {k}");
        m.vertices[4].y = 0.;
        m.triangles.pop();
        assert!(!closed(&m), "missing triangle at {k}");
    }
}

#[test]
fn pairing_does_not_establish_positive_material() {
    let stock = tetra(2.);
    let mut m = tetra(1.);
    assert!(check_volume(&stock, &m).is_ok());
    for tri in &mut m.triangles {
        tri.swap(1, 2);
    }
    assert!(closed(&m) && check_volume(&stock, &m).is_err());
    m.triangles = vec![[0, 2, 1], [0, 1, 2]];
    assert!(closed(&m) && check_volume(&stock, &m).is_err());
    let mut doubled = tetra(1.);
    doubled.triangles.extend(doubled.triangles.clone());
    assert!(!closed(&doubled));
}
