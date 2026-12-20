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
        walls
            .vertices
            .extend(inner.vertices.iter().map(|p| *p + shift));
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

// N-440. Same positions and orientations, every vertex permutation.
#[test]
fn closure_belongs_to_the_triangles() {
    fn visit(m: &TriMesh, ids: &mut [u32], at: usize, expected: bool) -> usize {
        if at < ids.len() {
            let mut wrong = 0;
            for j in at..ids.len() {
                ids.swap(j, at);
                wrong += visit(m, ids, at + 1, expected);
                ids.swap(j, at);
            }
            return wrong;
        }
        let mut copy = m.clone();
        for (old, &new) in ids.iter().enumerate() {
            copy.vertices[new as usize] = m.vertices[old];
        }
        for tri in &mut copy.triangles {
            *tri = tri.map(|i| ids[i as usize]);
        }
        let mut wrong = 0;
        for _ in 0..copy.triangles.len() {
            for _ in 0..2 {
                wrong += usize::from(closed(&copy) != expected);
                copy.triangles.reverse();
            }
            copy.triangles.rotate_left(1);
        }
        wrong
    }
    let mut bad = vec![];
    for k in [0.01, 1., 100., 1000., 4000.] {
        let r = k * 5e-9;
        let mut chain = tetra(k);
        chain
            .vertices
            .extend([dvec3(-0.8 * r, 0., 0.), dvec3(0.8 * r, 0., 0.)]);
        chain.triangles[1][0] = 4;
        chain.triangles[3][0] = 5;
        let mut slit = tetra(k);
        slit.vertices.push(dvec3(0.99 * r, 0., 0.));
        slit.triangles[0][0] = 4;
        let mut short = tetra(k);
        short.vertices[2].x = 0.02 * r;
        short.vertices.push(dvec3(0., 0., k + 0.02 * r));
        short.triangles[0][2] = 4;
        let mut split = tetra(k);
        split.vertices.push(dvec3(0., 0., k / 2.));
        split.triangles[0] = [0, 2, 4];
        split.triangles.push([4, 2, 1]);
        for (name, m, expected) in [
            ("1.6 reaches", chain, false),
            ("slit", slit, true),
            ("short edge", short, true),
            ("T", split, true),
        ] {
            let mut ids: Vec<_> = (0..m.vertices.len() as u32).collect();
            let wrong = visit(&m, &mut ids, 0, expected);
            if wrong > 0 {
                bad.push((name, k, wrong))
            }
        }
    }
    assert!(bad.is_empty(), "mesh, scale, wrong orders: {bad:?}");
}

// N-473. A triangle whose corners meet at one position is not on the display: closure is
// asked of the triangles the display keeps. Review BU's weld probes still fail with one
// added, and a closed skin with one added stays closed.
#[test]
fn closure_is_asked_of_the_kept_triangles() {
    let mut bad = vec![];
    for k in [0.01, 1., 100., 1000., 4000.] {
        let r = k * 5e-9;
        for (name, expected) in [
            ("closed", true),
            ("T", true),
            ("missing triangle", false),
            ("gapped T", false),
            ("reversed face", false),
            ("fin", false),
            ("open third sheet", false),
            ("duplicate", false),
        ] {
            let mut m = tetra(k);
            match name {
                "missing triangle" => { m.triangles.pop(); }
                "T" | "gapped T" => {
                    let gap = if name == "T" { 0. } else { 1.1 * r };
                    m.vertices.push(dvec3(0., gap, 0.5 * k));
                    m.triangles[0] = [0, 2, 4];
                    m.triangles.push([4, 2, 1]);
                }
                "reversed face" => m.triangles[0].swap(1, 2),
                "fin" => {
                    m.vertices.push(dvec3(-k, 0., 0.));
                    m.triangles.push([0, 1, 4]);
                }
                "open third sheet" => {
                    m.vertices.extend([dvec3(-k, 0., 0.), dvec3(0., -k, 0.)]);
                    m.triangles.extend([[0, 4, 1], [0, 1, 5], [1, 4, 5], [0, 5, 4]]);
                    m.vertices.extend([dvec3(-k, 2. * k, 0.), dvec3(-2. * k, k, 0.)]);
                    m.triangles.extend([[0, 6, 1], [0, 1, 7], [1, 6, 7]]);
                }
                "duplicate" => m.triangles.push(m.triangles[0]),
                _ => {}
            }
            if closed(&m) != expected {
                bad.push(format!("{name} at {k}: closed {}", !expected));
            }
            // A collapsed triangle, as the Boolean returned at flat_3K500100T0.05 ([65, 82, 65]),
            // by index and by a second index at the same position.
            let mut collapsed = m.clone();
            collapsed.triangles.insert(1, [1, 2, 1]);
            let twin = collapsed.vertices.len() as u32;
            collapsed.vertices.push(collapsed.vertices[3]);
            collapsed.triangles.push([3, 0, twin]);
            if closed(&collapsed) != expected {
                bad.push(format!("{name} with collapsed triangles at {k}: closed {}", !expected));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn wall_range_includes_both_endpoints() {
    let block = Solid::Box { size: [300000.; 3] };
    for wall in [0.05, 100000.] {
        check_cavity(&block, wall, &[]).unwrap();
    }
}

#[test]
fn a_rounding_difference_from_the_stock_is_not_a_cavity() {
    let stock = tetra(100.);
    let copy = tetra(100_f64.next_down());
    assert!(closed(&copy));
    assert!(check_volume(&stock, &copy).is_err());
}
