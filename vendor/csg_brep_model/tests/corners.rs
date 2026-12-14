//! A bevel's plane has no pole. A cone ending in a point still needs both ends of the seam.
use makepad_csg_brep_model::ops::{self, BoolMode};
use makepad_csg_brep_model::profile::Frame;
use makepad_csg_brep_model::{guarded, new_kernel, query, stack_size, tessellate, BrepError, CancelToken, TessOptions};
use makepad_csg_cad::{Shape, Sketch};

fn run(f: impl FnOnce() -> Result<(), BrepError> + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(stack_size())
        .spawn(move || guarded(stack_size(), &CancelToken::new(), None, f).unwrap())
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn bevel_reaches_the_conical_loft() {
    run(|| {
        let mut k = new_kernel();
        let xy = |z| Frame { origin: [0., 0., z], u: [1., 0., 0.], v: [0., 1., 0.] };
        let base = Sketch::new(vec![Shape::Rect { center: [0., 0.], size: [100., 40.], corner: 0., chamfer: 0. }]);
        let block = ops::extrude(&mut k, &base, &xy(0.), [0., 0., 1.], 20.)?;
        let sections =
            [(0., 6.), (30., 4.5)].map(|(z, r)| (Sketch::new(vec![Shape::Circle { center: [0., -20.], r }]), xy(z)));
        let mut tool = ops::loft(&mut k, &sections, 1)?;
        ops::place(&mut k, &mut tool, [0., 0., -5.], [0.; 3])?;
        let mut body = ops::boolean(&mut k, BoolMode::Difference, block, tool)?;
        let edge = query::edges(&k, &mut body)?
            .into_iter()
            .find(|e| e.mid.iter().zip([27.375, -20., 20.]).all(|(a, b)| (a - b).abs() < 1e-6))
            .expect("right piece of the top front edge");
        ops::chamfer(&mut k, &mut body, &[edge.id], 1.)?;
        let faces = query::faces(&k, &mut body)?;
        assert_eq!(faces.len(), 9);
        let bevel = faces.iter().find(|f| f.normal.is_some_and(|n| n[1] < -0.7 && n[2] > 0.7)).unwrap();
        // The 45-degree plane runs from the cone to x=50. Only the block's right end faces +X.
        assert_eq!(faces.iter().filter(|f| f.normal.is_some_and(|n| n[0] > 0.999999)).count(), 1);
        let t = tessellate(&k, &mut body, &TessOptions { chord: 0.001, ..TessOptions::default() })?;
        let mut area = 0.;
        let mut start = f64::INFINITY;
        for (i, &face) in t.tri_face.iter().enumerate() {
            let (a, b, c) = t.mesh.triangle_vertices(i);
            assert!(![a, b, c].iter().all(|p| (p.x - 4.75).abs() < 1e-6), "flat cap at the cone");
            if face == bevel.id.index() as u32 {
                area += (b - a).cross(c - a).length() / 2.;
                start = start.min(a.x).min(b.x).min(c.x);
            }
        }
        // At depth 1-u the cut radius is 4.75 + (1-u)/20. Integrate the remaining
        // length to x=50 along the bevel (see the model's chamferend table).
        assert!((bevel.area - 64.007633321).abs() < 1e-6);
        assert!((start - (4.75_f64.powi(2) - 1.).sqrt()).abs() < 1e-6);
        assert!((area - bevel.area).abs() < 0.001, "mesh {area}, solid {}", bevel.area);
        Ok(())
    });
}

#[test]
fn the_inward_offset_of_a_cone_keeps_its_pole() {
    run(|| {
        let mut k = new_kernel();
        let mut cone = ops::make_cone(&mut k, 10., 0., 20.)?;
        let mut inner = ops::offset(&mut k, &mut cone, -1.)?;
        // The base rises 1 and the tip descends sqrt(5) along the axis. The slope stays 1/2.
        let height = 19. - 5_f64.sqrt();
        let volume = std::f64::consts::PI * height.powi(3) / 12.;
        let t = tessellate(&k, &mut inner, &TessOptions { chord: 0.005, ..TessOptions::default() })?;
        let built = makepad_csg_mesh::volume::mesh_volume(&t.mesh);
        assert!((query::volume_area(&k, &mut inner, 1e-9)?.0 - volume).abs() < 1e-6);
        assert!((built - volume).abs() < 0.001 * volume, "mesh {built}, cone {volume}");
        Ok(())
    });
}
