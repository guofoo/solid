//! Stage-1 measurement scanner for `chamfersize1` (Question 2).
//! Scans every tracked `.solid` file mentioning chamfer (passed via `CHAMFER_FILES_LIST`)
//! and identifies every exact Chamfer built on an edge whose dihedral angle is not 90 deg,
//! using exact analytical vertex normals (`mesh.normals` / `face_info.normal`) on every edge
//! (straight and curved) and checking `build_history` when an upstream feature failed.

use solid_engine::{Mesh, MeshEngine};
use solid_model::{Document, ItemId, Kind};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn allowance() -> Duration {
    let text = std::fs::read_to_string(root().join("tools/gate/hang-seconds")).unwrap();
    Duration::from_secs(text.trim().parse().unwrap())
}

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale3(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn len3(a: [f64; 3]) -> f64 {
    dot3(a, a).sqrt()
}
fn unit3(a: [f64; 3]) -> Option<[f64; 3]> {
    let l = len3(a);
    (l > 1e-12).then_some([a[0] / l, a[1] / l, a[2] / l])
}

fn qkey(p: [f32; 3]) -> [i64; 3] {
    [
        (f64::from(p[0]) * 1e4).round() as i64,
        (f64::from(p[1]) * 1e4).round() as i64,
        (f64::from(p[2]) * 1e4).round() as i64,
    ]
}

fn pt_seg_dist2(p: [f64; 3], a: [f64; 3], b: [f64; 3]) -> f64 {
    let ab = sub3(b, a);
    let ap = sub3(p, a);
    let d2 = dot3(ab, ab);
    let t = if d2 > 1e-24 {
        (dot3(ap, ab) / d2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let d = sub3(ap, scale3(ab, t));
    dot3(d, d)
}

/// Closest point on triangle (a, b, c) to `p`, returning `(dist2, closest_pt, [wa, wb, wc])`.
/// Standard Ericson (Real-Time Collision Detection) algorithm.
fn closest_pt_triangle(p: [f64; 3], a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> (f64, [f64; 3], [f64; 3]) {
    let ab = sub3(b, a);
    let ac = sub3(c, a);
    let ap = sub3(p, a);
    let d1 = dot3(ab, ap);
    let d2 = dot3(ac, ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        let d = sub3(p, a);
        return (dot3(d, d), a, [1.0, 0.0, 0.0]);
    }
    let bp = sub3(p, b);
    let d3 = dot3(ab, bp);
    let d4 = dot3(ac, bp);
    if d3 >= 0.0 && d4 <= d3 {
        let d = sub3(p, b);
        return (dot3(d, d), b, [0.0, 1.0, 0.0]);
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        let q = add3(a, scale3(ab, v));
        let d = sub3(p, q);
        return (dot3(d, d), q, [1.0 - v, v, 0.0]);
    }
    let cp = sub3(p, c);
    let d5 = dot3(ab, cp);
    let d6 = dot3(ac, cp);
    if d6 >= 0.0 && d5 <= d6 {
        let d = sub3(p, c);
        return (dot3(d, d), c, [0.0, 0.0, 1.0]);
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6);
        let q = add3(a, scale3(ac, w));
        let d = sub3(p, q);
        return (dot3(d, d), q, [1.0 - w, 0.0, w]);
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        let q = add3(b, scale3(sub3(c, b), w));
        let d = sub3(p, q);
        return (dot3(d, d), q, [0.0, 1.0 - w, w]);
    }
    let denom = 1.0 / (va + vb + vc);
    let v = vb * denom;
    let w = vc * denom;
    let u = 1.0 - v - w;
    let q = add3(a, add3(scale3(ab, v), scale3(ac, w)));
    let d = sub3(p, q);
    (dot3(d, d), q, [u, v, w])
}

#[derive(Clone, Debug)]
struct EdgeGeom {
    index: usize,
    length: f64,
    middle: [f64; 3],
    straight: bool,
    both_planar: bool,
    convex_count: usize,
    concave_count: usize,
    solid_min: f64,
    solid_max: f64,
    eff_min: f64,
    eff_max: f64,
    measured_segs: usize,
    endpoints: Option<[[f64; 3]; 2]>,
}

struct TriCache {
    p: [[f64; 3]; 3],
    n: [[f64; 3]; 3],
    bmin: [f64; 3],
    bmax: [f64; 3],
    centroid: [f64; 3],
    face: usize,
}

fn build_tri_cache(mesh: &Mesh) -> Vec<TriCache> {
    mesh.indices
        .chunks_exact(3)
        .enumerate()
        .map(|(ti, tri)| {
            let p = [
                mesh.positions[tri[0] as usize].map(f64::from),
                mesh.positions[tri[1] as usize].map(f64::from),
                mesh.positions[tri[2] as usize].map(f64::from),
            ];
            let n = [
                mesh.normals[tri[0] as usize].map(f64::from),
                mesh.normals[tri[1] as usize].map(f64::from),
                mesh.normals[tri[2] as usize].map(f64::from),
            ];
            let bmin = [
                p[0][0].min(p[1][0]).min(p[2][0]),
                p[0][1].min(p[1][1]).min(p[2][1]),
                p[0][2].min(p[1][2]).min(p[2][2]),
            ];
            let bmax = [
                p[0][0].max(p[1][0]).max(p[2][0]),
                p[0][1].max(p[1][1]).max(p[2][1]),
                p[0][2].max(p[1][2]).max(p[2][2]),
            ];
            let centroid = scale3(add3(p[0], add3(p[1], p[2])), 1.0 / 3.0);
            TriCache {
                p,
                n,
                bmin,
                bmax,
                centroid,
                face: mesh.face_of[ti] as usize,
            }
        })
        .collect()
}

/// Analyze ONLY the requested sharp edge chains of `mesh` (much faster than analyzing unchamfered edges!)
/// using exact analytical face/vertex normals at sampled segment midpoints.
fn analyze_selected_edges(mesh: &Mesh, target_edges: &BTreeSet<usize>) -> HashMap<usize, EdgeGeom> {
    let tris = build_tri_cache(mesh);
    let n_edges = mesh.edge_info.len();
    let mut segs_by_edge: HashMap<usize, Vec<([f32; 3], [f32; 3])>> = HashMap::new();
    for (si, &[a, b]) in mesh.edges.iter().enumerate() {
        let ei = mesh.edge_of[si] as usize;
        if target_edges.contains(&ei) && ei < n_edges {
            segs_by_edge.entry(ei).or_default().push((a, b));
        }
    }

    let mut out = HashMap::new();
    for &ei in target_edges {
        if ei >= n_edges {
            continue;
        }
        let info = &mesh.edge_info[ei];
        let segs = segs_by_edge.get(&ei).map(Vec::as_slice).unwrap_or(&[]);

        // Straightness check
        let mut first_dir: Option<[f64; 3]> = None;
        let mut straight = !info.closed && !segs.is_empty();
        for &(a, b) in segs {
            if let Some(d) = unit3(sub3(b.map(f64::from), a.map(f64::from))) {
                if let Some(fd) = first_dir {
                    if dot3(fd, d).abs() < 1.0 - 1e-4 {
                        straight = false;
                    }
                } else {
                    first_dir = Some(d);
                }
            }
        }

        // Sample up to 16 segments evenly along the chain (all segments if <= 16)
        let sample_stride = (segs.len() / 16).max(1);
        let mut solid_min = f64::INFINITY;
        let mut solid_max = f64::NEG_INFINITY;
        let mut eff_min = f64::INFINITY;
        let mut eff_max = f64::NEG_INFINITY;
        let mut convex_count = 0usize;
        let mut concave_count = 0usize;
        let mut measured_segs = 0usize;
        let mut both_planar = true;

        for (si, &(a, b)) in segs.iter().enumerate() {
            if si % sample_stride != 0 && si + 1 != segs.len() {
                continue;
            }
            let af = a.map(f64::from);
            let bf = b.map(f64::from);
            let m = scale3(add3(af, bf), 0.5);

            // Find closest triangle per distinct face
            let mut best_by_face: HashMap<usize, (f64, usize, [f64; 3], [f64; 3])> = HashMap::new();
            let pad = 0.5;
            for (ti, tc) in tris.iter().enumerate() {
                if m[0] < tc.bmin[0] - pad
                    || m[0] > tc.bmax[0] + pad
                    || m[1] < tc.bmin[1] - pad
                    || m[1] > tc.bmax[1] + pad
                    || m[2] < tc.bmin[2] - pad
                    || m[2] > tc.bmax[2] + pad
                {
                    continue;
                }
                let (d2, q, bary) = closest_pt_triangle(m, tc.p[0], tc.p[1], tc.p[2]);
                let entry = best_by_face
                    .entry(tc.face)
                    .or_insert((f64::INFINITY, ti, q, bary));
                if d2 < entry.0 {
                    *entry = (d2, ti, q, bary);
                }
            }
            if best_by_face.len() < 2 {
                // Retry with wider pad if needed
                for (ti, tc) in tris.iter().enumerate() {
                    let (d2, q, bary) = closest_pt_triangle(m, tc.p[0], tc.p[1], tc.p[2]);
                    let entry = best_by_face
                        .entry(tc.face)
                        .or_insert((f64::INFINITY, ti, q, bary));
                    if d2 < entry.0 {
                        *entry = (d2, ti, q, bary);
                    }
                }
            }
            let mut ranked: Vec<(usize, f64, usize, [f64; 3], [f64; 3])> = best_by_face
                .into_iter()
                .map(|(f, (d2, ti, q, b))| (f, d2, ti, q, b))
                .collect();
            ranked.sort_by(|x, y| x.1.total_cmp(&y.1));
            if ranked.len() < 2 {
                continue;
            }
            let (f1, _d1, t1, q1, b1) = ranked[0];
            let (f2, _d2, t2, q2, b2) = ranked[1];

            let face_normal = |f: usize, ti: usize, bary: [f64; 3]| -> Option<[f64; 3]> {
                if let Some(n) = mesh.face_info.get(f).and_then(|fi| fi.normal) {
                    return unit3(n);
                }
                let tc = &tris[ti];
                let interp = add3(
                    scale3(tc.n[0], bary[0]),
                    add3(scale3(tc.n[1], bary[1]), scale3(tc.n[2], bary[2])),
                );
                unit3(interp)
            };

            if mesh.face_info.get(f1).and_then(|f| f.normal).is_none()
                || mesh.face_info.get(f2).and_then(|f| f.normal).is_none()
            {
                both_planar = false;
            }

            let (Some(n1), Some(n2)) = (face_normal(f1, t1, b1), face_normal(f2, t2, b2)) else {
                continue;
            };
            // Tangent direction into face 1 from edge point q1 toward triangle centroid
            let v1 = sub3(tris[t1].centroid, q1);
            let t1_in = sub3(v1, scale3(n1, dot3(v1, n1)));
            let v2 = sub3(tris[t2].centroid, q2);
            let t2_in = sub3(v2, scale3(n2, dot3(v2, n2)));
            let s1 = unit3(t1_in).map(|u| dot3(u, n2)).unwrap_or(0.0);
            let s2 = unit3(t2_in).map(|u| dot3(u, n1)).unwrap_or(0.0);
            let sign = s1 + s2;

            let ext_deg = dot3(n1, n2).clamp(-1.0, 1.0).acos().to_degrees();
            let (convex, solid_deg) = if sign < 0.0 {
                (true, 180.0 - ext_deg)
            } else {
                (false, 180.0 + ext_deg)
            };
            let eff_deg = if convex { solid_deg } else { 360.0 - solid_deg };
            if convex {
                convex_count += 1;
            } else {
                concave_count += 1;
            }
            solid_min = solid_min.min(solid_deg);
            solid_max = solid_max.max(solid_deg);
            eff_min = eff_min.min(eff_deg);
            eff_max = eff_max.max(eff_deg);
            measured_segs += 1;
        }

        let endpoints = if !info.closed && !segs.is_empty() {
            let mut deg: HashMap<[i64; 3], (usize, [f64; 3])> = HashMap::new();
            for &(a, b) in segs {
                for p in [a, b] {
                    let e = deg.entry(qkey(p)).or_insert((0, p.map(f64::from)));
                    e.0 += 1;
                }
            }
            let ends: Vec<[f64; 3]> = deg
                .values()
                .filter(|(c, _)| *c == 1)
                .map(|(_, p)| *p)
                .collect();
            if ends.len() == 2 {
                Some([ends[0], ends[1]])
            } else {
                None
            }
        } else {
            None
        };

        out.insert(
            ei,
            EdgeGeom {
                index: ei,
                length: info.length,
                middle: info.middle,
                straight,
                both_planar: both_planar && measured_segs > 0,
                convex_count,
                concave_count,
                solid_min,
                solid_max,
                eff_min,
                eff_max,
                measured_segs,
                endpoints,
            },
        );
    }
    out
}

fn dist_to_mesh_edges(mesh: &Mesh, p: [f64; 3]) -> f64 {
    let mut best = f64::INFINITY;
    for &[a, b] in &mesh.edges {
        let d2 = pt_seg_dist2(p, a.map(f64::from), b.map(f64::from));
        if d2 < best {
            best = d2;
        }
    }
    best.sqrt()
}

fn dist_to_chain(mesh: &Mesh, ei: usize, p: [f64; 3]) -> f64 {
    let mut best = f64::INFINITY;
    for (si, &[a, b]) in mesh.edges.iter().enumerate() {
        if mesh.edge_of[si] as usize == ei {
            let d2 = pt_seg_dist2(p, a.map(f64::from), b.map(f64::from));
            if d2 < best {
                best = d2;
            }
        }
    }
    best.sqrt()
}

fn roots_using(doc: &Document, target_id: ItemId) -> Vec<(ItemId, String)> {
    let mut out = Vec::new();
    for root in doc.roots() {
        if !root.is_body() {
            continue;
        }
        let mut stack = vec![root.id];
        let mut seen = HashSet::new();
        let mut found = false;
        while let Some(id) = stack.pop() {
            if !seen.insert(id) {
                continue;
            }
            if id == target_id {
                found = true;
                break;
            }
            for inp in doc.inputs_of(id) {
                stack.push(inp.id);
            }
        }
        if found {
            out.push((root.id, root.name.clone()));
        }
    }
    out
}

#[derive(Clone, Debug)]
struct ChamferReportRow {
    row_label: String,
    suppressed: bool,
    size: f64,
    picks_count: usize,
    roots_desc: String,
    status: String,
    root_exact: String,
    v_before: f64,
    v_after: f64,
    v_root: String,
    chamfered_edge_count: usize,
    non90_count: usize,
    angle_summary: String,
    geom_summary: String,
    hand_dv_ball: f64,
    measured_dv: f64,
    hand_dv_face: f64,
    new_v_after_est: f64,
    notes: String,
}

fn analyze_chamfer_pair(
    item_id: ItemId,
    row_label: String,
    size: f64,
    edges: &[[f64; 3]],
    roots_desc: String,
    root_exact_str: String,
    root_vol_str: String,
    before_m: &Mesh,
    after_m: &Mesh,
    extra_note: &str,
) -> ChamferReportRow {
    // Identify actually chamfered edges: edges of `before_m` whose midpoint disappeared in `after_m`
    // (d_after > 1e-2 mm). Stale legacy point picks are ignored because exact builds resolve pick_names.
    let mut gone_set = BTreeSet::new();
    for (ei, info) in before_m.edge_info.iter().enumerate() {
        if dist_to_mesh_edges(after_m, info.middle) > 1e-2 {
            gone_set.insert(ei);
        }
    }
    let chamfered_set = gone_set;
    let edge_geoms = analyze_selected_edges(before_m, &chamfered_set);

    let mut non90_count = 0usize;
    let mut tiny_dev_count = 0usize;
    let mut angle_parts = Vec::new();
    let mut geom_parts = Vec::new();
    let mut hand_dv_ball = 0.0_f64;
    let mut hand_dv_face = 0.0_f64;
    let mut all_straight_flat = true;
    let mut notes = Vec::new();
    if !extra_note.is_empty() {
        notes.push(extra_note.to_string());
    }
    // Cross-check gone_set total length against finish_runs for this item
    let gone_len: f64 = chamfered_set.iter().map(|&ei| before_m.edge_info[ei].length).sum();
    if let Some(fr) = after_m.finish_runs.iter().find(|r| r.owner == item_id) {
        if gone_len + 1e-2 < fr.length {
            notes.push(format!("gone_len={gone_len:.3}<finish_run_len={:.3}", fr.length));
        }
    }

    let mut end_counts: HashMap<[i64; 3], usize> = HashMap::new();
    for &ei in &chamfered_set {
        if let Some(eg) = edge_geoms.get(&ei) {
            if let Some([p0, p1]) = eg.endpoints {
                for p in [p0, p1] {
                    let k = [
                        (p[0] * 1e3).round() as i64,
                        (p[1] * 1e3).round() as i64,
                        (p[2] * 1e3).round() as i64,
                    ];
                    *end_counts.entry(k).or_default() += 1;
                }
            }
        }
    }
    let shared_corners = end_counts.values().filter(|&&c| c >= 2).count();
    if shared_corners > 0 {
        notes.push(format!("{shared_corners} shared corner(s)"));
    }

    for &ei in &chamfered_set {
        let Some(eg) = edge_geoms.get(&ei) else {
            notes.push(format!("edge#{ei} missing"));
            continue;
        };
        if eg.measured_segs == 0 {
            notes.push(format!("edge#{ei} unmeasured"));
            continue;
        }
        let dev = (eg.eff_min - 90.0).abs().max((eg.eff_max - 90.0).abs());
        if dev > 0.02 {
            tiny_dev_count += 1;
        }
        // Threshold 0.05 deg avoids tiny f32 interpolation noise (~0.001 deg) on curved 90-deg edges
        if dev > 0.05 {
            non90_count += 1;
            let kind = if eg.straight && eg.both_planar {
                "straight-flat"
            } else if eg.straight {
                all_straight_flat = false;
                "straight-nonplanar"
            } else if eg.both_planar {
                all_straight_flat = false;
                "curved-planar"
            } else {
                all_straight_flat = false;
                "curved-nonplanar"
            };
            let conv = if eg.concave_count == 0 {
                "convex"
            } else if eg.convex_count == 0 {
                "concave"
            } else {
                "mixed"
            };
            if (eg.solid_max - eg.solid_min).abs() < 0.05 {
                angle_parts.push(format!("{:.3}°({conv},L={:.3})", eg.solid_min, eg.length));
            } else {
                angle_parts.push(format!(
                    "{:.3}..{:.3}°({conv},L={:.3})",
                    eg.solid_min, eg.solid_max, eg.length
                ));
            }
            geom_parts.push(format!("{kind}(e#{ei})"));
        }
        let sign = if eg.concave_count > eg.convex_count { -1.0 } else { 1.0 };
        let eff_mid = 0.5 * (eg.eff_min + eg.eff_max);
        let rad = eff_mid.to_radians();
        let s_ball = size / (rad / 2.0).tan();
        hand_dv_ball += sign * 0.5 * s_ball * s_ball * rad.sin() * eg.length;
        hand_dv_face += sign * 0.5 * size * size * rad.sin() * eg.length;
        if !eg.straight || !eg.both_planar {
            all_straight_flat = false;
        }
    }
    if !all_straight_flat && non90_count > 0 {
        notes.push("has_non_straight_or_non_planar".into());
    }

    let measured_dv = before_m.volume - after_m.volume;
    let new_v_after_est = before_m.volume - hand_dv_face;

    ChamferReportRow {
        row_label,
        suppressed: false,
        size,
        picks_count: edges.len(),
        roots_desc,
        status: if non90_count > 0 {
            "EXACT_NON90".into()
        } else if tiny_dev_count > 0 {
            "exact_tiny_dev".into()
        } else {
            "exact_90_only".into()
        },
        root_exact: root_exact_str,
        v_before: before_m.volume,
        v_after: after_m.volume,
        v_root: root_vol_str,
        chamfered_edge_count: chamfered_set.len(),
        non90_count,
        angle_summary: if angle_parts.is_empty() {
            "90°".into()
        } else {
            angle_parts.join("; ")
        },
        geom_summary: if geom_parts.is_empty() {
            "all_90".into()
        } else {
            geom_parts.join("; ")
        },
        hand_dv_ball,
        measured_dv,
        hand_dv_face,
        new_v_after_est,
        notes: notes.join("; "),
    }
}

fn scan_doc(doc: &Document, eng: &mut MeshEngine, allow: Duration) -> Vec<ChamferReportRow> {
    let mut rows = Vec::new();
    for item in doc.items() {
        let Kind::Chamfer { source, size, ref edges } = item.kind else {
            continue;
        };
        let row_label = format!("{} #{}", item.name, item.id);
        let roots = roots_using(doc, item.id);
        let roots_desc = if roots.is_empty() {
            "(not in any root)".to_string()
        } else {
            roots
                .iter()
                .map(|(id, n)| format!("{n} #{id}"))
                .collect::<Vec<_>>()
                .join("; ")
        };
        if item.suppressed {
            rows.push(ChamferReportRow {
                row_label,
                suppressed: true,
                size,
                picks_count: edges.len(),
                roots_desc,
                status: "suppressed".into(),
                root_exact: "-".into(),
                v_before: f64::NAN,
                v_after: f64::NAN,
                v_root: "-".into(),
                chamfered_edge_count: 0,
                non90_count: 0,
                angle_summary: "-".into(),
                geom_summary: "-".into(),
                hand_dv_ball: f64::NAN,
                measured_dv: f64::NAN,
                hand_dv_face: f64::NAN,
                new_v_after_est: f64::NAN,
                notes: "".into(),
            });
            continue;
        }
        let (Some(before_solid), Some(after_solid)) =
            (doc.tagged_solid_of(source), doc.tagged_solid_of(item.id))
        else {
            rows.push(ChamferReportRow {
                row_label,
                suppressed: false,
                size,
                picks_count: edges.len(),
                roots_desc,
                status: "no_solid".into(),
                root_exact: "-".into(),
                v_before: f64::NAN,
                v_after: f64::NAN,
                v_root: "-".into(),
                chamfered_edge_count: 0,
                non90_count: 0,
                angle_summary: "-".into(),
                geom_summary: "-".into(),
                hand_dv_ball: f64::NAN,
                measured_dv: f64::NAN,
                hand_dv_face: f64::NAN,
                new_v_after_est: f64::NAN,
                notes: "".into(),
            });
            continue;
        };

        let before_res = eng.build_within(&before_solid, allow);
        let after_res = eng.build_within(&after_solid, allow);

        let mut root_exacts = Vec::new();
        let mut root_vols = Vec::new();
        for (rid, _) in &roots {
            if *rid == item.id {
                match &after_res {
                    Ok(m) => {
                        root_exacts.push(if m.exact { "exact".into() } else { "approx".into() });
                        root_vols.push(format!("{:.6}", m.volume));
                    }
                    Err(_) => {
                        root_exacts.push("failed".into());
                        root_vols.push("ERR".into());
                    }
                }
            } else if let Some(rs) = doc.tagged_solid_of(*rid) {
                match eng.build_within(&rs, allow) {
                    Ok(m) => {
                        root_exacts.push(if m.exact { "exact".into() } else { "approx".into() });
                        root_vols.push(format!("{:.6}", m.volume));
                    }
                    Err(e) => {
                        root_exacts.push(format!("failed({})", e.message.chars().take(30).collect::<String>()));
                        root_vols.push("ERR".into());
                    }
                }
            }
        }
        let root_exact_str = if root_exacts.is_empty() { "-".into() } else { root_exacts.join("; ") };
        let root_vol_str = if root_vols.is_empty() { "-".into() } else { root_vols.join("; ") };

        match (before_res, after_res) {
            (Ok(before_m), Ok(after_m)) if after_m.exact && before_m.exact => {
                rows.push(analyze_chamfer_pair(
                    item.id,
                    row_label,
                    size,
                    edges,
                    roots_desc,
                    root_exact_str,
                    root_vol_str,
                    &before_m,
                    &after_m,
                    "",
                ));
            }
            (Ok(before_m), Ok(after_m)) => {
                rows.push(ChamferReportRow {
                    row_label,
                    suppressed: false,
                    size,
                    picks_count: edges.len(),
                    roots_desc,
                    status: "approximate".into(),
                    root_exact: root_exact_str,
                    v_before: before_m.volume,
                    v_after: after_m.volume,
                    v_root: root_vol_str,
                    chamfered_edge_count: 0,
                    non90_count: 0,
                    angle_summary: "-".into(),
                    geom_summary: "-".into(),
                    hand_dv_ball: f64::NAN,
                    measured_dv: before_m.volume - after_m.volume,
                    hand_dv_face: f64::NAN,
                    new_v_after_est: f64::NAN,
                    notes: format!("before_exact={} after_exact={}", before_m.exact, after_m.exact),
                });
            }
            (before_err, after_err) => {
                // Check if `build_history` builds this Chamfer exact on surviving stock!
                let mut via_hist = None;
                if let Some((rid, _)) = roots.first() {
                    if let Some(hb) = doc.build_history(*rid, eng, &|| false) {
                        if let Some(ch_row) = hb.rows.get(&item.id) {
                            let chamfer_succeeded = ch_row.failure.is_none() && !hb.omitted.contains(&item.id);
                            if chamfer_succeeded {
                                if let Some(after_m) = ch_row.mesh.as_ref().filter(|m| m.exact) {
                                    // Walk down source chain to find surviving stock mesh
                                    let mut cur = source;
                                    let mut before_m = None;
                                    for _ in 0..32 {
                                        if let Some(m) = hb.rows.get(&cur).and_then(|r| r.mesh.as_ref()) {
                                            before_m = Some(m.clone());
                                            break;
                                        }
                                        if let Some(parent) = doc.item(cur) {
                                            let next = doc.inputs_of(parent.id);
                                            if let Some(first_inp) = next.first() {
                                                cur = first_inp.id;
                                                continue;
                                            }
                                        }
                                        break;
                                    }
                                    if let Some(bm) = before_m {
                                        let root_m = hb.rows.get(rid).and_then(|r| r.mesh.as_ref());
                                        let re = root_m.map_or("hist_failed".into(), |m| if m.exact { "hist_exact".into() } else { "hist_approx".into() });
                                        let rv = root_m.map_or("ERR".into(), |m| format!("{:.6}", m.volume));
                                        via_hist = Some(analyze_chamfer_pair(
                                            item.id,
                                            row_label.clone(),
                                            size,
                                            edges,
                                            roots_desc.clone(),
                                            re,
                                            rv,
                                            &bm,
                                            after_m,
                                            "via_build_history",
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
                if let Some(r) = via_hist {
                    rows.push(r);
                } else {
                    let msg = match (before_err, after_err) {
                        (Err(e), _) => format!("before_err: {}", e.message),
                        (_, Err(e)) => format!("after_err: {}", e.message),
                        _ => "err".into(),
                    };
                    rows.push(ChamferReportRow {
                        row_label,
                        suppressed: false,
                        size,
                        picks_count: edges.len(),
                        roots_desc,
                        status: msg,
                        root_exact: root_exact_str,
                        v_before: f64::NAN,
                        v_after: f64::NAN,
                        v_root: root_vol_str,
                        chamfered_edge_count: 0,
                        non90_count: 0,
                        angle_summary: "-".into(),
                        geom_summary: "-".into(),
                        hand_dv_ball: f64::NAN,
                        measured_dv: f64::NAN,
                        hand_dv_face: f64::NAN,
                        new_v_after_est: f64::NAN,
                        notes: "".into(),
                    });
                }
            }
        }
    }
    rows
}

#[test]
fn scan_all_tracked_chamfer_files() {
    let list_path = std::env::var("CHAMFER_FILES_LIST").expect("set CHAMFER_FILES_LIST");
    let out_dir = std::env::var("CHAMFER_OUT_DIR").expect("set CHAMFER_OUT_DIR");
    let repo = root();
    let allow = allowance();

    let vol_text = std::fs::read_to_string(repo.join("tools/gate/volumes.txt")).unwrap();
    let mut vol_files: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for line in vol_text.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        if let Some((f, _)) = t.split_once(" | ") {
            vol_files.entry(f.to_string()).or_default().push(t.to_string());
        }
    }

    let files: Vec<String> = std::fs::read_to_string(&list_path)
        .unwrap()
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .collect();
    println!("Scanning {} tracked .solid files with analytical normals + build_history...", files.len());

    let mut eng = MeshEngine::new();
    let mut cache: HashMap<Vec<u8>, Result<Vec<ChamferReportRow>, String>> = HashMap::new();

    let mut all_tsv = String::from(
        "file\tin_volumes_txt\trow\tsuppressed\tsize\tpicks\troots\tstatus\troot_exact\tv_before\tv_after_now\tv_root_now\tchamfered_edges\tnon90_edges\tangles\tgeom\tmeasured_dV_now\thand_dV_ball\thand_dV_face\test_v_after_face\tnotes\n",
    );
    let mut non90_tsv = String::from(
        "file\tin_volumes_txt\trow\tsize\troots\troot_exact\tv_before\tv_after_now\tv_root_now\tchamfered_edges\tnon90_edges\tangles\tgeom\tmeasured_dV_now\thand_dV_ball\thand_dV_face\test_v_after_face\tnotes\n",
    );

    let mut n_open_err = 0usize;
    let mut n_no_chamfer_item = 0usize;
    let mut n_total_chamfer_rows = 0usize;
    let mut n_exact_90 = 0usize;
    let mut n_exact_non90 = 0usize;
    let mut n_exact_tiny = 0usize;
    let mut n_approx = 0usize;
    let mut n_suppressed = 0usize;
    let mut n_failed = 0usize;
    let mut n_unmeasured_rows = 0usize;
    let mut non90_files = BTreeSet::new();
    let mut non90_vol_files = BTreeSet::new();

    for (idx, rel) in files.iter().enumerate() {
        let full = repo.join(rel);
        let bytes = std::fs::read(&full).unwrap();
        let in_vol = vol_files.contains_key(rel);

        let res = cache
            .entry(bytes)
            .or_insert_with(|| match Document::open(&full) {
                Ok(doc) => Ok(scan_doc(&doc, &mut eng, allow)),
                Err(e) => Err(e.to_string()),
            })
            .clone();

        match res {
            Err(e) => {
                n_open_err += 1;
                all_tsv.push_str(&format!(
                    "{rel}\t{in_vol}\t-\t-\t-\t-\t-\topen_err:{e}\t-\t-\t-\t-\t0\t0\t-\t-\t-\t-\t-\t-\t\n"
                ));
            }
            Ok(rows) if rows.is_empty() => {
                n_no_chamfer_item += 1;
                all_tsv.push_str(&format!(
                    "{rel}\t{in_vol}\t-\t-\t-\t-\t-\tno_chamfer_item\t-\t-\t-\t-\t0\t0\t-\t-\t-\t-\t-\t-\t\n"
                ));
            }
            Ok(rows) => {
                for r in rows {
                    n_total_chamfer_rows += 1;
                    if r.notes.contains("unmeasured") || r.notes.contains("missing") {
                        n_unmeasured_rows += 1;
                    }
                    match r.status.as_str() {
                        "EXACT_NON90" => {
                            n_exact_non90 += 1;
                            non90_files.insert(rel.clone());
                            if in_vol {
                                non90_vol_files.insert(rel.clone());
                            }
                            println!(
                                "[NON90] {rel} (vol={in_vol}) | {} size={} | roots={} ({}) | V_before={:.6} V_after={:.6} V_root={} | angles={} | geom={} | meas_dV={:.6} ball_dV={:.6} face_dV={:.6} | {}",
                                r.row_label, r.size, r.roots_desc, r.root_exact, r.v_before, r.v_after, r.v_root, r.angle_summary, r.geom_summary, r.measured_dv, r.hand_dv_ball, r.hand_dv_face, r.notes
                            );
                            non90_tsv.push_str(&format!(
                                "{rel}\t{in_vol}\t{}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\t{}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{:.6}\t{:.6}\t{}\n",
                                r.row_label, r.size, r.roots_desc, r.root_exact, r.v_before, r.v_after, r.v_root, r.chamfered_edge_count, r.non90_count, r.angle_summary, r.geom_summary, r.measured_dv, r.hand_dv_ball, r.hand_dv_face, r.new_v_after_est, r.notes
                            ));
                        }
                        "exact_tiny_dev" => {
                            n_exact_tiny += 1;
                            println!("[TINY_DEV] {rel} | {} | angles={} | {}", r.row_label, r.angle_summary, r.notes);
                        }
                        "exact_90_only" => n_exact_90 += 1,
                        "approximate" => n_approx += 1,
                        "suppressed" => n_suppressed += 1,
                        _ => n_failed += 1,
                    }
                    all_tsv.push_str(&format!(
                        "{rel}\t{in_vol}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}\t{}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{:.6}\t{:.6}\t{}\n",
                        r.row_label, r.suppressed, r.size, r.picks_count, r.roots_desc, r.status, r.root_exact, r.v_before, r.v_after, r.v_root, r.chamfered_edge_count, r.non90_count, r.angle_summary, r.geom_summary, r.measured_dv, r.hand_dv_ball, r.hand_dv_face, r.new_v_after_est, r.notes
                    ));
                }
            }
        }
        if (idx + 1) % 50 == 0 {
            println!("  progress: {}/{} files scanned", idx + 1, files.len());
        }
    }

    let out_dir = Path::new(&out_dir);
    std::fs::write(out_dir.join("all_chamfers.tsv"), all_tsv).unwrap();
    std::fs::write(out_dir.join("non90_chamfers.tsv"), non90_tsv).unwrap();

    println!("\n=== SCAN SUMMARY (V2: ANALYTICAL NORMALS + BUILD_HISTORY) ===");
    println!("Files scanned:           {}", files.len());
    println!("Unique file contents:    {}", cache.len());
    println!("Failed to open:          {n_open_err}");
    println!("No Chamfer item in doc:  {n_no_chamfer_item}");
    println!("Total Chamfer rows:      {n_total_chamfer_rows}");
    println!("  EXACT_NON90:           {n_exact_non90} (in {} distinct files, {} in volumes.txt)", non90_files.len(), non90_vol_files.len());
    println!("  exact_tiny_dev:        {n_exact_tiny}");
    println!("  exact_90_only:         {n_exact_90}");
    println!("  approximate:           {n_approx}");
    println!("  suppressed:            {n_suppressed}");
    println!("  failed/err:            {n_failed}");
    println!("  rows with unmeasured:  {n_unmeasured_rows}");
    println!("Non-90 files in volumes.txt: {non90_vol_files:?}");
}

#[test]
fn inspect_suspects() {
    let repo = root();
    let allow = allowance();
    let mut eng = MeshEngine::new();
    let suspects = [
        "docs/notes/2026-12-06/by-hand-11/parts/hinge.solid",
        "crates/model/tests/copywords/chamfer.solid",
        "docs/notes/2026-12-03/by-hand-6/hub.solid",
        "docs/notes/2026-12-03/by-hand-6/hub-v1.solid",
        "docs/notes/2026-12-03/by-hand-7/shaft.solid",
        "docs/notes/2026-12-06/by-hand-11/parts/shaft.solid",
        "docs/notes/2026-12-03/by-hand-8/parts/plate.solid",
        "docs/notes/2026-12-06/by-hand-10/parts/plate.solid",
        "docs/notes/2026-12-06/by-hand-10/parts/link.solid",
        "docs/notes/2026-12-06/review-ai-parts/bracket-draft80.solid",
    ];
    for rel in suspects {
        println!("\n=== SUSPECT: {rel} ===");
        let doc = Document::open(&repo.join(rel)).unwrap();
        for item in doc.items() {
            let Kind::Chamfer { source, size, ref edges } = item.kind else { continue };
            println!("  Row: {} #{} size={size} picks={:?}", item.name, item.id, edges);
            println!("  pick_names: {:?}", item.pick_names.iter().map(|p| p.as_ref().map(|x| x.description.as_str())).collect::<Vec<_>>());
            let Some(bs) = doc.tagged_solid_of(source) else { println!("  no source"); continue; };
            let Some(as_) = doc.tagged_solid_of(item.id) else { println!("  no after"); continue; };
            let bm = match eng.build_within(&bs, allow) {
                Ok(m) => m,
                Err(e) => { println!("  before_err: {}", e.message); continue; }
            };
            let am = match eng.build_within(&as_, allow) {
                Ok(m) => m,
                Err(e) => { println!("  after_err: {}", e.message); continue; }
            };
            println!("  before: exact={} vol={:.6} edges={}", bm.exact, bm.volume, bm.edge_info.len());
            println!("  after:  exact={} vol={:.6} dV={:.6} finish_runs={:?}", am.exact, am.volume, bm.volume - am.volume, am.finish_runs);
            // Print chamfer faces in after_m
            for (fi, pname) in am.face_names.iter().enumerate() {
                if let Some(pn) = pname {
                    if pn.faces.iter().any(|s| s.item == item.id) {
                        println!("    chamfer face #{fi}: area={:.6} normal={:?} desc={:?}", am.face_info[fi].area, am.face_info[fi].normal, pn.description);
                    }
                }
            }
            // Print all edges in before_m that disappeared or were picked
            let mut set = BTreeSet::new();
            for (ei, info) in bm.edge_info.iter().enumerate() {
                if dist_to_mesh_edges(&am, info.middle) > 1e-2 {
                    set.insert(ei);
                }
            }
            for &p in edges {
                if let Some((ei, _)) = (0..bm.edge_info.len())
                    .map(|ei| (ei, dist_to_chain(&bm, ei, p)))
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                {
                    set.insert(ei);
                }
            }
            let geoms = analyze_selected_edges(&bm, &set);
            for &ei in &set {
                let eg = &geoms[&ei];
                let d_after = dist_to_mesh_edges(&am, bm.edge_info[ei].middle);
                let ename = bm.edge_names.get(ei).and_then(|x| x.as_ref()).map(|x| x.description.as_str()).unwrap_or("-");
                println!("    edge #{ei}: len={:.4} mid={:?} d_after={d_after:.4} straight={} planar={} solid=[{:.3},{:.3}] eff=[{:.3},{:.3}] conv={}/{} name={ename:?}",
                    eg.length, eg.middle, eg.straight, eg.both_planar, eg.solid_min, eg.solid_max, eg.eff_min, eg.eff_max, eg.convex_count, eg.concave_count);
            }
        }
    }
}
