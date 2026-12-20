//! Round 4 population measurement harness (decision N-511).
//! Built through the engine's door (`MeshEngine`), as the app builds, generated from lists
//! of stocks, picks, and sizes, plus the reviewer's own parts.

use solid_engine::*;
use solid_model::Document;
use std::f64::consts::PI;
use std::io::Write;
use std::path::PathBuf;
use std::time::Duration;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn hang() -> Duration {
    Duration::from_secs(
        std::fs::read_to_string(root().join("tools/gate/hang-seconds"))
            .unwrap()
            .trim()
            .parse()
            .unwrap(),
    )
}

fn placed_box(size: P3, pos: P3) -> Solid {
    Solid::Placed {
        solid: Box::new(Solid::Box { size }),
        position: pos,
        rotation: [0.0; 3],
    }
}

fn cube20() -> Solid {
    placed_box([20.0, 20.0, 20.0], [10.0, 10.0, 10.0])
}

fn extrude_poly_xy(pts: &[[f64; 2]], h: f64) -> Solid {
    let start = pts[0];
    let mut segs: Vec<Segment> = pts[1..].iter().map(|&to| Segment::Line { to }).collect();
    segs.push(Segment::Line { to: start });
    Solid::Extrude {
        profile: Profile {
            outlines: vec![Outline::Path { start, segments: segs }],
        },
        plane: Plane::Xy,
        height: h,
        both: false,
    }
}

fn wedge_solid(angle_deg: f64, side: f64, height: f64) -> Solid {
    let rad = angle_deg.to_radians();
    let p0 = [0.0, 0.0];
    let p1 = [side, 0.0];
    let p2 = [side + side * rad.cos(), side * rad.sin()];
    let p3 = [side * rad.cos(), side * rad.sin()];
    let outline = Outline::Path {
        start: p0,
        segments: [p1, p2, p3, p0].into_iter().map(|to| Segment::Line { to }).collect(),
    };
    Solid::Extrude {
        profile: Profile { outlines: vec![outline] },
        plane: Plane::Xz,
        height,
        both: false,
    }
}

fn concave_solid(gap_deg: f64, arm: f64, thick: f64, height: f64) -> Solid {
    let rad = gap_deg.to_radians();
    let p0 = [0.0, 0.0];
    let p1 = [arm * rad.cos(), arm * rad.sin()];
    let p2 = [p1[0] - thick * rad.sin(), p1[1] + thick * rad.cos()];
    let p3 = [-thick, -thick];
    let p4 = [arm, -thick];
    let p5 = [arm, 0.0];
    let outline = Outline::Path {
        start: p0,
        segments: [p1, p2, p3, p4, p5, p0]
            .into_iter()
            .map(|to| Segment::Line { to })
            .collect(),
    };
    Solid::Extrude {
        profile: Profile { outlines: vec![outline] },
        plane: Plane::Xz,
        height,
        both: false,
    }
}

fn stadium_solid(r: f64, l: f64, h: f64) -> Solid {
    let hl = 0.5 * l;
    let outline = Outline::Path {
        start: [-hl, -r],
        segments: vec![
            Segment::Line { to: [hl, -r] },
            Segment::Arc { through: [hl + r, 0.0], to: [hl, r] },
            Segment::Line { to: [-hl, r] },
            Segment::Arc { through: [-hl - r, 0.0], to: [-hl, -r] },
        ],
    };
    Solid::Extrude {
        profile: Profile { outlines: vec![outline] },
        plane: Plane::Xz,
        height: h,
        both: false,
    }
}

fn cut_cyl_hand_vol(r: f64, h_off: f64, len: f64, size: f64) -> f64 {
    let y = (r * r - h_off * h_off).sqrt();
    let t = size / r;
    let base_area = r * r * (0.5 * PI + (h_off / r).asin()) + h_off * y;
    let rem_area = 0.5 * (size * (h_off * (1.0 - t.cos()) + y * t.sin()) + r * r * (t - t.sin()));
    len * (base_area - rem_area)
}

struct Cell {
    id: String,
    stock: String,
    pick_kind: String,
    size: f64,
    solid: Solid,
    hand_vol: Option<f64>,
    /// True if the exact shape is known right-by-hand when built with Size along each face.
    /// False if the edge cannot have an exact equal-distance bevel (e.g., curved-across-bevel,
    /// varying angle, degree-17 bump) or does not fit.
    expect_exact_possible: bool,
}

