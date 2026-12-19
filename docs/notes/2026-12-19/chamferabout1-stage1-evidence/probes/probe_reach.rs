use solid_engine::{
    BoolMode, Engine, FacePick, MeshEngine, Outline, Plane, Profile, ProfileSection, Segment,
    SketchFrame, Solid, SweepPath, shown_step,
};
use std::fs::File;
use std::io::Write;
use std::time::Duration;

fn show_number(v: f64) -> String {
    if v.abs() < solid_engine::SMALLEST_LENGTH { return "0".into(); }
    let text = if v.abs() < 0.0005 { format!("{v:.6}") } else { format!("{v:.3}") };
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

fn cube_at(x: f64, y: f64, z: f64, w: f64, h: f64, d: f64) -> Solid {
    Solid::Placed {
        solid: Box::new(Solid::Box { size: [w, h, d] }),
        position: [x, y, z],
        rotation: [0., 0., 0.],
    }
}

fn run_case(
    f: &mut File,
    eng: &mut MeshEngine,
    cat: &str,
    id: &str,
    code_loc: &str,
    expected_sentence: &str,
    example: &str,
    solid: &Solid,
) {
    let res = eng.build(solid);
    match res {
        Ok(m) => {
            let sv = m.shown_volume(0.);
            let step = shown_step(sv.error);
            let written = if m.exact {
                show_number(sv.shown())
            } else {
                format!("about {}", show_number(sv.shown()))
            };
            let why = m.approximation_reason().unwrap_or("none");
            println!("[{id}] exact={} raw={:.4} corr={:.4} err={:.4} written='{}' why={:?}",
                m.exact, m.volume, sv.value, sv.error, written, why);
            writeln!(f, "{cat}\t{id}\t{code_loc}\t{expected_sentence}\t{example}\t{}\t{:.6}\t{:.6}\t{:.6}\t{step}\t{written}\t{why}",
                if m.exact { "exact" } else { "approx" }, m.volume, sv.value, sv.error).unwrap();
        }
        Err(e) => {
            println!("[{id}] FAILED: {}", e.message);
            writeln!(f, "{cat}\t{id}\t{code_loc}\t{expected_sentence}\t{example}\tfailed\tNA\tNA\tNA\tNA\tfailed\t{}", e.message).unwrap();
        }
    }
}

fn main() {
    let out_dir = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1";
    let mut f = File::create(format!("{out_dir}/stage1_reach.tsv")).unwrap();
    writeln!(f, "category\treason_id\tcode_loc\tcode_sentence\texample\tstatus\traw_vol\tcorr_vol\terr\tstep\twritten\tobserved_reason").unwrap();

    let mut eng = MeshEngine::new();
    let box20 = Solid::Box { size: [20., 20., 20.] };
    let box_ch = Solid::Chamfer { solid: Box::new(box20.clone()), size: 2., edges: vec![[10., 10., 0.]] };

    // === Category A: Engine mode / preview ===
    {
        let mut meng = MeshEngine::mesh_only();
        let m = meng.build(&box_ch).unwrap();
        let sv = m.shown_volume(0.);
        println!("[mesh_only] exact={} raw={:.4} why={:?}", m.exact, m.volume, m.approximation_reason());
        writeln!(f, "mode\tmesh_only\tcrates/engine/src/mesh_engine.rs:114,354\tmesh-only mode is selected (SOLID_ENGINE=mesh)\tBox 20 Chamfer 2 via MeshEngine::mesh_only()\tapprox\t{:.6}\t{:.6}\t{:.6}\t{}\tabout {}\t{}",
            m.volume, sv.value, sv.error, shown_step(sv.error), show_number(sv.shown()),
            m.approximation_reason().unwrap_or("none (SOLID_ENGINE=mesh sets MeshOnly)")).unwrap();
    }

    // === Category B: Time allowance / panic ===
    {
        let m = eng.build_within(&box_ch, Duration::ZERO).unwrap();
        let sv = m.shown_volume(0.);
        let why = m.approximation_reason().unwrap_or("none");
        println!("[timed_out] exact={} raw={:.4} why={:?}", m.exact, m.volume, why);
        writeln!(f, "time\ttimed_out\tcrates/engine/src/mesh_engine.rs:97,108,353\tthe exact build timed out\tBox 20 Chamfer 2 via build_within(Duration::ZERO)\tapprox\t{:.6}\t{:.6}\t{:.6}\t{}\tabout {}\t{why}",
            m.volume, sv.value, sv.error, shown_step(sv.error), show_number(sv.shown())).unwrap();
    }
    writeln!(f, "time\tstuck_120s\tcrates/engine/src/mesh_engine.rs:17,96\tthe exact build did not finish in two minutes of processor time...\tNot run (requires 120s CPU exhaustion; tested in mesh_engine.rs:943)\tnot_run\tNA\tNA\tNA\tNA\tNA\tnot_run").unwrap();
    writeln!(f, "time\twatchdog\tcrates/engine/src/mesh_engine.rs:95\tthe exact build stopped at its elapsed time limit...\tNot run (requires elapsed watchdog; tested in mesh_engine.rs:943)\tnot_run\tNA\tNA\tNA\tNA\tNA\tnot_run").unwrap();
    writeln!(f, "panic\texact_panic\tcrates/engine/src/mesh_engine.rs:413\tan internal error stopped the exact build\tNot triggered naturally (tested via injected panic in mesh_engine.rs:994)\tnot_run\tNA\tNA\tNA\tNA\tNA\tnot_run").unwrap();

    // === Category C: Exact route Chamfer-specific refusals ===
    // 1. Size outside verified range (< 0.05 or > 100000)
    let small_ch = Solid::Chamfer { solid: Box::new(box20.clone()), size: 0.02, edges: vec![[10., 10., 0.]] };
    run_case(&mut f, &mut eng, "exact_chamfer_refusal", "size_out_of_range",
        "crates/engine/src/exact/recipe.rs:477,830",
        "the exact kernel could not verify this shape",
        "Box 20, Chamfer size=0.02 (< 0.05 mm CHORD floor)", &small_ch);

    // 2. Closed rim too small (size * TAU >= chain.length) -> test on small closed curve (rounded rect 4x4 R=0.5, perim ~15.14, size=2.5 -> 2.5*TAU=15.7>15.14)
    let c = std::f64::consts::FRAC_1_SQRT_2;
    let r = 0.5; let hw = 2.0; let hd = 2.0;
    let small_rrect = Solid::Extrude {
        profile: Profile { outlines: vec![Outline::Path {
            start: [-hw+r, hd],
            segments: vec![
                Segment::Line { to: [hw-r, hd] },
                Segment::Arc { through: [hw-r+r*c, hd-r+r*c], to: [hw, hd-r] },
                Segment::Line { to: [hw, -hd+r] },
                Segment::Arc { through: [hw-r+r*c, -hd+r-r*c], to: [hw-r, -hd] },
                Segment::Line { to: [-hw+r, -hd] },
                Segment::Arc { through: [-hw+r-r*c, -hd+r-r*c], to: [-hw, -hd+r] },
                Segment::Line { to: [-hw, hd-r] },
                Segment::Arc { through: [-hw+r-r*c, hd-r+r*c], to: [-hw+r, hd] },
            ],
        }] },
        plane: Plane::Xz, height: 10., both: false,
    };
    let rim_small_ch = Solid::Chamfer { solid: Box::new(small_rrect), size: 2.5, edges: vec![[0., 10., -2.]] };
    run_case(&mut f, &mut eng, "exact_chamfer_refusal", "rim_too_small",
        "crates/engine/src/exact/recipe.rs:507",
        "the finish is too large for this rim. Try a smaller size",
        "4x4 rounded rect (R=0.5, perim=15.14), Chamfer size=2.5 (2.5*TAU=15.71 >= 15.14)", &rim_small_ch);

    // 3. Too many edges (> 64): check whether triangle route also refuses (> MAX_EDGES)
    // Make a 10x10 grid of boxes or 65-sided polygon extruded -> 65 top edges? No, a 70-gon has 1 closed EdgeChain on triangle route!
    // Make a comb/gear with 70 teeth -> > 64 sharp vertical edges, pick all (edges: vec![])
    let mut pts = Vec::new();
    for i in 0..35 {
        let x0 = i as f64 * 4.0;
        pts.push([x0, 0.0]);
        pts.push([x0, 10.0]);
        pts.push([x0 + 2.0, 10.0]);
        pts.push([x0 + 2.0, 0.0]);
    }
    pts.push([140.0, -5.0]);
    pts.push([0.0, -5.0]);
    let comb = Solid::Extrude {
        profile: Profile { outlines: vec![Outline::Path {
            start: pts[0],
            segments: pts[1..].iter().map(|&to| Segment::Line { to }).collect(),
        }] },
        plane: Plane::Xz, height: 10., both: false,
    };
    let many_edges_ch = Solid::Chamfer { solid: Box::new(comb), size: 0.2, edges: vec![] };
    run_case(&mut f, &mut eng, "exact_chamfer_refusal", "too_many_edges",
        "crates/engine/src/exact/recipe.rs:503; finish.rs:348",
        "too many edges to finish at once. Pick fewer edges (also refused by mesh finish.rs:348)",
        "Comb prism with >64 sharp edges, Chamfer all edges size=0.2", &many_edges_ch);

    // 4. Kernel facade NoRoom
    let cube_fil2 = Solid::Fillet { solid: Box::new(cube_at(10.,10.,10.,20.,20.,20.)), radius: 2., edges: vec![[10.,0.,20.]] };
    let noroom_ch = Solid::Chamfer { solid: Box::new(cube_fil2.clone()), size: 3., edges: vec![[20.,10.,20.]] };
    run_case(&mut f, &mut eng, "exact_chamfer_refusal", "facade_no_room",
        "vendor/csg_brep_model/src/ops.rs:551; finish_refusal.rs:53",
        "The exact kernel reports that the {size} mm chamfer does not fit: a face it runs onto is narrower than that...",
        "Cube 20 + Fillet R=2 on (10,0,20), Chamfer size=3 on (20,10,20)", &noroom_ch);

    // 5. Kernel facade EdgeProblem
    let cyl_hm15 = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(Solid::Cylinder { radius: 20., top_radius: 20., height: 40. }),
        tools: vec![cube_at(5., 0., 0., 40., 60., 60.)],
    };
    let edge_prob_ch = Solid::Chamfer { solid: Box::new(cyl_hm15.clone()), size: 4., edges: vec![[-15., 0., (400.0_f64-225.0).sqrt()]] };
    run_case(&mut f, &mut eng, "exact_chamfer_refusal", "facade_edge_problem",
        "vendor/csg_brep_model/src/ops.rs:554; finish_refusal.rs:53",
        "The exact kernel reports that the {size} mm chamfer cannot be built along a selected edge...",
        "Cylinder R=20 L=40 cut at x<=-15, Chamfer size=4 on vertical edge", &edge_prob_ch);

    // 6. Kernel facade VertexProblem / CornerUnsupported
    let frust_x0 = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(Solid::Cylinder { radius: 20., top_radius: 10., height: 40. }),
        tools: vec![cube_at(20., 0., 0., 40., 60., 60.)],
    };
    let corner_prob_ch = Solid::Chamfer { solid: Box::new(frust_x0), size: 6., edges: vec![[0., 0., 15.]] };
    run_case(&mut f, &mut eng, "exact_chamfer_refusal", "facade_corner_problem",
        "vendor/csg_brep_model/src/ops.rs:553,599-605; finish_refusal.rs:53",
        "The exact kernel reports that the {size} mm chamfer cannot end at ..., where the selected edge ends.",
        "Frustum R20->10 H40 cut at x<=0, Chamfer size=6 on generator (0,0,15)", &corner_prob_ch);

    // 7. Kernel facade BadMerge/BadTrim/BadInt -> try chamfer running into a nearby blind pocket / step
    let step_stock = Solid::Boolean {
        mode: BoolMode::Union,
        a: Box::new(cube_at(10., 10., 10., 20., 20., 20.)),
        tools: vec![cube_at(10., 22., 15., 10., 4., 6.)], // boss on top y=20..24, z=12..18 -> edge z=20 is 2 mm away!
    };
    let badtrim_ch = Solid::Chamfer { solid: Box::new(step_stock), size: 3., edges: vec![[10., 20., 20.]] };
    run_case(&mut f, &mut eng, "exact_chamfer_refusal", "facade_bad_trim_or_neighbor",
        "vendor/csg_brep_model/src/ops.rs:552; finish_refusal.rs:53",
        "The exact kernel reports that the {size} mm chamfer runs into a neighbouring face it cannot trim against...",
        "Cube 20 with top boss 2 mm back from edge (10,20,20), Chamfer size=3", &badtrim_ch);

    // 8. Kernel facade check_solid (not a closed solid)
    let not_closed_ch = Solid::Chamfer { solid: Box::new(cyl_hm15.clone()), size: 2., edges: vec![[-15., 0., (400.0_f64-225.0).sqrt()]] };
    run_case(&mut f, &mut eng, "exact_chamfer_refusal", "facade_check_solid",
        "vendor/csg_brep_model/src/ops.rs:495,626; finish_refusal.rs:53",
        "The exact kernel reports that chamfer: the result is not a closed solid.",
        "Cylinder R=20 L=40 cut at x<=-15, Chamfer size=2 on vertical edge", &not_closed_ch);

    // 9. Exact check_blend_bounds (returned as MeshFinish -> Approximation::General)
    let cyl_h5 = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(Solid::Cylinder { radius: 20., top_radius: 20., height: 40. }),
        tools: vec![cube_at(25., 0., 0., 40., 60., 60.)],
    };
    let bounds_ch = Solid::Chamfer { solid: Box::new(cyl_h5), size: 1., edges: vec![[5., 0., (400.0_f64-25.0).sqrt()]] };
    run_case(&mut f, &mut eng, "exact_chamfer_refusal", "exact_check_blend_bounds",
        "crates/engine/src/exact/recipe.rs:547; finish.rs:297; approximation.rs:84",
        "the exact kernel could not verify this shape",
        "Cylinder R=20 L=40 cut at x<=5, Chamfer size=1 (exact kernel mesh extends past stock bounds)", &bounds_ch);

    // 10. Exact finish_volume acceptance check (composite input)
    let fin_vol_ch = Solid::Chamfer { solid: Box::new(cyl_hm15), size: 1., edges: vec![[-15., 0., (400.0_f64-225.0).sqrt()]] };
    run_case(&mut f, &mut eng, "exact_chamfer_refusal", "exact_finish_volume",
        "crates/engine/src/exact/recipe.rs:556; exact/acceptance.rs:77",
        "the exact finish could not be verified. Try a smaller size",
        "Cylinder R=20 L=40 cut at x<=-15, Chamfer size=1 (delta > s^2 * L)", &fin_vol_ch);

    // 11. Exact Triangles acceptance check (FAULT 1 ON MAIN!)
    let tri_check_ch = Solid::Chamfer { solid: Box::new(cube_fil2), size: 2., edges: vec![[20., 10., 20.]] };
    run_case(&mut f, &mut eng, "exact_chamfer_refusal", "exact_triangles_check",
        "crates/engine/src/exact.rs:240-262; exact/acceptance.rs:8",
        "the exact surface failed its triangle check",
        "Cube 20 + Fillet R=2 on (10,0,20), Chamfer size=2 on (20,10,20) [Fault 1]", &tri_check_ch);

    // 12. Exact TriangleBudget (> 250,000 display triangles)
    let huge_cyl = Solid::Cylinder { radius: 10000., top_radius: 10000., height: 10000. };
    let budget_ch = Solid::Chamfer { solid: Box::new(huge_cyl), size: 10., edges: vec![[10000., 5000., 0.]] };
    run_case(&mut f, &mut eng, "exact_chamfer_refusal", "exact_triangle_budget",
        "crates/engine/src/exact.rs:226; vendor/csg_brep_model/src/engine.rs:623",
        "the exact surface needs too many triangles",
        "Cylinder R=10000 H=10000, Chamfer size=10 on top rim", &budget_ch);

    // === Category D: Input body already approximate ===
    // 13. Sphere in combination
    let sph_cut = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(Solid::Sphere { radius: 20. }),
        tools: vec![cube_at(0., 20., 0., 60., 40., 60.)],
    };
    run_case(&mut f, &mut eng, "input_approx", "input_sphere",
        "crates/engine/src/exact/recipe.rs:224,822",
        "a ball inside a combination is built from triangles",
        "Sphere R=20 cut at y<=0, Chamfer size=2 on rim",
        &Solid::Chamfer { solid: Box::new(sph_cut), size: 2., edges: vec![[20.,0.,0.]] });

    // 14. Torus in combination
    let tor_cut = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(Solid::Torus { radius: 20., tube: 8. }),
        tools: vec![cube_at(0., 20., 0., 80., 40., 80.)],
    };
    run_case(&mut f, &mut eng, "input_approx", "input_torus",
        "crates/engine/src/exact/recipe.rs:225,823",
        "a torus inside a combination is built from triangles",
        "Torus R=20 a=8 cut at y<=0, Chamfer size=2 on outer rim",
        &Solid::Chamfer { solid: Box::new(tor_cut), size: 2., edges: vec![[28.,0.,0.]] });

    // 15. Pointed cone in combination
    let pcone = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(Solid::Cylinder { radius: 20., top_radius: 0., height: 40. }),
        tools: vec![cube_at(20., 0., 0., 40., 60., 60.)],
    };
    run_case(&mut f, &mut eng, "input_approx", "input_pointed_cone",
        "crates/engine/src/exact/recipe.rs:226,826",
        "a pointed cone inside a combination is built from triangles",
        "Pointed cone R=20 H=40 cut at x<=0, Chamfer size=2 on generator",
        &Solid::Chamfer { solid: Box::new(pcone), size: 2., edges: vec![[0.,0.,10.]] });

    // 16. Bent Sweep
    let sweep = Solid::Sweep {
        profile: Box::new(ProfileSection {
            frame: SketchFrame { plane: Plane::Xy, position: [0., 0., 0.], rotation: [0., 0., 0.] },
            profile: Profile { outlines: vec![Outline::Rect { center: [30., 0.], size: [20., 20.] }] },
        }),
        path: Box::new(SweepPath {
            frame: SketchFrame { plane: Plane::Xz, position: [0., 0., 0.], rotation: [0., 0., 0.] },
            start: [30., 0.],
            segments: vec![Segment::Arc { through: [30.*c, 30.*c], to: [0., 30.] }],
            closed: false,
        }),
    };
    run_case(&mut f, &mut eng, "input_approx", "input_bent_sweep",
        "crates/engine/src/exact/recipe.rs:384",
        "this sweep needs a straight path for an exact build",
        "90-deg arc Sweep of 20x20 square (R=30), Chamfer size=2 on outer cap edge",
        &Solid::Chamfer { solid: Box::new(sweep), size: 2., edges: vec![[40.,0.,0.]] });

    // 17. Loft round-to-straight
    let loft_cs = Solid::Loft {
        sections: vec![
            ProfileSection {
                frame: SketchFrame { plane: Plane::Xz, position: [0.,0.,0.], rotation: [0.,0.,0.] },
                profile: Profile { outlines: vec![Outline::Circle { center: [0.,0.], radius: 12. }] },
            },
            ProfileSection {
                frame: SketchFrame { plane: Plane::Xz, position: [0.,20.,0.], rotation: [0.,0.,0.] },
                profile: Profile { outlines: vec![Outline::Rect { center: [0.,0.], size: [20.,20.] }] },
            },
        ],
    };
    run_case(&mut f, &mut eng, "input_approx", "input_loft_round_straight",
        "crates/engine/src/exact/recipe/loft.rs:20",
        "a loft between a round and a straight-sided section uses triangles",
        "Circle R=12 to 20x20 square Loft, Chamfer size=2 on top edge",
        &Solid::Chamfer { solid: Box::new(loft_cs), size: 2., edges: vec![[10.,20.,0.]] });

    // 18. Loft non-parallel rectangles
    let loft_tw = Solid::Loft {
        sections: vec![
            ProfileSection {
                frame: SketchFrame { plane: Plane::Xz, position: [0.,0.,0.], rotation: [0.,0.,0.] },
                profile: Profile { outlines: vec![Outline::Rect { center: [0.,0.], size: [20.,20.] }] },
            },
            ProfileSection {
                frame: SketchFrame { plane: Plane::Xz, position: [0.,20.,0.], rotation: [0.,30.,0.] },
                profile: Profile { outlines: vec![Outline::Rect { center: [0.,0.], size: [20.,20.] }] },
            },
        ],
    };
    run_case(&mut f, &mut eng, "input_approx", "input_loft_twisted_rect",
        "crates/engine/src/exact/recipe/loft.rs:23",
        "an exact loft needs the sides of the rectangles to be parallel",
        "30-deg twisted 20x20 square Loft, Chamfer size=2 on bottom edge",
        &Solid::Chamfer { solid: Box::new(loft_tw), size: 2., edges: vec![[10.,0.,0.]] });

    // 19. Loft >2 sections
    let loft_3 = Solid::Loft {
        sections: vec![
            ProfileSection { frame: SketchFrame { plane: Plane::Xz, position: [0.,0.,0.], rotation: [0.,0.,0.] }, profile: Profile { outlines: vec![Outline::Rect { center: [0.,0.], size: [20.,20.] }] } },
            ProfileSection { frame: SketchFrame { plane: Plane::Xz, position: [0.,10.,0.], rotation: [0.,0.,0.] }, profile: Profile { outlines: vec![Outline::Rect { center: [0.,0.], size: [24.,24.] }] } },
            ProfileSection { frame: SketchFrame { plane: Plane::Xz, position: [0.,20.,0.], rotation: [0.,0.,0.] }, profile: Profile { outlines: vec![Outline::Rect { center: [0.,0.], size: [20.,20.] }] } },
        ],
    };
    run_case(&mut f, &mut eng, "input_approx", "input_loft_3sections",
        "crates/engine/src/exact/recipe/loft.rs:17",
        "an exact loft needs two sections",
        "3-section square Loft (20->24->20), Chamfer size=2 on top edge",
        &Solid::Chamfer { solid: Box::new(loft_3), size: 2., edges: vec![[10.,20.,0.]] });

    // 20. Non-circular DraftedExtrude
    let drafted_box = Solid::DraftedExtrude {
        profile: Profile { outlines: vec![Outline::Rect { center: [0.,0.], size: [20.,20.] }] },
        plane: Plane::Xz, height: 20., both: false, draft: 5.,
    };
    run_case(&mut f, &mut eng, "input_approx", "input_drafted_rect",
        "crates/engine/src/exact/recipe.rs:359",
        "this draft needs a circular sketch for an exact build",
        "5-deg drafted 20x20 square Extrude, Chamfer size=2 on bottom edge",
        &Solid::Chamfer { solid: Box::new(drafted_box), size: 2., edges: vec![[10.,0.,0.]] });

    // 21. Revolved circle
    let rev_circ = Solid::Revolve {
        profile: Profile { outlines: vec![Outline::Circle { center: [20., 0.], radius: 8. }] },
        plane: Plane::Xy, angle: 180.,
    };
    run_case(&mut f, &mut eng, "input_approx", "input_revolve_circle",
        "crates/engine/src/exact/recipe.rs:437",
        "revolving a circle uses triangles",
        "180-deg Revolve of circle (R=20, r=8), Chamfer size=1 on end rim",
        &Solid::Chamfer { solid: Box::new(rev_circ), size: 1., edges: vec![[28.,0.,0.]] });

    // 22. Upstream approximate Shell (narrow neck from demos/v0.21.sh!)
    let pts_neck = [[0.,0.],[20.,0.],[20.,9.],[30.,9.],[30.,0.],[50.,0.],[50.,20.],[30.,20.],[30.,11.],[20.,11.],[20.,20.],[0.,20.]];
    let neck_body = Solid::Extrude {
        profile: Profile { outlines: vec![Outline::Path {
            start: pts_neck[0],
            segments: pts_neck[1..].iter().map(|&to| Segment::Line { to }).collect(),
        }] },
        plane: Plane::Xy, height: 10., both: false,
    };
    let neck_shell = Solid::Shell {
        solid: Box::new(neck_body), thickness: 2.,
        open: vec![FacePick { point: [5., 5., 10.], normal: [0., 0., 1.] }],
    };
    run_case(&mut f, &mut eng, "input_approx", "input_approx_shell",
        "crates/engine/src/exact.rs:124; vendor/csg_brep_model/src/ops.rs:783",
        "the exact kernel could not offset the shell walls inward by 2 mm",
        "Narrow-neck Shell (2 mm walls, approximate), Chamfer size=1 on outer edge (0,10,0)",
        &Solid::Chamfer { solid: Box::new(neck_shell), size: 1., edges: vec![[0.,10.,0.]] });

    // 23. Upstream approximate Fillet (e.g. Fillet on a box that fell back to triangles)
    let fil_approx = Solid::Fillet {
        solid: Box::new(Solid::Boolean {
            mode: BoolMode::Difference,
            a: Box::new(Solid::Cylinder { radius: 20., top_radius: 20., height: 40. }),
            tools: vec![cube_at(5., 0., 0., 40., 60., 60.)],
        }),
        radius: 6., edges: vec![[-15., 0., (400.0_f64-225.0).sqrt()]],
    };
    run_case(&mut f, &mut eng, "input_approx", "input_approx_fillet",
        "crates/engine/src/exact/recipe.rs:536; finish_refusal.rs:53",
        "The exact kernel reports that the 6 mm fillet cannot be built along a selected edge...",
        "Cut cylinder + approximate Fillet R=6, then Chamfer size=1 on opposite edge",
        &Solid::Chamfer { solid: Box::new(fil_approx), size: 1., edges: vec![[-15., 0., -(400.0_f64-225.0).sqrt()]] });
}
