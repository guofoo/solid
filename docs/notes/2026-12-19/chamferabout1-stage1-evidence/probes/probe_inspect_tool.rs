use solid_engine::{Engine, MeshEngine, Solid};
use makepad_csg_cad as cad;

fn eval_stock(solid: &Solid) -> makepad_csg_mesh::TriMesh {
    let mut eng = MeshEngine::mesh_only();
    let m = eng.build(solid).unwrap();
    let mut tm = makepad_csg_mesh::TriMesh::new();
    for p in &m.positions {
        tm.add_vertex(makepad_csg_math::dvec3(p[0] as f64, p[1] as f64, p[2] as f64));
    }
    for tri in m.indices.chunks_exact(3) {
        tm.add_triangle(tri[0], tri[1], tri[2]);
    }
    tm
}

fn main() {
    for (r, sizes) in [(1.0, vec![0.5, 1.0, 1.5]), (2.0, vec![1.0, 2.0, 3.0]), (3.0, vec![1.5, 3.0, 4.0]), (5.0, vec![2.0, 5.0, 6.0])] {
        let cube = Solid::Placed {
            solid: Box::new(Solid::Box { size: [20., 20., 20.] }),
            position: [10., 10., 10.],
            rotation: [0., 0., 0.],
        };
        let fil = Solid::Fillet { solid: Box::new(cube), radius: r, edges: vec![[10., 0., 20.]] };
        let tm = eval_stock(&fil);
        let chains = cad::feature_edges(&tm, 30.0);
        println!("=== cube_fillet_R{r}: {} chains ===", chains.len());
        for (ci, c) in chains.iter().enumerate() {
            // Find chain on x=20 plane with len > 30
            if c.length() > 30.0 && c.points[0].x > 19.9 {
                println!("  CHAIN #{ci}: shape={:?} pts={} len={:.4} closed={} concave={} bend_deg={:.2}",
                    c.shape, c.points.len(), c.length(), c.closed, c.concave, c.bend_deg);
                for &s in &sizes {
                    let tol = cad::Tolerance::default();
                    match cad::edge_tool(c, cad::EdgeOp::Chamfer(s), &tol) {
                        Ok((tool, _)) => {
                            let bb = tool.bounding_box();
                            let v = makepad_csg_mesh::volume::mesh_volume(&tool);
                            let mut open_edges = 0usize;
                            let mut edge_cnt = std::collections::HashMap::<(u32,u32), i32>::new();
                            for t in &tool.triangles {
                                for (a,b) in [(t[0],t[1]),(t[1],t[2]),(t[2],t[0])] {
                                    let k = if a < b { (a,b) } else { (b,a) };
                                    *edge_cnt.entry(k).or_insert(0) += if a < b { 1 } else { -1 };
                                }
                            }
                            for &v in edge_cnt.values() { if v != 0 { open_edges += 1; } }
                            println!("    edge_tool(s={s}): tris={} vol={:.4} open_edges={} bb=({:.2},{:.2},{:.2})..({:.2},{:.2},{:.2})",
                                tool.triangles.len(), v, open_edges, bb.min.x, bb.min.y, bb.min.z, bb.max.x, bb.max.y, bb.max.z);
                        }
                        Err(e) => println!("    edge_tool(s={s}): ERR {e}"),
                    }
                }
            }
        }
        // Inspect the actual result of cube_fillet_R2 s=2: find EVERY face of the result mesh!
        if r == 2.0 {
            let mut eng = MeshEngine::mesh_only();
            let ch = Solid::Chamfer { solid: Box::new(fil.clone()), size: 2.0, edges: vec![[20., 10., 20.]] };
            let m = eng.build(&ch).unwrap();
            println!("  R=2 s=2 RESULT FACES ({}):", m.face_info.len());
            for (fi, fi_info) in m.face_info.iter().enumerate() {
                println!("    face #{fi}: area={:.4} mid=({:.3},{:.3},{:.3}) normal={:?}",
                    fi_info.area, fi_info.middle[0], fi_info.middle[1], fi_info.middle[2], fi_info.normal);
            }
            // Also check vertices with x in (17.5, 20.0) and y in (0, 5) and z in (15, 20)
            let mut special_tris = 0;
            let mut s_lo = [f64::INFINITY; 3];
            let mut s_hi = [f64::NEG_INFINITY; 3];
            for (fi, [a, b, c]) in m.face_triangles() {
                // check if triangle is not on x=0,x=20,y=0,y=20,z=0,z=20
                let on_box = [a,b,c].iter().all(|p| (p[0]-0.).abs()<1e-4)
                    || [a,b,c].iter().all(|p| (p[0]-20.).abs()<1e-4)
                    || [a,b,c].iter().all(|p| (p[1]-0.).abs()<1e-4)
                    || [a,b,c].iter().all(|p| (p[1]-20.).abs()<1e-4)
                    || [a,b,c].iter().all(|p| (p[2]-0.).abs()<1e-4)
                    || [a,b,c].iter().all(|p| (p[2]-20.).abs()<1e-4);
                if !on_box {
                    // Check if on fillet cylinder (y-2)^2 + (z-18)^2 = 4
                    let on_fil = [a,b,c].iter().all(|p| (((p[1]-2.).hypot(p[2]-18.)) - 2.).abs() < 0.05);
                    if !on_fil {
                        special_tris += 1;
                        for p in [a,b,c] {
                            for k in 0..3 { s_lo[k]=s_lo[k].min(p[k]); s_hi[k]=s_hi[k].max(p[k]); }
                        }
                        if special_tris <= 12 {
                            println!("    EXTRA TRI face={fi}: ({:.3},{:.3},{:.3}) ({:.3},{:.3},{:.3}) ({:.3},{:.3},{:.3})",
                                a[0],a[1],a[2], b[0],b[1],b[2], c[0],c[1],c[2]);
                        }
                    }
                }
            }
            println!("  R=2 s=2 extra (non-box, non-fillet) tris={special_tris} bb=({:.3},{:.3},{:.3})..({:.3},{:.3},{:.3})",
                s_lo[0],s_lo[1],s_lo[2], s_hi[0],s_hi[1],s_hi[2]);
        }
    }
}