fn build_cells() -> Vec<Cell> {
    let mut cells = Vec::new();

    // 1. Box [0, 20]^3: one edge, multi-edge corners, thin box (under/at/over face width)
    for &s in &[2.0, 5.0, 9.0, 10.0, 11.0, 21.0] {
        let hand = if s < 20.0 { Some(8000.0 - 10.0 * s * s) } else { None };
        cells.push(Cell {
            id: format!("box_one_s{s}"),
            stock: "box_20".into(),
            pick_kind: "one_edge".into(),
            size: s,
            solid: Solid::Chamfer { solid: Box::new(cube20()), size: s, edges: vec![[10.0, 0.0, 20.0]] },
            hand_vol: hand,
            expect_exact_possible: s < 20.0,
        });
    }
    for &s in &[1.0, 2.0, 4.0, 5.0] {
        // Thin box 20 x 4 x 20, face width beside edge is 4 mm
        let thin = placed_box([20.0, 4.0, 20.0], [10.0, 2.0, 10.0]);
        let hand = if s <= 4.0 { Some(1600.0 - 10.0 * s * s) } else { None };
        cells.push(Cell {
            id: format!("thin_box_w4_s{s}"),
            stock: "thin_box_w4".into(),
            pick_kind: "one_edge".into(),
            size: s,
            solid: Solid::Chamfer { solid: Box::new(thin), size: s, edges: vec![[10.0, 0.0, 20.0]] },
            hand_vol: hand,
            expect_exact_possible: s <= 4.0,
        });
    }
    cells.push(Cell {
        id: "box_2edge_corner_s2".into(),
        stock: "box_20".into(),
        pick_kind: "multi_good".into(),
        size: 2.0,
        solid: Solid::Chamfer {
            solid: Box::new(cube20()),
            size: 2.0,
            edges: vec![[10.0, 0.0, 20.0], [20.0, 10.0, 20.0]],
        },
        hand_vol: Some(8000.0 - 80.0 + 8.0 / 3.0),
        expect_exact_possible: true,
    });
    cells.push(Cell {
        id: "box_3edge_corner_s2".into(),
        stock: "box_20".into(),
        pick_kind: "multi_good".into(),
        size: 2.0,
        solid: Solid::Chamfer {
            solid: Box::new(cube20()),
            size: 2.0,
            edges: vec![[10.0, 0.0, 20.0], [20.0, 10.0, 20.0], [20.0, 0.0, 10.0]],
        },
        hand_vol: Some(7886.0),
        expect_exact_possible: true,
    });
    cells.push(Cell {
        id: "box_4top_edges_s2".into(),
        stock: "box_20".into(),
        pick_kind: "multi_good".into(),
        size: 2.0,
        solid: Solid::Chamfer {
            solid: Box::new(cube20()),
            size: 2.0,
            edges: vec![
                [10.0, 0.0, 20.0],
                [20.0, 10.0, 20.0],
                [10.0, 20.0, 20.0],
                [0.0, 10.0, 20.0],
            ],
        },
        hand_vol: Some(8000.0 - 160.0 + 4.0 * 8.0 / 3.0),
        expect_exact_possible: true,
    });

    // 2. Box with Fillet on neighbouring edge (R = 1, 2, 3, 5), Size under, at, over R
    let fillet_sizes: &[(f64, &[f64])] = &[
        (1.0, &[0.5, 1.0, 1.5]),
        (2.0, &[1.0, 2.0, 3.0]),
        (3.0, &[1.0, 2.0, 3.0, 4.0]),
        (5.0, &[2.0, 3.0, 5.0, 6.0]),
    ];
    for &(r, sizes) in fillet_sizes {
        let fil = Solid::Fillet {
            solid: Box::new(cube20()),
            radius: r,
            edges: vec![[10.0, 0.0, 20.0]],
        };
        let v_fil = 8000.0 - 20.0 * r * r * (1.0 - 0.25 * PI);
        for &s in sizes {
            let hand = if s <= r {
                Some(v_fil - s * s * (20.0 - r) - 0.25 * PI * (r * s * s - s * s * s / 3.0))
            } else {
                None
            };
            cells.push(Cell {
                id: format!("box_fillet_r{r}_chain_s{s}"),
                stock: format!("box_fillet_r{r}"),
                pick_kind: "tangent_chain".into(),
                size: s,
                solid: Solid::Chamfer {
                    solid: Box::new(fil.clone()),
                    size: s,
                    edges: vec![[20.0, 10.0, 20.0]],
                },
                hand_vol: hand,
                expect_exact_possible: s <= r,
            });
        }
    }
    // Two parallel Fillets R=3 -> 5-edge tangent chain on x=20
    {
        let r = 3.0;
        let fil2 = Solid::Fillet {
            solid: Box::new(cube20()),
            radius: r,
            edges: vec![[10.0, 0.0, 20.0], [10.0, 20.0, 20.0]],
        };
        let v_fil2 = 8000.0 - 40.0 * r * r * (1.0 - 0.25 * PI);
        for &s in &[2.0, 3.0, 4.0] {
            let hand = if s <= r {
                Some(
                    v_fil2
                        - 0.5 * s * s * ((20.0 - 2.0 * r) + 2.0 * (20.0 - r))
                        - 0.5 * PI * (r * s * s - s * s * s / 3.0),
                )
            } else {
                None
            };
            cells.push(Cell {
                id: format!("box_2fillet_r3_chain5_s{s}"),
                stock: "box_2fillet_r3".into(),
                pick_kind: "tangent_chain".into(),
                size: s,
                solid: Solid::Chamfer {
                    solid: Box::new(fil2.clone()),
                    size: s,
                    edges: vec![[20.0, 10.0, 20.0]],
                },
                hand_vol: hand,
                expect_exact_possible: s <= r,
            });
        }
    }
    // Fillet R=3 chain on both sides (6 edges in one feature)
    {
        let r = 3.0;
        let s = 3.0;
        let fil = Solid::Fillet {
            solid: Box::new(cube20()),
            radius: r,
            edges: vec![[10.0, 0.0, 20.0]],
        };
        let v_fil = 8000.0 - 20.0 * r * r * (1.0 - 0.25 * PI);
        let one_chain = s * s * (20.0 - r) + 0.25 * PI * (r * s * s - s * s * s / 3.0);
        cells.push(Cell {
            id: "box_fillet_r3_both_chains_s3".into(),
            stock: "box_fillet_r3".into(),
            pick_kind: "multi_good".into(),
            size: s,
            solid: Solid::Chamfer {
                solid: Box::new(fil.clone()),
                size: s,
                edges: vec![[20.0, 10.0, 20.0], [0.0, 10.0, 20.0]],
            },
            hand_vol: Some(v_fil - 2.0 * one_chain),
            expect_exact_possible: true,
        });
        // Non-tangent opposite edge on filleted box
        for &sz in &[2.0, 3.0, 4.0] {
            cells.push(Cell {
                id: format!("box_fillet_r3_opp_edge_s{sz}"),
                stock: "box_fillet_r3".into(),
                pick_kind: "one_edge".into(),
                size: sz,
                solid: Solid::Chamfer {
                    solid: Box::new(fil.clone()),
                    size: sz,
                    edges: vec![[10.0, 20.0, 20.0]],
                },
                hand_vol: Some(v_fil - 10.0 * sz * sz),
                expect_exact_possible: true,
            });
        }
    }

    // 3. Box with Chamfer on neighbouring edge (C=3; ortho corner & collinear notch)
    {
        let c = 3.0;
        let ch1 = Solid::Chamfer {
            solid: Box::new(cube20()),
            size: c,
            edges: vec![[10.0, 0.0, 20.0]],
        };
        for &s in &[1.0, 2.0, 3.0, 4.0] {
            let m = c.min(s);
            let ov = c * s * m - 0.5 * (c + s) * m * m + m * m * m / 3.0;
            let hand = 8000.0 - 10.0 * c * c - 10.0 * s * s + ov;
            cells.push(Cell {
                id: format!("box_chamfer_c3_ortho_s{s}"),
                stock: "box_chamfer_c3".into(),
                pick_kind: "one_edge".into(),
                size: s,
                solid: Solid::Chamfer {
                    solid: Box::new(ch1.clone()),
                    size: s,
                    edges: vec![[20.0, 10.0, 20.0]],
                },
                hand_vol: Some(hand),
                expect_exact_possible: true,
            });
        }
        // Collinear continued Chamfer across notch (w = 1, 2)
        for &(w_tot, w_notch, l1, l2, s1, s2) in &[
            (12.0, 1.0, 5.5, 5.5, 2.0, 2.0),
            (12.0, 1.0, 5.5, 5.5, 2.0, 3.0),
            (25.0, 2.0, 19.0, 4.0, 2.0, 2.0),
        ] {
            let blk = placed_box([w_tot, 20.0, 20.0], [w_tot * 0.5, 10.0, 10.0]);
            let notch = placed_box([w_notch, 12.0, 12.0], [l1 + w_notch * 0.5, 0.0, 20.0]);
            let stock = Solid::Boolean { mode: BoolMode::Difference, a: Box::new(blk), tools: vec![notch] };
            let c1 = Solid::Chamfer { solid: Box::new(stock), size: s1, edges: vec![[l1 * 0.5, 0.0, 20.0]] };
            let c2 = Solid::Chamfer { solid: Box::new(c1), size: s2, edges: vec![[l1 + w_notch + l2 * 0.5, 0.0, 20.0]] };
            let hand = w_tot * 400.0 - w_notch * 36.0 - 0.5 * s1 * s1 * l1 - 0.5 * s2 * s2 * l2;
            cells.push(Cell {
                id: format!("notch_w{w_notch}_l{l2}_s{s1}_{s2}"),
                stock: format!("box_chamfer_notch_w{w_notch}"),
                pick_kind: "one_edge".into(),
                size: s2,
                solid: c2,
                hand_vol: Some(hand),
                expect_exact_possible: true,
            });
        }
    }

    // 4. Edge split by a vertex (sketch vertex, asymmetric vertex, notch elsewhere on face, split face)
    {
        let split_sym = extrude_poly_xy(&[[0.0, 0.0], [10.0, 0.0], [20.0, 0.0], [20.0, 20.0], [0.0, 20.0]], 20.0);
        for &s in &[1.0, 2.0, 5.0] {
            cells.push(Cell {
                id: format!("split_vertex_sym_s{s}"),
                stock: "split_vertex_sym".into(),
                pick_kind: "tangent_chain".into(),
                size: s,
                solid: Solid::Chamfer {
                    solid: Box::new(split_sym.clone()),
                    size: s,
                    edges: vec![[5.0, 0.0, 20.0]],
                },
                hand_vol: Some(8000.0 - 10.0 * s * s),
                expect_exact_possible: true,
            });
        }
        // Split edge + opposite edge in one feature
        cells.push(Cell {
            id: "split_vertex_sym_plus_back_s2".into(),
            stock: "split_vertex_sym".into(),
            pick_kind: "multi_good".into(),
            size: 2.0,
            solid: Solid::Chamfer {
                solid: Box::new(split_sym.clone()),
                size: 2.0,
                edges: vec![[5.0, 0.0, 20.0], [10.0, 20.0, 20.0]],
            },
            hand_vol: Some(7920.0),
            expect_exact_possible: true,
        });
        // Asymmetric split vertex at x=2
        let split_asym = extrude_poly_xy(&[[0.0, 0.0], [2.0, 0.0], [20.0, 0.0], [20.0, 20.0], [0.0, 20.0]], 20.0);
        cells.push(Cell {
            id: "split_vertex_asym_s2".into(),
            stock: "split_vertex_asym".into(),
            pick_kind: "tangent_chain".into(),
            size: 2.0,
            solid: Solid::Chamfer {
                solid: Box::new(split_asym),
                size: 2.0,
                edges: vec![[1.0, 0.0, 20.0]],
            },
            hand_vol: Some(7960.0),
            expect_exact_possible: true,
        });
        // Notch elsewhere on the face (cut on bottom-front, leaving top-front uncut but front face notched)
        let notch_elsewhere = Solid::Boolean {
            mode: BoolMode::Difference,
            a: Box::new(cube20()),
            tools: vec![placed_box([4.0, 6.0, 6.0], [10.0, 0.0, 0.0])],
        };
        for &s in &[2.0, 5.0] {
            cells.push(Cell {
                id: format!("notch_elsewhere_on_face_s{s}"),
                stock: "notch_elsewhere".into(),
                pick_kind: "one_edge".into(),
                size: s,
                solid: Solid::Chamfer {
                    solid: Box::new(notch_elsewhere.clone()),
                    size: s,
                    edges: vec![[10.0, 0.0, 20.0]],
                },
                hand_vol: Some(8000.0 - 4.0 * 3.0 * 3.0 - 10.0 * s * s),
                expect_exact_possible: true,
            });
        }
        // Split face: box [0,20]^3 unioned with boss [10,20]x[10,20]x[20,26] (splits top face / touches edge)
        let split_face_boss = Solid::Boolean {
            mode: BoolMode::Union,
            a: Box::new(cube20()),
            tools: vec![placed_box([10.0, 10.0, 6.0], [15.0, 15.0, 23.0])],
        };
        cells.push(Cell {
            id: "split_face_boss_s2".into(),
            stock: "split_face_boss".into(),
            pick_kind: "tangent_chain".into(),
            size: 2.0,
            solid: Solid::Chamfer {
                solid: Box::new(split_face_boss),
                size: 2.0,
                edges: vec![[5.0, 0.0, 20.0]],
            },
            hand_vol: Some(8600.0 - 40.0),
            expect_exact_possible: true,
        });
        // Split face directly across chamfered edge: two touching boxes [0,10]x[0,20]x[0,20] + [10,20]x[0,20]x[0,25]
        // Bottom-front edge (y=0, z=0) is split at x=10 by the seam between the two boxes!
        let stepped_union = Solid::Boolean {
            mode: BoolMode::Union,
            a: Box::new(placed_box([10.0, 20.0, 20.0], [5.0, 10.0, 10.0])),
            tools: vec![placed_box([10.0, 20.0, 25.0], [15.0, 10.0, 12.5])],
        };
        for &s in &[2.0, 5.0] {
            cells.push(Cell {
                id: format!("split_face_stepped_union_s{s}"),
                stock: "split_face_stepped".into(),
                pick_kind: "tangent_chain".into(),
                size: s,
                solid: Solid::Chamfer {
                    solid: Box::new(stepped_union.clone()),
                    size: s,
                    edges: vec![[5.0, 0.0, 0.0]],
                },
                hand_vol: Some(9000.0 - 10.0 * s * s),
                expect_exact_possible: true,
            });
        }
    }

    // 5. An L (concave edge), arm width = 10 mm
    {
        let l_stock = extrude_poly_xy(
            &[[0.0, 0.0], [20.0, 0.0], [20.0, 10.0], [10.0, 10.0], [10.0, 20.0], [0.0, 20.0]],
            20.0,
        );
        for &s in &[1.0, 2.0, 5.0, 9.0, 10.0, 11.0] {
            let hand = if s <= 10.0 { Some(6000.0 + 10.0 * s * s) } else { None };
            cells.push(Cell {
                id: format!("L_concave_s{s}"),
                stock: "L_concave_w10".into(),
                pick_kind: "one_edge".into(),
                size: s,
                solid: Solid::Chamfer {
                    solid: Box::new(l_stock.clone()),
                    size: s,
                    edges: vec![[10.0, 10.0, 10.0]],
                },
                hand_vol: hand,
                expect_exact_possible: s <= 10.0,
            });
        }
    }

    // 6. Prisms of 60, 120, and 150 degrees (convex & concave) + narrow 60 deg (width 3)
    for &deg in &[60.0_f64, 120.0, 150.0] {
        let s = 2.0;
        let h = 20.0;
        let rad = deg.to_radians();
        let dv = 0.5 * s * s * rad.sin() * h;
        // Convex prism: side = 30, area = side^2 * sin(rad)
        let v_conv = 30.0 * 30.0 * rad.sin() * h;
        cells.push(Cell {
            id: format!("prism_convex_{deg}deg_s2"),
            stock: format!("prism_convex_{deg}"),
            pick_kind: "one_edge".into(),
            size: s,
            solid: Solid::Chamfer {
                solid: Box::new(wedge_solid(deg, 30.0, h)),
                size: s,
                edges: vec![[0.0, 10.0, 0.0]],
            },
            hand_vol: Some(v_conv - dv),
            expect_exact_possible: true,
        });
        // Concave prism: arm = 25, thick = 12
        let p0 = [0.0_f64, 0.0];
        let p1 = [25.0 * rad.cos(), 25.0 * rad.sin()];
        let p2 = [p1[0] - 12.0 * rad.sin(), p1[1] + 12.0 * rad.cos()];
        let p3 = [-12.0, -12.0];
        let p4 = [25.0, -12.0];
        let p5 = [25.0, 0.0];
        let poly = [p0, p1, p2, p3, p4, p5];
        let mut area2 = 0.0;
        for i in 0..poly.len() {
            let a = poly[i];
            let b = poly[(i + 1) % poly.len()];
            area2 += a[0] * b[1] - b[0] * a[1];
        }
        let v_conc = 0.5 * area2.abs() * h;
        cells.push(Cell {
            id: format!("prism_concave_{deg}deg_s2"),
            stock: format!("prism_concave_{deg}"),
            pick_kind: "one_edge".into(),
            size: s,
            solid: Solid::Chamfer {
                solid: Box::new(concave_solid(deg, 25.0, 12.0, h)),
                size: s,
                edges: vec![[0.0, 10.0, 0.0]],
            },
            hand_vol: Some(v_conc + dv),
            expect_exact_possible: true,
        });
    }
    for &s in &[1.0, 2.0, 3.0, 4.0] {
        let rad = 60.0_f64.to_radians();
        let v0 = 3.0 * 3.0 * rad.sin() * 20.0;
        let hand = if s <= 3.0 { Some(v0 - 0.5 * s * s * rad.sin() * 20.0) } else { None };
        cells.push(Cell {
            id: format!("prism_narrow60_w3_s{s}"),
            stock: "prism_narrow60_w3".into(),
            pick_kind: "one_edge".into(),
            size: s,
            solid: Solid::Chamfer {
                solid: Box::new(wedge_solid(60.0, 3.0, 20.0)),
                size: s,
                edges: vec![[0.0, 10.0, 0.0]],
            },
            hand_vol: hand,
            expect_exact_possible: s <= 3.0,
        });
    }

    // 7. Cylinder's rim (R=10, H=20; thin R=10, H=3; cone frustum rims)
    {
        let cyl = Solid::Cylinder { radius: 10.0, top_radius: 10.0, height: 20.0 };
        for &s in &[1.0, 2.0, 5.0, 9.0, 10.0, 11.0] {
            let hand = if s < 10.0 {
                Some(PI * 100.0 * 20.0 - PI * s * s * (10.0 - s / 3.0))
            } else {
                None
            };
            cells.push(Cell {
                id: format!("cyl_rim_r10_s{s}"),
                stock: "cyl_r10_h20".into(),
                pick_kind: "one_edge".into(),
                size: s,
                solid: Solid::Chamfer { solid: Box::new(cyl.clone()), size: s, edges: vec![[10.0, 10.0, 0.0]] },
                hand_vol: hand,
                expect_exact_possible: s < 10.0,
            });
        }
        let thin_cyl = Solid::Cylinder { radius: 10.0, top_radius: 10.0, height: 3.0 };
        for &s in &[1.0, 2.0, 3.0, 4.0] {
            let hand = if s <= 3.0 {
                Some(PI * 100.0 * 3.0 - PI * s * s * (10.0 - s / 3.0))
            } else {
                None
            };
            cells.push(Cell {
                id: format!("cyl_thin_h3_s{s}"),
                stock: "cyl_r10_h3".into(),
                pick_kind: "one_edge".into(),
                size: s,
                solid: Solid::Chamfer { solid: Box::new(thin_cyl.clone()), size: s, edges: vec![[10.0, 1.5, 0.0]] },
                hand_vol: hand,
                expect_exact_possible: s <= 3.0,
            });
        }
        let cone = Solid::Cylinder { radius: 20.0, top_radius: 10.0, height: 20.0 };
        cells.push(Cell {
            id: "cone_bot_rim_s2".into(),
            stock: "cone_20_10_h20".into(),
            pick_kind: "one_edge".into(),
            size: 2.0,
            solid: Solid::Chamfer { solid: Box::new(cone.clone()), size: 2.0, edges: vec![[20.0, -10.0, 0.0]] },
            hand_vol: Some(14446.815813236),
            expect_exact_possible: true,
        });
        cells.push(Cell {
            id: "cone_top_rim_s2".into(),
            stock: "cone_20_10_h20".into(),
            pick_kind: "one_edge".into(),
            size: 2.0,
            solid: Solid::Chamfer { solid: Box::new(cone), size: 2.0, edges: vec![[10.0, 10.0, 0.0]] },
            hand_vol: Some(14552.510784605),
            expect_exact_possible: true,
        });
    }

    // 8. Hole's rim (Box 30x20x30, through hole D=10 / R=5; wall width = 10)
    {
        let plate = Solid::Box { size: [30.0, 20.0, 30.0] };
        let drilled = Solid::Hole {
            solid: Box::new(plate),
            shape: HoleShape::Straight,
            diameter: 10.0,
            depth: None,
            at: FacePick { point: [0.0, 10.0, 0.0], normal: [0.0, 1.0, 0.0] },
        };
        let v_drilled = 18000.0 - PI * 25.0 * 20.0;
        for &s in &[1.0, 2.0, 5.0, 6.0, 10.0, 11.0] {
            let hand = if s < 10.0 {
                Some(v_drilled - PI * s * s * (5.0 + s / 3.0))
            } else {
                None
            };
            cells.push(Cell {
                id: format!("hole_rim_r5_s{s}"),
                stock: "box30_hole_d10".into(),
                pick_kind: "one_edge".into(),
                size: s,
                solid: Solid::Chamfer {
                    solid: Box::new(drilled.clone()),
                    size: s,
                    edges: vec![[5.0, 10.0, 0.0]],
                },
                hand_vol: hand,
                expect_exact_possible: s < 10.0,
            });
        }
    }

    // 9. A slot: outer stadium boss (R=5, L=10, H=20) and inner slot cut in plate (40x10x30)
    {
        let boss = stadium_solid(5.0, 10.0, 20.0);
        let v_boss = (PI * 25.0 + 100.0) * 20.0;
        for &s in &[1.0, 2.0, 4.0, 5.0, 6.0] {
            let hand = if s <= 5.0 {
                Some(v_boss - PI * s * s * (5.0 - s / 3.0) - s * s * 10.0)
            } else {
                None
            };
            cells.push(Cell {
                id: format!("slot_boss_r5_s{s}"),
                stock: "slot_boss_r5_l10".into(),
                pick_kind: "tangent_chain".into(),
                size: s,
                solid: Solid::Chamfer {
                    solid: Box::new(boss.clone()),
                    size: s,
                    edges: vec![[0.0, 20.0, 5.0]],
                },
                hand_vol: hand,
                expect_exact_possible: s <= 5.0,
            });
        }
        let plate = placed_box([40.0, 10.0, 30.0], [0.0, 5.0, 0.0]);
        let cutter = Solid::Placed {
            solid: Box::new(stadium_solid(5.0, 10.0, 20.0)),
            position: [0.0, -5.0, 0.0],
            rotation: [0.0; 3],
        };
        let slotted = Solid::Boolean { mode: BoolMode::Difference, a: Box::new(plate), tools: vec![cutter] };
        let v_slot = 12000.0 - (PI * 25.0 + 100.0) * 10.0;
        for &s in &[1.0, 2.0, 4.0, 5.0, 6.0, 10.0, 11.0] {
            let hand = if s < 10.0 {
                Some(v_slot - PI * s * s * (5.0 + s / 3.0) - s * s * 10.0)
            } else {
                None
            };
            cells.push(Cell {
                id: format!("slot_cut_r5_h10_s{s}"),
                stock: "slot_cut_r5_l10_h10".into(),
                pick_kind: "tangent_chain".into(),
                size: s,
                solid: Solid::Chamfer {
                    solid: Box::new(slotted.clone()),
                    size: s,
                    edges: vec![[0.0, 10.0, 5.0]],
                },
                hand_vol: hand,
                expect_exact_possible: s < 10.0,
            });
        }
    }

    // 10. Shaft with a flat (edge along the axis) + good-and-bad multi-edge
    for &h_off in &[-10.0_f64, 0.0, 10.0] {
        let cyl = Solid::Cylinder { radius: 20.0, top_radius: 20.0, height: 40.0 };
        let cutter = placed_box([160.0, 100.0, 160.0], [h_off + 80.0, 0.0, 0.0]);
        let shaft = Solid::Boolean { mode: BoolMode::Difference, a: Box::new(cyl), tools: vec![cutter] };
        let z_edge = (400.0 - h_off * h_off).sqrt();
        for &s in &[1.0, 2.0, 4.0] {
            cells.push(Cell {
                id: format!("shaft_flat_h{h_off}_s{s}"),
                stock: format!("shaft_flat_h{h_off}"),
                pick_kind: "one_edge".into(),
                size: s,
                solid: Solid::Chamfer {
                    solid: Box::new(shaft.clone()),
                    size: s,
                    edges: vec![[h_off, 0.0, z_edge]],
                },
                hand_vol: Some(cut_cyl_hand_vol(20.0, h_off, 40.0, s)),
                expect_exact_possible: false,
            });
        }
        if h_off == 10.0 {
            // Multi-edge: good top & bottom rims + bad axial edge
            cells.push(Cell {
                id: "shaft_flat_h10_good_and_bad_s2".into(),
                stock: "shaft_flat_h10".into(),
                pick_kind: "multi_good_and_bad".into(),
                size: 2.0,
                solid: Solid::Chamfer {
                    solid: Box::new(shaft.clone()),
                    size: 2.0,
                    edges: vec![[10.0, 0.0, z_edge], [-20.0, 20.0, 0.0], [-20.0, -20.0, 0.0]],
                },
                hand_vol: None,
                expect_exact_possible: false,
            });
        }
    }

    // 11. Feature under a Pattern and under a Mirror (+ Chamfer after Pattern/Mirror)
    {
        let ch_box = Solid::Chamfer { solid: Box::new(cube20()), size: 2.0, edges: vec![[10.0, 0.0, 20.0]] };
        cells.push(Cell {
            id: "pattern_3x_chamfer_box_s2".into(),
            stock: "box_20_under_pattern".into(),
            pick_kind: "one_edge".into(),
            size: 2.0,
            solid: Solid::Pattern { solid: Box::new(ch_box.clone()), step: PatternStep::Linear([30.0, 0.0, 0.0]), count: 3 },
            hand_vol: Some(3.0 * 7960.0),
            expect_exact_possible: true,
        });
        cells.push(Cell {
            id: "mirror_keep_chamfer_box_s2".into(),
            stock: "box_20_under_mirror".into(),
            pick_kind: "one_edge".into(),
            size: 2.0,
            solid: Solid::Mirror { solid: Box::new(ch_box.clone()), plane: Plane3::Yz, offset: -5.0, keep: true },
            hand_vol: Some(2.0 * 7960.0),
            expect_exact_possible: true,
        });
        cells.push(Cell {
            id: "mirror_nokeep_chamfer_box_s2".into(),
            stock: "box_20_under_mirror_nokeep".into(),
            pick_kind: "one_edge".into(),
            size: 2.0,
            solid: Solid::Mirror { solid: Box::new(ch_box), plane: Plane3::Yz, offset: -5.0, keep: false },
            hand_vol: Some(7960.0),
            expect_exact_possible: true,
        });
        // Filleted box + Chamfer S=3 under Pattern and Mirror
        let fil3 = Solid::Fillet { solid: Box::new(cube20()), radius: 3.0, edges: vec![[10.0, 0.0, 20.0]] };
        let ch_fil3 = Solid::Chamfer { solid: Box::new(fil3), size: 3.0, edges: vec![[20.0, 10.0, 20.0]] };
        let v_fil3_ch3 = 7667.0 + 40.5 * PI;
        cells.push(Cell {
            id: "pattern_2x_fil3_ch3".into(),
            stock: "box_fillet_r3_under_pattern".into(),
            pick_kind: "tangent_chain".into(),
            size: 3.0,
            solid: Solid::Pattern { solid: Box::new(ch_fil3.clone()), step: PatternStep::Linear([30.0, 0.0, 0.0]), count: 2 },
            hand_vol: Some(2.0 * v_fil3_ch3),
            expect_exact_possible: true,
        });
        cells.push(Cell {
            id: "mirror_keep_fil3_ch3".into(),
            stock: "box_fillet_r3_under_mirror".into(),
            pick_kind: "tangent_chain".into(),
            size: 3.0,
            solid: Solid::Mirror { solid: Box::new(ch_fil3), plane: Plane3::Yz, offset: -5.0, keep: true },
            hand_vol: Some(2.0 * v_fil3_ch3),
            expect_exact_possible: true,
        });
        // 60 deg prism chamfered under Pattern
        let ch60 = Solid::Chamfer {
            solid: Box::new(wedge_solid(60.0, 30.0, 20.0)),
            size: 2.0,
            edges: vec![[0.0, 10.0, 0.0]],
        };
        let v60 = 30.0 * 30.0 * 60.0_f64.to_radians().sin() * 20.0 - 40.0 * 60.0_f64.to_radians().sin();
        cells.push(Cell {
            id: "pattern_2x_prism60_s2".into(),
            stock: "prism_convex_60_under_pattern".into(),
            pick_kind: "one_edge".into(),
            size: 2.0,
            solid: Solid::Pattern { solid: Box::new(ch60), step: PatternStep::Linear([60.0, 0.0, 0.0]), count: 2 },
            hand_vol: Some(2.0 * v60),
            expect_exact_possible: true,
        });
        // Chamfer AFTER Pattern (touching/merged boxes -> split edge at seam!)
        let pat_touch = Solid::Pattern {
            solid: Box::new(cube20()),
            step: PatternStep::Linear([20.0, 0.0, 0.0]),
            count: 2,
        };
        cells.push(Cell {
            id: "chamfer_after_touching_pattern_s2".into(),
            stock: "pattern_2x_touching".into(),
            pick_kind: "tangent_chain".into(),
            size: 2.0,
            solid: Solid::Chamfer { solid: Box::new(pat_touch), size: 2.0, edges: vec![[10.0, 0.0, 20.0]] },
            hand_vol: Some(16000.0 - 80.0),
            expect_exact_possible: true,
        });
        // Chamfer AFTER Mirror (touching mirrored box across x=0)
        let mir_touch = Solid::Mirror {
            solid: Box::new(cube20()),
            plane: Plane3::Yz,
            offset: 0.0,
            keep: true,
        };
        cells.push(Cell {
            id: "chamfer_after_touching_mirror_s2".into(),
            stock: "mirror_touching".into(),
            pick_kind: "tangent_chain".into(),
            size: 2.0,
            solid: Solid::Chamfer { solid: Box::new(mir_touch), size: 2.0, edges: vec![[10.0, 0.0, 20.0]] },
            hand_vol: Some(16000.0 - 80.0),
            expect_exact_possible: true,
        });
    }

    // Short straight edge whose top rail shrinks to a vertex (tab width 4, 3 edges chamfered at Size 2)
    {
        let tab = placed_box([4.0, 20.0, 20.0], [2.0, 10.0, 10.0]);
        for &s in &[1.0, 2.0] {
            // Left & right edges (length 20), front edge (length 4):
            // Two corners at (0,0,20) and (4,0,20), each overlap s^3/3 (for s<=2, the two corners meet at x=2 when s=2)
            let hand = 4.0 * 400.0 - 0.5 * s * s * (20.0 + 20.0 + 4.0) + 2.0 * (s * s * s / 3.0);
            cells.push(Cell {
                id: format!("box_tab_w4_3edges_s{s}"),
                stock: "box_tab_w4".into(),
                pick_kind: "multi_good".into(),
                size: s,
                solid: Solid::Chamfer {
                    solid: Box::new(tab.clone()),
                    size: s,
                    edges: vec![[2.0, 0.0, 20.0], [0.0, 10.0, 20.0], [4.0, 10.0, 20.0]],
                },
                hand_vol: Some(hand),
                expect_exact_possible: true,
            });
        }
    }

    // 12. Reviewer's own parts from review-cb-chamfersize1-read2-evidence/
    let ev = root().join("docs/notes/2026-12-19/review-cb-chamfersize1-read2-evidence");
    let rev_parts: &[(&str, &str, &str, f64, Option<f64>, bool)] = &[
        ("rev_fil3_3", "fil3_3.solid.unchecked", "tangent_chain", 3.0, Some(7667.0 + 40.5 * PI), true),
        ("rev_multi", "multi.solid.unchecked", "multi_good_and_bad", 2.0, None, false),
        ("rev_high0.01", "high0.01.solid.unchecked", "one_edge", 2.0, Some(50944.000002), false),
        ("rev_between", "between.solid.unchecked", "one_edge", 2.0, Some(50944.0), false),
        ("rev_ac0.05", "ac0.05.solid.unchecked", "one_edge", 2.0, Some(19960.215304), false),
    ];
    for &(id, file, pick_kind, size, hand_vol, expect_exact_possible) in rev_parts {
        let json = std::fs::read_to_string(ev.join(file)).unwrap_or_else(|e| panic!("read {file}: {e}"));
        let doc = Document::from_json(&json).unwrap_or_else(|e| panic!("parse {file}: {e}"));
        let root_id = doc.roots()[0].id;
        let solid = doc.solid_of(root_id).unwrap();
        cells.push(Cell {
            id: id.into(),
            stock: file.into(),
            pick_kind: pick_kind.into(),
            size,
            solid,
            hand_vol,
            expect_exact_possible,
        });
    }

    cells
}

