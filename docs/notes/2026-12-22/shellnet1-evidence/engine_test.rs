
/// Distance back to the three stock supports on the inside bevel,
/// including both its junctions. The leg shrinks to 0.3284 mm.
fn check_post_wall(mesh: &Mesh, x: f64, y: f64) {
    let mut low = f64::INFINITY;
    let mut high = 0f64;
    let mut ends = [false; 2];
    for (_, tri) in mesh.face_triangles() {
        for p in tri {
            let r = (p[0] - x).hypot(p[1] - y);
            let z = p[2];
            if r > 9.5 && r < 10.1 && z > 17.5 && z < 18.1 {
                let wall = (12. - r).min(20. - z).min((30.5 - r - z) / SQRT_2);
                low = low.min(wall);
                high = high.max(wall);
                ends[0] |= (r - 10.).abs() < 1e-6;
                ends[1] |= (z - 18.).abs() < 1e-6;
            }
        }
    }
    eprintln!("WALL\t{x}\t{y}\t{low}\t{high}\t{ends:?}");
    assert!(ends == [true; 2] && low >= 2. - 1e-6 && high <= 2. + 1e-6, "({x},{y}) bevel {ends:?}, wall {low}..{high}");
}

#[test]
fn the_stored_bevel_net_keeps_the_far_posts_and_their_walls() {
    use Want::*;
    let (volume, area) = hand(Stock::Chamfer2);
    // The seven gains of review CQ's fourth read, its fourth witness,
    // and the two other directions through the distance refusal.
    let gains = [(250_000., 0.), (0., 200_000.), (0., 225_000.), (130_000., 130_000.)];
    let places = [262_144., 262_160., 500_000., 3_500_000., 4e6, 2e7];
    let rows = gains.into_iter().map(|(x,y)| (x,y,Exact)).chain(places.into_iter().flat_map(|p| {
        let along_y = match p {
            4e6 => AtSize(TRIANGLE_CHECK),
            2e7 => AtSize(NOT_VERIFIED),
            _ => Exact,
        };
        let along_x = match p {
            3_500_000. | 2e7 => AtSize(NOT_VERIFIED),
            _ => AtSize(UNPROVED),
        };
        let diagonal = if p == 2e7 { AtSize(NO_OFFSET) } else { AtSize(NOT_VERIFIED) };
        [(0., p, along_y), (p, 0., along_x), (p, p, diagonal)]
    }));
    for (x, y, expected) in rows {
        let m = MeshEngine::new().build_within(&post_at(x, y), Duration::from_secs(120)).unwrap();
        if m.exact {
            assert_eq!(expected, Exact, "({x},{y})");
            let doubt = 1e-6 + 4. * U * x.hypot(y) * area;
            assert!((m.volume-volume).abs() <= doubt && (m.area-area).abs() <= doubt, "({x},{y}) {} / {}",m.volume,m.area);
            check_post_wall(&m, x, y);
        } else {
            let AtSize(reason) = expected else { panic!("({x},{y}) lost exact: {:?}",m.approximation_reason()) };
            assert_eq!(m.approximation_reason().map(reason_of), Some((reason, true)), "({x},{y})");
            let (v,a)=(m.shown_volume(0.),m.shown_area(0.));
            assert!((v.value-volume).abs() <= v.error && (a.value-area).abs() <= a.error,"({x},{y}) {v:?} / {a:?}");
        }
    }
}