#[test]
fn run_round4_population_probe() {
    let out_path = std::env::var("POP_OUT").expect("set POP_OUT to output TSV path");
    let cells = build_cells();
    let mut eng = MeshEngine::new();
    let budget = hang();

    let mut f = std::fs::File::create(&out_path).unwrap();
    writeln!(
        f,
        "id\tstock\tpick_kind\tsize\tstatus\texact\tvolume\thand_vol\tabs_err\tunmeasured\texpect_exact\treason"
    )
    .unwrap();

    for c in &cells {
        match eng.build_within(&c.solid, budget) {
            Ok(m) => {
                let hand_s = c.hand_vol.map_or("-".into(), |h| format!("{h:.6}"));
                let err_s = c.hand_vol.map_or("-".into(), |h| format!("{:.6e}", (m.volume - h).abs()));
                let reason = m
                    .approximation_reason()
                    .map(|r| r.replace('\t', " ").replace('\n', " "))
                    .unwrap_or_else(|| "-".into());
                writeln!(
                    f,
                    "{}\t{}\t{}\t{}\tok\t{}\t{:.6}\t{}\t{}\t{}\t{}\t{}",
                    c.id,
                    c.stock,
                    c.pick_kind,
                    c.size,
                    m.exact,
                    m.volume,
                    hand_s,
                    err_s,
                    m.chamfer_unmeasured,
                    c.expect_exact_possible,
                    reason
                )
                .unwrap();
            }
            Err(e) => {
                let hand_s = c.hand_vol.map_or("-".into(), |h| format!("{h:.6}"));
                let msg = e.to_string().replace('\t', " ").replace('\n', " ");
                writeln!(
                    f,
                    "{}\t{}\t{}\t{}\terr\tfalse\t-\t{}\t-\t0\t{}\t{}",
                    c.id,
                    c.stock,
                    c.pick_kind,
                    c.size,
                    hand_s,
                    c.expect_exact_possible,
                    msg
                )
                .unwrap();
            }
        }
    }
    eprintln!("wrote {} cells to {out_path}", cells.len());
}
